# Auditoria Rust do ripwire-broker — plano de correção

## Revisão 3 · plano final · 29/12/2026

Base pública `master` em `3b0935448082728bfaece8c0bf8b4422685d8d15`. O checkout principal estava em outra branch. A análise e o Clippy usaram o worktree limpo de `9e50f9d`, cuja árvore Git `4c8fbcca052e9e0bc43b92625dd8edfa590cb84b` coincide com a da master consultada no GitHub. Linhas relativas a essa árvore. Entrega restrita a este plano. As correções abaixo são propostas.

## Escopo e método

Quatro perfis ativos, em ordem de análise dos fluxos.

1. Concorrência e supervisão de processos. Seguir a propriedade do filho, dos pipes e dos locks, a saída do vigia, os prazos, o cancelamento MCP e a persistência dos hooks.
2. Fronteiras de confiança e erros. Conferir contratos defensivos de conteúdo, redação, credenciais, seleção de build, falhas externas, ingestão e drain.
3. Orçamento, deduplicação e truncamento. Seguir normalização, identidades, sessão, montagem do envelope e validade da orientação ao agente. `bounded.rs` limita tempo de subprocesso, enquanto `budget.rs` mede JSON.
4. Arquitetura e modularidade. Verificar a divisão de responsabilidades da lib e os dois pontos de entrada, inclusive CA-10.

Leitura estática dirigida por AGENTS.md, PRD (CA-07 e CA-10, este em spec/ripwire-broker-mcp.md:1411), decisões D-099, D-146 a D-148, D-150 e D-204, implementação e testes de contrato. Cada achado separa o caminho observado do efeito possível. A ordem abaixo prioriza impacto operacional. High indica perda de supervisão, Medium indica perda de evidência, resultado incorreto ou atraso, Low indica orientação com alternativa válida. A priorização é provisória e restrita aos caminhos examinados.

## Verificações executadas

- Cargo.toml:1–40 confirma 0.1.0, edição 2024, Tokio multi-thread, SDK MCP 2.0.0 com stdio e dependências opcionais. rust-toolchain.toml:2 e `rustc --version` coincidem em 1.98.1.
- `cargo clippy --all-targets --locked --offline` no build padrão terminou com código 0. Artefatos normais de compilação no target já existente. `cargo audit` indisponível em PATH e em `cargo --list`. Avaliação de avisos de dependências pendente.
- `cargo tree --locked --offline -e normal` sem correspondência para a expressão de scripts/check.sh:121–128,150 (`reqwest|secrecy|rustls|hyper`). Com `--features online`, apareceram reqwest 0.12.28 e secrecy 0.10.3. CA-10 passa no recorte do gate. Dependências de teste, como h2, ficam fora desse grafo. Esse filtro não prova ausência de tráfego em execução nem exclui toda biblioteca de rede possível.

Na revisão 3, `CARGO_NET_OFFLINE=true scripts/check.sh default` passou na árvore auditada com ps disponível. Foram 955 testes aprovados e cinco ignorados, mais 44 e 10 aprovações nas rodadas adicionais de propriedades. O gate CA-10 passou. Cobertura parcial, sem os alvos completos online, plugin e secrets. As rodadas de propriedades repetem casos da suíte. A seleção online abaixo usa a feature de compilação, sem classificador pago.

### Provas locais da revisão 2

Na árvore acima, executar com Rust 1.98.1 e acesso a ps. O filtro selecionou 23 testes e excluiu 336 nesses cinco alvos.

```sh
cargo nextest run --locked --offline --features online --test mcp_surface --test broker --test cli --test memory_controller --test online_units -E 'test(/cancel|supervisor|watcher|parallel_hooks|drain_says|drain_that|budget_ceiling|budget_bookkeeping|redact|untrusted|snapshot_warm|same_body|reconnect|pipe_open/)'
```

- Sandbox com execução de ps negada, 21 passaram e dois falharam. Em tests/cli.rs:1766 o processo acima do limite saiu com código zero. Em :1939 o filho continuou detectável após cinco segundos. Fora do sandbox, 23 passaram. O contraste é compatível com o achado 1. A execução mudou outras permissões também. Falta isolar uma falha transitória e verificar a recuperação.
- Passaram cancelamento de clientes, status durante reconexão, hooks paralelos da mesma sessão, snapshot após lease, drain ocupado, contabilidade do orçamento e corpos iguais em arquivos diferentes. Pendentes os casos novos abaixo, incluindo dois IDs distintos com argumentos idênticos, reinício simultâneo, pipe herdado e recomendação no teto.
- Passaram os testes de conteúdo de memória no envelope, redação do caminho no status e sanitização de texto remoto. Falta rastrear o mesmo marcador de ponta a ponta no stderr, erro MCP, projeção do hook e logs. O resultado de cada saída deve ser registrado separadamente.

## Cinco achados e hipóteses priorizados

### 1. High · lib e ripwire-broker · erro de observação encerra o vigia

**Evidência.** src/supervise.rs:16–24,94–110, `probe` e `watch`. Tanto uma falha de execução de ps em `.output().ok()?` quanto RSS ilegível viram None. Nos dois pontos de consulta, o vigia interpreta None como fim do filho e retorna sucesso. Em `run`, linhas 53–76, o supervisor só verifica o lançamento do vigia e espera o filho. Despacho em src/main.rs:459–467.

**Impacto.** Uma falha transitória de leitura pode deixar um ripwire ainda ativo sem acompanhamento de RSS e sem o vigia que encerraria o filho se o supervisor desaparecesse.

**Correção e prova.** Distinguir filho ausente, amostra válida e erro de observação. Repetir erros transitórios com limite e sinalizar ao supervisor a perda persistente de cobertura para que encerre e recolha o filho sob sua guarda. Testar pela CLI com ps sintético em diretório temporário, uma falha seguida de amostra válida e uma falha persistente. Exigir encerramento verificável ou recuperação da vigilância. Preservar os casos de tests/cli.rs:1749,1883,5508. Risco da mudança — esperar indefinidamente ou atuar sobre PID reutilizado. Preservar a verificação de identidade e o dono de wait.

### 2. Medium · lib e ripwire-broker · drain descarta o resultado da ingestão

**Evidência.** src/memory/runtime.rs:296–310,342–344, `drain`, executa `let _ = store.ingest()`. src/memory/store.rs:523–541,552–560,610,622 permite erro e também sucesso parcial com `refused` por limite de nós ou tamanho. src/main.rs:266–280, `memory_drain`, trata Busy e Suspended separadamente, mas imprime sucesso para os demais resultados Ok.

**Impacto.** Se a ingestão atingir o limite e o worker não encontrar trabalho elegível, a CLI pode terminar com zero jobs e sucesso apesar de entradas pendentes. Um erro que reapareça no worker ainda pode ser propagado.

**Correção e prova.** Guardar o resultado inicial e comunicar recusa parcial ou erro ao concluir, preservando a precedência de Busy, o processamento de jobs existentes e as mensagens de Suspended. Exercitar a API pública com store temporário no limite, spool não vazio e classificador falso. Conferir pendência, motivo de parada e a segunda execução após liberar capacidade. Estender tests/memory_controller.rs:1449,1685. Risco — um retorno antecipado pode impedir progresso da fila ou alterar o diagnóstico de concorrência.

### 3. Hipótese de desempenho · Medium provisória · lib · leitura síncrona no caminho quente de memória

**Evidência.** src/memory/recall.rs:133–143,169–170,255–271, `state`, chama `store.snapshot_version()` mantendo o mutex de warm. src/memory/store.rs:332–344 faz `symlink_metadata` e `read_to_string`. A leitura da versão em cache acontece antes do timeout de espera pelo carregamento. O carregamento em segundo plano já usa spawn_blocking.

**Impacto.** Metadados lentos podem ocupar o worker Tokio e serializar leitores durante a consulta inicial ou revalidação. O atraso real depende do sistema de arquivos. Não há evidência de que isso tenha causado a issue #142.

**Correção e prova.** Consultar a versão fora do mutex em trabalho bloqueante, descontar o tempo do prazo original e comparar a versão com o estado sob lock. Manter a ordem de publicação e descartar resultados obsoletos. Testar em runtime de uma thread com leitura controlada, outra chamada progredindo e troca de geração durante a consulta. Manter tests/broker.rs:3173 e o teste de snapshot frio. Risco — nova janela entre leitura e uso, trabalho bloqueante sobrevivendo ao cancelamento e custo por consulta. Medir antes de adotar.

### 4. Medium · lib · símbolos distintos na mesma linha colidem

**Evidência.** src/normalize.rs:104–167 percorre as assinaturas. src/dedup.rs:10–24,31–44, `dedup` e `keys`, descarta uma entrada se qualquer chave já apareceu. Dois símbolos diferentes na mesma linha do mesmo arquivo têm chaves de símbolo distintas e a mesma chave loc. src/broker.rs:1299–1302 deduplica antes de contar. tests/broker.rs:407 usa dois arquivos distintos.

**Impacto.** Se o upstream devolver duas declarações na mesma linha, a segunda pode sumir mesmo com orçamento suficiente. A omissão anterior ao orçamento não aparece em `budget.omitted`. A frequência desse formato em projetos reais não foi medida.

**Correção e prova.** Primeiro demonstrar a colisão pela API e confirmar a precedência com o mantenedor. Proposta de correção — usar a localização como desempate para referências sem símbolo, preservar nomes distintos e manter a regra separada de corpo repetido. Testar pela tool com duas assinaturas sintéticas de nomes diferentes, mesmo arquivo e linha, além de uma referência anônima e uma repetição exata. Exigir dois nomes, nenhuma duplicação de corpo e contagens coerentes. Risco — duplicar referências anônimas ou mudar a ordem de prioridade. Verificar também a segunda chamada incremental.

### 5. Low · lib · next_step recomenda ultrapassar o teto

**Evidência.** src/budget.rs:188–221, `finish` e `next_step`, recomenda sempre mais que o orçamento solicitado quando há omissão. src/broker.rs:112,160–163 rejeita valores acima de 100.000. src/mcp.rs:265–266 declara o mesmo máximo. tests/broker.rs:1776,1803,2058 verifica teto e presença do campo.

**Impacto.** Ao truncar no teto, o agente pode seguir a primeira alternativa e receber invalid_input. Restringir a tarefa continua possível.

**Correção e prova.** No teto, sugerir apenas reduzir o escopo de acordo com a tool. Abaixo dele, limitar a sugestão ao máximo aceito. Conferir a reserva de texto em src/budget.rs:60–74. Gerar entradas distintas suficientes para omissão efetiva a 99.999 e 100.000 tokens. Validar o conteúdo de next_step, a aceitação de qualquer orçamento recomendado, shown + omitted e o teto do JSON final. Risco — alterar o comprimento da mensagem pode deslocar a última entrada.

## Cobertura complementar e riscos residuais

- **MCP e subprocessos.** src/mcp.rs:62–137 associa chamadas por nome e argumentos a filas de IDs. src/upstream.rs:100–128,242–268 coordena o reinício por identidade de Arc, sem repetir timeout, com uma repetição para indisponibilidade. src/bounded.rs:17–47 espera pelo canal até o prazo e admite leitor residual até EOF. Reexecutar tests/mcp_surface.rs:631,675,853 e cobrir chamadas idênticas concorrentes com cancelamento de apenas um ID, saída fechada, pipe herdado e reinício simultâneo. Conferir resposta por ID, contadores finais, término dos leitores após EOF e quantidade de processos iniciados. A ordem de despacho do SDK sob carga segue sem prova dinâmica.
- **Hooks e sessão.** src/hook.rs:801–822 tenta serializar load/save com src/state.rs:50–62. Sem lock, segue em modo degradado. src/session.rs:113–140 limita o histórico. Testar dois hooks com mesma sessão, sessões diferentes e falha de persistência. Verificar projeção só após save, contagem de injeções, continuidade do host e tratamento de riscos já vistos.
- **Conteúdo e erros.** src/model.rs:97 representa untrusted_repository_data. src/broker.rs:513,1418–1422 aplica redação ao caminho no status. src/online/credential.rs:11 usa SecretString e src/online/jev.rs:115 desativa redirects. Confirmar com marcadores sintéticos os envelopes, a projeção do status, o stderr e a resposta de erro. Exigir preservação das limitações e ausência dos marcadores privados nas saídas que os contratos excluem. Usar transporte falso, sem provedor real.
- **Arquitetura.** src/mcp.rs:292,433 expõe schema e despacho, src/router.rs:173,208 escolhe rota, src/broker.rs:1299 monta evidência e src/budget.rs:115 ordena para encaixe. Conferir defaults e limites entre CLI, schema e broker. Manter a montagem do envelope na lib. No ripwire-eval, src/bin/ripwire-eval.rs:110,120 delega a execução e src/eval/score.rs:106–125 trata timeout de comandos de verificação. Verificar retorno falso e encerramento do grupo com comando sintético. Não extrapolar a política de reinício de ripwire para comandos de avaliação.

## Contratos a validar antes da implementação

1. O supervisor é dono do filho e de wait. Quando o limite de RSS for solicitado, monitorar o término do vigia e do filho com consultas de estado limitadas no tempo. Se o vigia sair primeiro, conferir novamente o estado do filho antes de agir. Para erro persistente, exigir diagnóstico e recolhimento, inclusive se a comunicação falhar. Exercitar separadamente saída natural, perda do supervisor, amostra transitória e perda do vigia. Sincronizar por eventos e impor prazo externo a cada ensaio.
2. No drain, testar ingestão completa, parcial e falha com e sem jobs elegíveis. Busy e Suspended preservam erro específico. Para Empty, Jobs e Deadline, manter o motivo da parada e a contagem. Se houver erro de ingestão ou recusa parcial, propor saída não zero com diagnóstico e pendência observável. Testar precedência e nova execução sem duplicação. O prazo atual começa após ingestão (src/memory/runtime.rs:310).
3. Medir progresso de outra tarefa durante consulta lenta e registrar latência com e sem concorrência. Só intervir se o ensaio demonstrar prejuízo. Preservar carregamento compartilhado, prazo absoluto e descarte de memórias quando falhar a revalidação (src/memory/recall.rs:169–181).
4. Variar ordem e prioridade das duplicatas. A primeira deduplicação em src/broker.rs:1301 precede a ordenação e a segunda deduplicação em src/budget.rs:116–120. Verificar qual entrada vence pela regra de prioridade e quais fontes permanecem. Repetir com e sem histórico incremental.
5. Nas três tools, validar orientação contra o schema real, inclusive finish sem argumento task. Medir ceil(bytes JSON / 4) após notas e memória. Distinguir corpo reduzido, item omitido e referência já entregue. Conferir limitações, próximo passo e histórico de itens efetivamente enviados.

### Política proposta e evidência de encerramento

O limite de RSS é optativo (README.md:168, src/upstream.rs:140). Sem limite, preservar a inicialização normal. Com limite explícito, propor até três sondagens consecutivas com prazo individual, reiniciar a contagem após uma amostra válida e encerrar o filho ainda sob guarda se a supervisão se tornar indisponível. Evitar reinício contínuo pelo broker quando ps estiver permanentemente indisponível. O custo dessa escolha é recusar a operação supervisionada em alguns ambientes. Validar os prazos e registrar a política em D-NNN antes de implementar. No teste, controlar as respostas de ps com uma sequência sintética no mesmo ambiente e conferir quantas tentativas ocorreram, o estado do filho e o retorno ao host.

O autor de cada correção produz a prova pelo contrato público. O mantenedor valida a política, a prioridade de deduplicação e qualquer mudança de saída da CLI antes de aceitar a implementação. Prioridades indicam impacto potencial. As cinco provas específicas continuam pendentes.

| Item | Evidência atual | Caso que deve falhar antes da correção | Aceite adicional |
| --- | --- | --- | --- |
| 1 | Falha sob restrição reproduzida, causa ainda sem isolamento | ps falha uma vez e recupera, depois falha até o limite em outro ensaio | Recuperação no primeiro, diagnóstico e recolhimento no segundo |
| 2 | Descarte confirmado, efeito na CLI hipotético | Store no limite, entrada válida pendente e nenhum job pronto | Resultado distingue ingestão parcial de fila vazia e conserva a entrada |
| 3 | I/O síncrona confirmada, impacto pendente | Em runtime de uma thread, barreira independente retém a consulta enquanto outra tarefa sinaliza progresso | Exigir progresso antes de liberar a barreira, limitar a espera externamente, descartar resultado sem revalidação |
| 4 | Colisão deduzida das chaves | Duas assinaturas nomeadas distintas na mesma linha, nos dois sentidos | Mesmos nomes e proveniências, corpo repetido uma vez |
| 5 | Texto incompatível com o teto, disparo pendente | Forçar omitted positivo no teto, rejeitar sugestão acima do máximo | Nenhum argumento recomendado fora do schema |

Para o orçamento estrutural, definir N como itens, testes e riscos após supressão de sessão e deduplicação final. Calcular N a partir da fixture e do contrato, sem chamar a função em teste. Exigir `shown + omitted = N`, `shown = items.len + tests.len + risks.len` e presença de next_step se e somente se houver truncamento. Referência curta exibida conta uma vez. Separar limitações, notas e memória, inclusive a parcela de memória em already_delivered (src/broker.rs:1393–1413, src/budget.rs:115–125,247–279,308–314). Registrar por que cada entrada da fixture foi deduplicada, suprimida, mostrada ou omitida.

### Matriz de verificação por saída

Executar com marcadores sintéticos distintos para corpo, caminho e credencial. Comparar o build padrão com o build online em modo offline e, nos testes de integração locais, com transporte simulado. A coluna online inclui os critérios da coluna padrão quando aplicáveis. Registrar resultado por célula e marcar explicitamente caminhos indisponíveis. A verificação transversal permanece pendente.

| Saída | Padrão | Online |
| --- | --- | --- |
| Envelope | Corpo em untrusted_repository_data, origem e limitações preservadas | Conferir também rotulagem da memória recuperada e proveniência remota |
| Status | Caminho oculto com redact_workspace | Conferir ausência de credencial nos indicadores |
| Stderr | Diagnóstico esperado sem corpo da fixture | Erro simulado sem credencial |
| Erro MCP | Código estruturado do cenário e ausência do corpo privado | Preservar a limitação de falha do provedor |
| Hook | Contexto marcado como dado e contagem coerente | Confirmar coleta local configurada sem envio pelo hook |
| Logs | Conferir campos permitidos pelo modo de log | Conferir redação de credencial e conta no log simulado |

## Critérios de conclusão e limites

1. Para cada correção futura, criar teste vermelho em tests/ pela interface pública, aplicar o menor patch e confirmar que a mutação inversa derruba o teste. Registrar comando, SHA, resultado e risco residual. Priorizar o vigia, depois drain, leitura concorrente, dedup e orientação de orçamento.
2. Executar Clippy e os alvos default e online de scripts/check.sh em ambiente equipado, com ripwire disponível, conferindo os códigos de saída. Repetir os casos concorrentes com carga e documentar duração e falhas. Verificar CA-10 novamente. Rodar cargo audit quando disponível e registrar versão e data da base. Não alterar gates nem habilitar testes pagos para obter aprovação.
3. Fechar o documento com revisão das evidências, identificação dos casos pendentes e diff restrito ao plano. Fechar cada correção futura somente com as provas dos itens 1 e 2 e o contrato correspondente. Registrar decisões de implementação futuras em spec/changelog.md conforme AGENTS.md. A rodada atual excluiu testes pagos, serviços reais, medições de carga e outras plataformas.

## Revisão 4 · implementação · 29/12/2026

Branch `fix/rust-audit`. Contratos em [D-205](../changelog.md#d-205--contratos-e-decisões-do-plano-de-correção-da-auditoria-rust) e [D-206](../changelog.md#d-206--a-versão-do-snapshot-não-sai-da-thread-assíncrona-depois-da-medição). HEAD de partida `7bb80e2` (achado 1 já commitado). O restante está no working tree, sem commit nesta rodada.

### Achados

| Item | Prova vermelha | Mutação | Estado |
| --- | --- | --- | --- |
| 1 vigia | `the_supervisor_recovers_from_transient_ps_failures_and_resets_its_error_budget`, `persistent_ps_failures_stop_and_reap_the_supervised_child`, `losing_the_watcher_mid_run_stops_and_reaps_the_supervised_child`, `permanent_ps_unavailability_fails_closed_without_restarting_ripwire` | já no commit `7bb80e2` | fechado |
| 2 drain | `drain_preserves_partial_ingestion_refusal_runs_ready_jobs_and_completes_after_freeing_capacity`, `drain_reports_spool_errors_without_blocking_existing_jobs_and_keeps_busy_and_suspended_precedence`, `memory_drain_exits_nonzero_when_spool_entries_are_refused_at_capacity` | descartar `ingest()` devolve `ingest_refused=None` e a CLI sai 0 com `drained 0 jobs (Empty)` | fechado |
| 3 versão | `snapshot_version_does_not_block_on_a_fifo_or_follow_a_generation_link`, `a_fifo_generation_does_not_hold_the_async_thread_during_a_warm_read` | voltar a `read_to_string` faz o primeiro teste estourar 2 s | fechado; `spawn_blocking` recusado em D-206 |
| 4 dedup | `two_named_symbols_on_the_same_line_are_both_kept` | tratar símbolo nomeado como ocupante exclusivo de `loc` deixa só `alpha` | fechado; D-008 preservado por `two_documentation_headings_on_the_same_line_stay_one_item` |
| 5 next_step | `next_step_never_recommends_a_budget_the_schema_rejects` | texto antigo sugere `more than 100000` | fechado |

Medição do achado 3: 5 000 `snapshot_version` aquecidas, síncrono 124,7 ms (24,9 µs), `spawn_blocking` 173,2 ms (34,6 µs).

### Bateria complementar e matriz

- MCP: `cancelling_one_of_two_identical_calls_leaves_the_other_running`, `closing_stdin_ends_the_server`, `an_mcp_error_keeps_its_code_and_does_not_echo_a_private_marker`. Os testes `an_older_client_can_cancel_its_call`, `a_client_cancellation_stops_the_tool_call` e `finished_calls_and_late_cancels_leave_nothing_behind` seguem passando.
- Hooks: `two_hooks_of_the_same_session_serialize_and_a_new_session_starts_fresh`, `a_hook_still_answers_when_session_state_cannot_be_saved`.
- Orçamento CLI: `a_budget_above_the_schema_ceiling_is_refused_on_the_cli` (`prompt` informa o teto e sai 0, como os demais erros de `prompt`).
- Eval: `a_timeout_ends_the_agent_and_the_check_with_everything_they_started` já cobria timeout e grupo de processos.
- Matriz: `a_body_marker_stays_in_the_envelope_and_out_of_status` (padrão); `an_online_failure_keeps_its_limitation_without_a_credential_marker` (online, `semantic_incomplete` / `auth`). Envelope, status, erro MCP e hook foram exercidos com marcador sintético. Stderr do drain parcial cita `full:nodes` e a pendência, sem corpo. Logs online de credencial e conta continuam nos testes já existentes de `online_protocol.rs`.

Os oito casos concorrentes acima, mais cancelamento e drain, passaram em cinco rodadas seguidas (~2,3 s cada).

### Portões

- `scripts/check.sh default`: código 0. 975 testes, 5 ignorados; propriedades 44 e 10; CA-10 ok. Cobertura parcial.
- `scripts/check.sh online`: código 0. 1014 testes, 8 ignorados (pagos, não executados). Cobertura parcial.
- `cargo audit` 0.23.0, base com 1711 avisos, 2026-12-29: 4 vulnerabilidades no lockfile (`quinn-proto` 0.11.18, `quinn-udp` 0.5.15, `url` 2.5.8) e aviso unsound de `rustix` 1.1.5. `url` entra pelo `reqwest` do build online. `quinn-*` está no lockfile e não apareceu em `cargo tree` deste crate. `rustix` é dependência direta; o crate não chama `xattr`.
- Não rodados: `scripts/check.sh plugin`, `scripts/check.sh secrets`, testes `--ignored` pagos, outras plataformas.

Risco residual: atualizar as crates do `cargo audit`; pipe herdado de `bounded.rs` segue com leitor residual até EOF, como no desenho atual; a ordem de despacho do SDK sob carga continua sem prova além dos testes de cancelamento e status.

## Histórico da revisão

- Revisão 1. Análise estática, grafo e Clippy.
- Revisão 2. Grok 4.7 pediu validação dinâmica, distinção entre hipótese e impacto medido, cobertura por saída e critérios próprios do documento. Acrescentados os dois resultados da seleção local e os contratos por achado. O gate completo permanece requisito da implementação. Os resultados da seleção local não o substituem.
- Revisão 3. Claude Fable 5.2, esforço médio, pediu política explícita para o vigia, critérios por saída e responsáveis. Incluídas essas condições, a validação do build padrão e a distinção entre observação e hipótese. A igualdade proposta para entradas brutas foi ajustada porque a sessão pode suprimir entradas ou convertê-las em referências. As propostas de mudança de comportamento dependem de decisão formal futura. O mantenedor autorizou commit e publicação deste plano em branch de revisão.
- Revisão 4. Implementação dos cinco achados, bateria complementar, matriz de saídas e portões default/online na branch `fix/rust-audit`.
