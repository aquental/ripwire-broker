# Changelog de decisões — ripwire-broker

| Data | Resumo | Referência |
| --- | --- | --- |
| 2026-09-27 01:10 | Seams de teste acordados: núcleo `Broker`, superfície MCP e2e, cliente upstream real | [D-001](#d-001--seams-de-teste) |
| 2026-09-27 01:10 | SDK 2.0.0 (stateless `2026-07-28`) validado contra ripwire 0.6.4 (`2025-06-18`) sem `initialize` | [D-002](#d-002--compatibilidade-de-protocolo-sdk--ripwire) |
| 2026-09-27 01:10 | Superfície real do ripwire 0.6.4: 33 verbos, 4 de escrita/baseline excluídos | [D-003](#d-003--superfície-upstream-e-allowlist) |
| 2026-09-27 01:10 | Payloads upstream em dois formatos (tags XML-like e JSON); leitor tolerante próprio | [D-004](#d-004--formato-dos-payloads-e-parser-tolerante) |
| 2026-09-27 01:10 | Timeout próprio, reinício controlado e no máximo um reinício por chamada | [D-005](#d-005--timeout-reinício-e-classificação-de-erros) |
| 2026-09-27 01:10 | Fixtures gravadas do ripwire real num repositório sintético | [D-006](#d-006--fixtures-do-ripwire) |
| 2026-09-27 01:10 | Estimativa de tokens = bytes do JSON serializado / 4; orçamento aplicado ao envelope inteiro | [D-007](#d-007--orçamento-e-estimativa-de-tokens) |
| 2026-09-27 01:10 | Deduplicação por símbolo, localização, corpo, teste, risco e limitação | [D-008](#d-008--deduplicação) |
| 2026-09-27 01:10 | Regras determinísticas do roteador de intenção | [D-009](#d-009--roteamento-de-intenção) |
| 2026-09-27 01:10 | `context_after_edit`: `impact` só quando `edit_check` detecta mudança de contrato | [D-010](#d-010--context_after_edit) |
| 2026-09-27 01:10 | Workspace guard: canonicalização, `..`, absolutos, symlinks e line-seeds | [D-011](#d-011--workspace-guard) |
| 2026-09-27 01:18 | Achado do spike: `tools/list` tipado do SDK rejeita a resposta 2025-06-18 do ripwire; leitura via resultado genérico | [D-012](#d-012--toolslist-contra-servidor-pré-2026) |
| 2026-09-27 01:18 | `context_before_finish`: regras de `ready`/`attention_required`/`unknown` e interpretação de `strict` | [D-013](#d-013--context_before_finish-e-semântica-de-strict) |
| 2026-09-27 01:18 | Allowlist aplicada em runtime e validação de capabilities na inicialização | [D-014](#d-014--allowlist-e-validação-de-capabilities) |
| 2026-09-27 01:18 | Status e métricas locais: só contagens, durações e tipos de erro, sem mensagens | [D-015](#d-015--status-e-métricas) |
| 2026-09-27 01:18 | Resumo determinístico, limite de tamanho por item e orçamento mínimo de 256 | [D-016](#d-016--resumo-limite-por-item-e-orçamento-mínimo) |
| 2026-09-27 01:18 | Schemas das tools escritos à mão (estritos) em vez do derive `JsonSchema` do SDK | [D-017](#d-017--schemas-estritos-das-tools) |
| 2026-09-27 01:18 | Modo degradado: servidor sobe sem ripwire e reconecta sob demanda | [D-018](#d-018--modo-degradado) |
| 2026-09-27 01:18 | Medições da Fase 0 (schemas, payloads, latência, overhead) | [D-019](#d-019--medições-da-fase-0) |
| 2026-09-27 01:18 | Integração por skill (Claude Code) e AGENTS.md (Codex); toolchain fixada em 1.98.1 | [D-020](#d-020--integração-com-agentes-e-toolchain) |
| 2026-09-27 01:18 | Pendências conhecidas das Fases 0/1 | [D-021](#d-021--pendências-conhecidas) |
| 2026-09-27 12:50 | Sem `.env`: configuração só por argumentos; `env` do host reservado para segredos futuros | [D-022](#d-022--configuração-sem-env) |
| 2026-09-27 12:58 | Versão mínima do ripwire (0.6.4) validada na conexão | [D-023](#d-023--versão-mínima-do-ripwire) |
| 2026-09-27 12:58 | Pedidos de revisão reconhecidos no modo `auto` | [D-024](#d-024--revisão-reconhecida-no-modo-auto) |
| 2026-09-27 12:58 | Caso incerto: `explore` com metade do orçamento e limitação `route_uncertain` | [D-025](#d-025--orçamento-conservador-no-caso-incerto) |
| 2026-09-27 12:58 | Correlação tool call × chamadas upstream (`request_id`, `recent_requests`) | [D-026](#d-026--correlação-entre-tool-call-e-chamadas-upstream) |
| 2026-09-27 12:58 | Revisão código × PRD: PRD alinhado às decisões já tomadas; lacunas menores aceitas | [D-027](#d-027--revisão-código--prd) |
| 2026-09-27 13:10 | Plano das Fases 2 e 3 (proposta): fatias TDD, seams, validação contra os testes atuais | [D-028](#d-028--plano-das-fases-2-e-3) |
| 2026-09-27 13:10 | Proposta: contexto incremental por sessão com referência enxuta e `include_seen` | [D-029](#d-029--contexto-incremental-por-sessão-proposta) |
| 2026-09-27 13:10 | Achado: Codex 0.157 tem hooks com o mesmo contrato do Claude Code; proposta de hooks nos dois hosts | [D-030](#d-030--hooks-nos-dois-hosts-proposta) |
| 2026-09-27 13:10 | Proposta: granularidade padrão = primeiro prompt + edições; gate de `Stop` opt-in | [D-031](#d-031--granularidade-da-automação-proposta) |
| 2026-09-27 13:10 | Proposta: estado de sessão dos hooks em disco, fora do workspace, sem prompt nem código | [D-032](#d-032--estado-de-sessão-em-disco-proposta) |
| 2026-09-27 13:10 | Proposta: `install` em dry-run por padrão e merge JSON idempotente; `doctor` | [D-033](#d-033--instalação-e-diagnóstico-proposta) |
| 2026-09-27 13:10 | Proposta: modelo local por subprocesso (não HTTP), preservando o CA-10; phi4 medido em 19 s frio / 1 s aquecido | [D-034](#d-034--modelo-local-por-subprocesso-proposta) |
| 2026-09-27 13:10 | Proposta: notas arquiteturais por módulo e cache endereçado por conteúdo (sha256) | [D-035](#d-035--notas-por-módulo-e-cache-proposta) |
| 2026-09-27 13:10 | Proposta: espera limitada, geração em segundo plano e fallback determinístico | [D-036](#d-036--espera-limitada-e-fallback-proposta) |
| 2026-09-27 13:10 | Proposta: extensões só aditivas ao envelope v1 (`notes`, `budget.already_delivered`) | [D-037](#d-037--extensões-aditivas-ao-envelope-v1-proposta) |
| 2026-09-27 13:18 | Revisão independente do plano: 1 bloqueador (evidência do gate) e 8 ajustes incorporados; D-029, D-031 e D-032 revistas | [D-038](#d-038--revisão-do-plano-das-fases-2-e-3) |
| 2026-09-27 13:20 | Plano aprovado; D-029 a D-037 (com as revisões de D-038) passam de proposta a decisão; execução até o ponto de parada 1 | [D-039](#d-039--aprovação-do-plano) |
| 2026-09-27 13:22 | Ponto de parada 1: contexto incremental por sessão no núcleo (S2.1–S2.8a), 58 testes verdes | [D-040](#d-040--ponto-de-parada-1-contexto-incremental-no-núcleo) |
| 2026-09-27 13:45 | Contratos reais dos hooks capturados (Claude Code 2.1.283, Codex 0.157.1); limite prático de ~10k caracteres nos dois | [D-041](#d-041--contratos-reais-dos-hooks-e-limite-de-saída) |
| 2026-09-27 13:45 | Ponto de parada 2: CLI com subcomandos, `include_seen`/`--incremental` no MCP, hooks nos dois hosts, estado em disco, `hook-log`; teste ao vivo; 79 verdes | [D-042](#d-042--ponto-de-parada-2-cli-e-hooks) |
| 2026-09-27 13:45 | Achado do teste ao vivo: o roteador escolhe `apply_patch` como símbolo e `find_symbol` recusa, deixando o prompt sem contexto (decisão pendente) | [D-043](#d-043--achado-roteador-escolhe-o-identificador-errado) |
| 2026-09-27 13:48 | Decisão sobre D-043: símbolo inexistente cai para `explore` com a limitação `symbol_not_found` | [D-044](#d-044--símbolo-inexistente-cai-para-explore) |
| 2026-09-27 13:53 | Ponto de parada 3: `prompt`, `doctor`, `install` e documentação da Fase 2; 87 verdes; Fase 2 concluída | [D-045](#d-045--ponto-de-parada-3-wrapper-diagnóstico-e-instalação) |
| 2026-09-27 14:02 | Início da Fase 3 com cache de notas só em memória; cache em disco (S3.15) adiado até medir `session_hits` | [D-046](#d-046--fase-3-com-cache-em-memória) |
| 2026-09-27 14:25 | Achado com o modelo real: `ollama run` emite códigos de terminal pela pipe; saneamento remove ANSI, e `--nowordwrap` é exigido pelo `doctor` | [D-047](#d-047--códigos-de-terminal-na-saída-do-modelo) |
| 2026-09-27 14:25 | Ponto de parada 4: Fase 3 implementada (notas por modelo local, cache em memória); 110 verdes + 1 opt-in com phi4 real | [D-048](#d-048--ponto-de-parada-4-fase-3) |
| 2026-09-27 15:36 | Cancelamento pelo cliente implementado (RF-14); D-019 estava errada; status não trava com ripwire ocupado (`busy`) | [D-049](#d-049--cancelamento-pelo-cliente-e-status-que-não-trava) |
| 2026-09-27 15:36 | Limite de memória do ripwire por supervisor interno (`--ripwire-max-rss-mb`) | [D-050](#d-050--limite-de-memória-do-ripwire-por-supervisor) |
| 2026-09-27 15:36 | `request_id` contínuo nos hooks; `Shape` substitui os 7 parâmetros de `envelope()`; pendências de D-021 fechadas; 118 verdes | [D-051](#d-051--pendências-técnicas-fechadas) |
| 2026-09-27 15:44 | Code review: 9 achados verificados (2 altos, 4 médios, 3 baixos); usuário decidiu corrigir todos por TDD | [D-052](#d-052--code-review-das-fases-2-e-3) |
| 2026-09-27 15:53 | Os 9 achados do code review corrigidos por TDD; 127 verdes | [D-053](#d-053--correções-do-code-review) |
| 2026-09-27 15:55 | Projeto publicado como repositório público `CeciApp/ripwire-broker` no GitHub | [D-054](#d-054--publicação-no-ceciapp) |
| 2026-09-27 15:59 | Licença MIT adicionada (`LICENSE`, `Cargo.toml`, README) | [D-055](#d-055--licença-mit) |
| 2026-09-27 17:35 | Adaptador `--online` fundido no PRD 0.3 (`ripwire-broker-mcp.md`) a partir da spec Jev v0.1; Fase 4→6 (Times e CI), novas Fases 4 e 5 | [D-056](#d-056--fusão-do-adaptador---online-no-prd) |
| 2026-09-27 17:40 | Specs antigas movidas para `spec/old/`; `ripwire-broker-mcp.md` passa a ser o PRD vigente | [D-057](#d-057--reorganização-das-specs) |
| 2026-09-27 17:55 | Plano das Fases 4 e 5 (proposta): Sprint 0, 31 fatias na Fase 4 e 14 na Fase 5, cinco pontos de parada | [D-058](#d-058--plano-das-fases-4-e-5) |
| 2026-09-27 17:55 | Proposta: feature Cargo `online` + flag `--online`; credencial só no `env`; teste de CA-10 sobre o grafo do build padrão | [D-059](#d-059--feature-online-e-ca-10-proposta) |
| 2026-09-27 17:55 | Proposta: classificador só nas rotas que terminam em `explore`; demais rotas com `semantic_skipped` | [D-060](#d-060--gate-por-rota-proposta) |
| 2026-09-27 17:55 | Proposta: `RankedPath`, rescore dos paths do planner, lookahead de um nível e unidades por chunk | [D-061](#d-061--candidatos-e-unidades-proposta) |
| 2026-09-27 17:55 | Proposta: rascunho de `prompts/v1` e tetos 4 em voo / 24 requests | [D-062](#d-062--promptsv1-e-tetos-proposta) |
| 2026-09-27 17:55 | Proposta: `provenance.online.discovery`, `Basis::RemoteClassifier`, `Item.semantic`; `interrupted` só por prazo de descoberta | [D-063](#d-063--envelope-online-e-interrupted-proposta) |
| 2026-09-27 17:55 | Proposta: cache por pergunta; `doctor --jev-probe` sintético; `install --online`; hooks e wrapper offline | [D-064](#d-064--cache-diagnóstico-e-integração-proposta) |
| 2026-09-27 18:01 | Usuário aprovou D-059 a D-064 e o início do Sprint 0 | [D-065](#d-065--aprovação-das-propostas-das-fases-4-e-5) |
| 2026-09-27 18:01 | Sprint 0 parcial: S4.0a, S4.0c (golden provisório) e S4.0d feitos; S4.0b aguarda a credencial; 131 verdes | [D-066](#d-066--sprint-0-parcial) |
| 2026-09-27 18:14 | S4.0b: gravação live contra `jev-1.13.0` confirma o contrato e `prompts/v1`; golden congelado; Sprint 0 concluído, 132 verdes | [D-067](#d-067--gravação-live-e-ponto-de-parada-0) |
| 2026-09-27 18:19 | S4.1–S4.6: flags `--online`/`--jev-*`, recusa sem a feature, credencial redigida, teste de CA-10 sobre o grafo resolvido, consentimento, CI nas duas configurações | [D-068](#d-068--configuração-credencial-e-garantia-offline) |
| 2026-09-27 18:24 | S4.7–S4.11: validação da resposta, thresholds estritos, batcher com tamanho exato, `trait Classifier` e `JevClient` (reqwest/rustls atrás da feature) | [D-069](#d-069--protocolo-validação-e-cliente-http) |
| 2026-09-27 18:28 | S4.12–S4.14: `WorkspaceReader` (elegibilidade, snapshot com sha256, preview) e unidades; ponto de parada 1, 152/159 verdes | [D-070](#d-070--leitura-do-workspace-e-ponto-de-parada-1) |
| 2026-09-27 18:37 | S4.15–S4.19: scheduler com `JoinSet`, fila limitada, teto em voo, limite de requests, auth e cancelamento abortam irmãs; 158/165 verdes | [D-071](#d-071--scheduler-mínimo) |
| 2026-09-27 18:54 | S4.20–S4.31: adaptador ligado ao `context_for_task` (gate por rota, admissão→seleção, merge aditivo, cache, status); piso online de 512 tokens; ponto de parada 2 (barra de merge da Fase 4), 182/191 verdes, p95 local 8,3 ms | [D-072](#d-072--composição-em-context_for_task-e-ponto-de-parada-2) |
| 2026-09-27 18:58 | S5.1: frescor — lote com fonte alterada não é enviado; evidência de arquivo alterado é descartada antes da saída; p95 local 21,9 ms | [D-073](#d-073--frescor-das-fontes) |
| 2026-09-27 19:02 | S5.2: retry por etapa e divisão ao meio no scheduler; cada tentativa conta no limite e revalida o frescor; 191/200 verdes | [D-074](#d-074--retry-e-divisão-de-lotes) |
| 2026-09-27 19:07 | S5.3: `429` com cooldown compartilhado (`Retry-After` em segundos ou data HTTP), sem ocupar vaga e cancelável; 196/205 verdes | [D-075](#d-075--429-e-cooldown-compartilhado) |
| 2026-09-27 19:07 | Teste manual autorizado com `--online` neste repositório: contrato, cache, gate por rota, status e credencial conferidos; rescore sem candidatos novos confirmado | [D-076](#d-076--teste-manual-com---online) |
| 2026-09-27 19:10 | S5.4: o cancelamento MCP chega ao request HTTP pelo drop estruturado (sem token extra); provado por teste e por mutação; 197/207 verdes | [D-077](#d-077--cancelamento-até-o-http) |
| 2026-09-27 19:14 | S5.5: prazo de descoberta com `interrupted` e evidência preservada; `--jev-max-source-bytes` limita a fonte renderizada; 200/210 verdes | [D-078](#d-078--prazo-de-descoberta-e-limite-de-fonte) |
| 2026-09-27 19:16 | S5.6: texto remoto sanitizado, limitado e com a credencial redigida; o `Retry-After` era o único vazamento possível; 201/212 verdes | [D-079](#d-079--redaction-de-texto-remoto) |
| 2026-09-27 19:28 | S5.7–S5.9: lookahead de um nível, `--jev-lookahead-max`, ganho além do Ripwire no status; ao vivo acha `src/budget.rs` (p=0,90), mas os 24 requests padrão se esgotam na admissão em chamada fria (decisão pendente); 2ª falha intermitente não reproduzida | [D-080](#d-080--lookahead-de-um-nível) |
| 2026-09-27 19:35 | Usuário escolheu previews de 4 KiB no lookahead e ordem por probabilidade; a frio com os padrões, `src/budget.rs` aparece (p=0,89) em 19 requests; 3ª falha intermitente | [D-081](#d-081--equilíbrio-do-lookahead) |
| 2026-09-27 19:41 | S5.10–S5.11: as 15 métricas do §23.11 em `status.online.metrics` e as etapas online em `recent_requests[].stages`; só contagens e tempos; 213/224 verdes | [D-082](#d-082--métricas-e-etapas-online) |
| 2026-09-27 19:45 | S5.12: `doctor --jev-probe` envia uma pergunta sintética embutida no binário; ao vivo, `jev-1.13.0` respondeu em 304 ms; 218/229 verdes | [D-083](#d-083--doctor---jev-probe) |
| 2026-09-27 19:49 | S5.13: `install --online` acrescenta a flag e referencia a chave pelo nome (`${VAR}` no Claude Code, `env_vars` no Codex, validado pelo parser do Codex 0.157); hooks continuam offline; 219/230 verdes | [D-084](#d-084--install---online) |
| 2026-09-27 19:51 | S5.14: dois testes live ignorados (corpus sintético e caminho completo com Ripwire real); ao vivo verdes, digest idêntico ao S4.0b; 219/230 verdes, 4 ignorados no `online` | [D-085](#d-085--testes-live) |
| 2026-09-27 19:53 | Documentação da Fase 5 (README, skill, AGENTS.md, PRD); ponto de parada 4: Fases 4 e 5 completas, exceto o A/B; falha intermitente identificada (`a_hung_model_is_killed_at_the_hard_limit`) e corrigida | [D-086](#d-086--documentação-e-ponto-de-parada-4) |
| 2026-09-27 19:56 | Branch `fase-4-online` publicado e PR #1 aberto para o `master` | [D-087](#d-087--pr-das-fases-4-e-5) |
| 2026-09-27 20:27 | CI do PR #1: 1ª execução falhou por ETXTBSY (corrida pré-existente, Linux), 2ª passou; merge bloqueado pelo classificador de permissões; revisão `/tdd` com 17 achados, todos tratados no PR, incluindo um defeito de produto (resposta desconhecida não marcava `incomplete`) | [D-088](#d-088--ci-revisão-tdd-e-correções) |
| 2026-09-27 23:38 | `/security-review` do PR #1: nenhuma vulnerabilidade acima do limiar; das duas observações, `*.env` sem ponto passou a ser nome sensível | [D-089](#d-089--revisão-de-segurança) |
| 2026-09-28 00:12 | README: referências conferidas após o arquivamento em `spec/old/` (todas válidas); citações "PRD §x" viram links para as seções do PRD atual | [D-090](#d-090--links-do-readme-para-o-prd) |
| 2026-09-28 16:15 | Revisão do repositório: cinco defeitos de robustez corrigidos em TDD — dois panics do leitor tolerante, `dedup` sobre vetor não ordenado, bloco de `memory_recall` descartado em silêncio, espera de nota por polling e caminho não-UTF-8 no `install` | [D-091](#d-091--revisão-do-repositório-e-correções-de-robustez) |
| 2026-09-28 16:34 | As duas observações do D-091 corrigidas em TDD: o registro `Inflight` não guarda mais o id de um `tools/call` que o SDK rejeita antes do handler, e uma nota servida pela geração de outra chamada é marcada `cached` | [D-092](#d-092--vazamento-do-inflight-e-cache-hit-de-nota) |
| 2026-09-28 16:45 | As duas ressalvas do D-092 fechadas: o `install` valida o workspace antes de tocar o disco (testável em qualquer plataforma) e o registro `Inflight` ganhou teto com remoção do mais antigo | [D-093](#d-093--fechamento-das-ressalvas-do-install-e-do-inflight) |
| 2026-09-28 16:52 | Teto do `Inflight` revertido por decisão do usuário: a convenção de testar só por costuras públicas pesa mais que a defesa em profundidade sem defeito demonstrado | [D-094](#d-094--reversão-do-teto-do-inflight) |
| 2026-09-28 17:47 | `spec/prompt/ci-cd.md` preenchido com os fatos do código, traduzido para o português e auditado quanto a segurança e práticas de DevOps | [D-095](#d-095--prompt-de-testes-de-propriedade-e-cicd) |
| 2026-09-28 18:20 | Revisão de arquitetura: 10 gargalos medidos e ordenados; `snapshot` fica 2–4x mais rápido, o gate paga 2 idas e voltas em vez de 3, e o fan-out dos `edit_check` foi revertido por colidir com RF-14 | [D-096](#d-096--gargalos-de-arquitetura-medidos-e-os-dois-primeiros-corrigidos) |
| 2026-09-28 19:47 | Teto nos três caches sem limite, dimensionado por medição: `SemanticCache` em 4.000, `SessionMemory` em 5.000, notas em 500, despejo do mais antigo | [D-097](#d-097--teto-nos-três-caches-medido-antes-de-escolher-os-números) |
| 2026-09-28 20:05 | `status()` deixa de pagar uma ida e volta upstream por leitura: a sonda de disponibilidade vale por `STATUS_PROBE`; 10 leituras caem de 220 para 22 ms a 20 ms de RTT, e um ripwire ocupado de 3 s para 1 s | [D-098](#d-098--a-sonda-de-disponibilidade-do-status-reaproveitada-por-uma-janela) |
| 2026-09-28 20:18 | O `budget_tokens` passa a ter teto aplicado (100.000, o que o schema MCP já declarava sem impor) e o shaping do envelope deixa de re-serializar o envelope por candidato: 16x no orçamento padrão e 48x no teto | [D-099](#d-099--teto-aplicado-no-budget_tokens-e-shaping-do-envelope-em-tempo-linear) |
| 2026-09-28 20:32 | Itens 7 e 10 medidos e **recusados** — as duas premissas estavam erradas e a "otimização" do merge era 3x mais lenta; e os números do D-096 ao D-099 refeitos em release, porque os publicados eram de build debug | [D-100](#d-100--itens-7-e-10-medidos-e-recusados-e-os-números-do-d-096-ao-d-099-refeitos-em-release) |
| 2026-09-28 20:48 | Proposta do item 4 em `spec/plan/`: ~43 ms de overhead fixo por evento de hook, dos quais ~38 são duas subidas de processo; cinco opções comparadas, e a recomendação é a barata e isolada (não subir um processo só para ler a versão) | [D-101](#d-101--proposta-para-o-item-4-o-ripwire-por-evento-de-hook) |
| 2026-09-28 21:02 | O teste-ouro do D-099 fixava `shown` em números de **uma** máquina e quebrou no CI: `provenance.workspace` carrega o caminho do workspace, ~40 bytes mais curto no Linux. Trocado por um limite de desperdício medido em tempo de execução | [D-102](#d-102--o-teste-ouro-do-d-099-era-dependente-de-plataforma-e-deixou-o-master-vermelho) |
| 2026-09-28 21:34 | Revisão dos testes-ouro: só um era sensível a plataforma, e ele pegava um **defeito real** — `add_notes` estourava itens cujo corpo já tinha ido ao modelo local. Corrigido reservando a escrituração escrita após o encaixe | [D-103](#d-103--uma-nota-não-custa-mais-um-item-que-já-foi-evidência) |
| 2026-09-28 22:09 | Itens 2 e 5 decididos: o precheck do `is_fresh` **recusado** (ele pularia a reverificação de elegibilidade, que é a fronteira de consentimento) e o fan-out do `context_after_edit` **feito** nos dois laços, 3,6–4,0x e custo plano no número de símbolos | [D-104](#d-104--decisão-dos-itens-2-e-5-recusado-e-feito) |
| 2026-09-28 22:28 | Item 4 fechado na opção B: a versão do ripwire vem do estado de sessão em vez de um processo por evento. E o ripwire real, agora no PATH, **derruba a tese central da proposta** — C e D ficam recusadas, E é a única que sobra | [D-105](#d-105--a-versão-do-ripwire-deixa-de-custar-um-processo-por-evento-de-hook) |
| 2026-09-28 22:43 | Opção E do item 4: uma rajada de edições passa a ser **uma** pergunta ao ripwire em vez de uma por edição — medido 1 injeção em 12 edições, cada uma custando ~99 ms jogados fora; 12 edições caem de 1169 para 278 ms | [D-106](#d-106--uma-rajada-de-edições-é-uma-pergunta-não-uma-por-edição) |
| 2026-09-28 23:05 | Fatia A da proposta de PBT/CI: workflow com dois jobs, `permissions` mínimo, actions por SHA, `--locked`, timeout e `concurrency`; `forbid(unsafe_code)`, `deny(print_stdout)`, porta do CA-10 e guarda de fixture — os quatro passavam limpos antes de serem exigidos | [D-107](#d-107--ci-endurecido-dois-jobs-e-quatro-promessas-viram-portas) |
| 2026-09-28 23:14 | Fatia B: `deny.toml` com as quatro seções verdes (allowlist exata de 8 licenças, não um superconjunto generoso), `cargo-deny` **agendado no `master` e nunca em PR**, e dependabot com a política de pin do `rust-mcp-sdk` | [D-108](#d-108--cadeia-de-suprimentos-cargo-deny-agendado-e-dependabot) |
| 2026-09-28 23:28 | Fatia C: 22 propriedades sobre as superfícies puras, e o achado que elas existiam para achar — um segredo com caractere não-ASCII vazava seu esqueleto ASCII para status, log e agente | [D-109](#d-109--primeiras-propriedades-e-um-vazamento-de-credencial-que-elas-fecharam) |
| 2026-09-28 23:36 | Fatia D: 12 propriedades (P0.4, P0.10, P0.13, P1.1, P1.2), `local::wrap` extraído para o controle de injeção ser alcançável, e a ordem prometida no P0.4 do prompt corrigida | [D-110](#d-110--fatia-d-doze-propriedades-e-uma-afirmação-do-prompt-que-não-se-sustenta) |
| 2026-09-28 23:48 | Fatia E: `markup::parse` **abortava o processo** com 10 000 elementos aninhados (estouro de pilha, não capturável); teto de profundidade, `markup` a `pub`, e o P0.11 pela costura pública | [D-111](#d-111--fatia-e-o-leitor-tolerante-derrubava-o-processo-por-aninhamento) |
| 2026-09-29 00:00 | Fatia F: P0.1, P0.2 e P0.3 com tempdir; nenhum defeito nas duas fronteiras de segurança, mas **quatro** das minhas asserções não testavam nada e só a mutação mostrou | [D-112](#d-112--fatia-f-duas-fronteiras-de-segurança-fuzzadas-e-quatro-testes-meus-que-não-testavam-nada) |
| 2026-09-29 00:08 | Fatia G: P1.3 (escalonador) — teto de voo, orçamento de requisições contra o oráculo do classificador, e resposta que nunca migra de pergunta; a proposta de PBT/CI está cumprida | [D-113](#d-113--fatia-g-o-escalonador-e-a-quarta-vez-que-o-instrumento-era-o-problema) |
| 2026-09-29 00:29 | O `sha2` 0.11 é recusado: ele **não** muda o digest (premissa minha, errada), e subir o nosso direto apenas **duplica** o crate, porque o `rust-mcp-sdk` pinado traz o 0.10 | [D-114](#d-114--o-sha2-011-é-recusado-e-uma-premissa-minha-estava-errada) |
| 2026-09-29 09:01 | Diagrama de arquitetura versionado em `spec/diagrams/`: fonte JSON do archify (a fonte da verdade) e HTML entregue, com fontes fixadas no commit `5daaf27` | [D-115](#d-115--diagrama-de-arquitetura-versionado) |
| 2026-09-30 23:36 | Plano e instrumentos dos itens 1 e 2: `ripwire-eval` (A/B do §16.2, §17 e §23.15) e `hook-stats` (§21.3); o `session_hits` dos hooks morria com o processo, e o clone do A/B vazava a resposta das tarefas tiradas do histórico | [D-116](#d-116--plano-da-avaliação-ab-e-de-session_hits-em-uso-real) |
| 2026-10-01 01:06 | Corpus real (32 tarefas em três repositórios, dois privados, fora deste repositório) e o que montá-lo ensinou: hooks e índice de outra ferramenta versionados num repositório, `setup`/`env`/`teardown`, `validate`, e um `check` que falha sem causa provada | [D-117](#d-117--o-corpus-real-três-repositórios-e-duas-falhas-de-isolamento) |
| 2026-10-01 07:50 | Revisão do PR #29: a guarda de shell enxerga atribuições, invólucros, `sh -c` e aspas; `fix` validado como commit; edição do agente num arquivo que o `setup` tocou volta a contar. E o `handoff.md` | [D-118](#d-118--revisão-do-pr-29-e-handoff) |
| 2026-10-01 08:14 | Duas pendências do handoff fechadas: o `sha2` >= 0.11 vai para o `ignore` do dependabot, e os links dos planos no PRD, no changelog e nos próprios planos passam a apontar para `spec/plan/` | [D-119](#d-119--pendências-do-handoff-sha2-no-dependabot-e-links-dos-planos) |
| 2026-10-01 08:46 | O cancelamento sob HTTP/2 ganha teste: um fixture `h2` (h2c) mostra que cada stream em voo recebe `RST_STREAM(CANCEL)`; `h2` entra como dev-dependency, já presente no grafo pelo `reqwest` | [D-120](#d-120--o-cancelamento-sob-http2-ganha-teste) |
| 2026-10-01 13:28 | Três mecanismos reproduzem o sintoma do D-117 num corpus de diagnóstico (a causa daquela rodada segue sem prova): a porta fixa do endpoint de teste do repositório A (`eaddrinuse`), a data (provada com o relógio congelado) e, fraca, a carga. O Postgres disputado sozinho não derrubou nada. Regra nova: cada tarefa do A fixa relógio e porta no `env` | [D-121](#d-121--três-mecanismos-que-reproduzem-as-falhas-de-validação-do-d-117) |
| 2026-10-01 15:20 | A barra de status entra no PRD como §24 (a spec `spec/status-bar.md`, fundida e removida), o plano vai para `spec/plan/`, e a barra entra no roadmap antes da Fase 6 | [D-122](#d-122--a-barra-de-status-entra-no-prd) |
| 2026-10-01 16:40 | A barra de status do Claude Code (`statusline`, projeção publicada pelos hooks, `install --statusline`) é implementada em 9 tarefas por subagentes; 61 testes novos (384 padrão, 398 com `online`); p95 de 2,8 ms medido em release; **validação manual e fixture de payload real pendentes** | [D-123](#d-123--a-barra-de-status-é-implementada) |
| 2026-10-01 18:10 | Com `--color always`, `hooks off` fica vermelho e `hooks on` azul claro (`38;5;117`); `hooks sem dados` segue sem cor; 1 teste novo (395 padrão, 409 com `online`) | [D-124](#d-124--cores-do-estado-dos-hooks-na-barra) |
| 2026-10-01 18:40 | O marcador `#ripwire-off`/`#ripwire-on` só vale como palavra inteira no fim ou no começo do prompt; citado no meio do texto (um relatório de subagente que o mencionava pausou os hooks de uma sessão real) não altera nada; 1 teste novo (396 padrão, 410 com `online`) | [D-125](#d-125--o-marcador-de-opt-out-só-vale-na-borda-do-prompt) |
| 2026-10-01 19:10 | O marcador `#ripwire-off`/`#ripwire-on` vale mesmo quando o ripwire não sobe: a pausa é confirmada e salva, a retomada é salva antes de a falha ser reportada; fecha o defeito registrado no D-123; 1 teste novo (397 padrão, 411 com `online`) | [D-126](#d-126--o-marcador-vale-mesmo-sem-ripwire) |
| 2026-10-01 21:00 | As pendências menores da barra de status fechadas (D-123): rótulo do modelo, caracteres invisíveis, `reuso` saturado, `ctx` por campo, leitura e escrita privadas sem seguir links, `hook-stats` sem sessões vazias, nota e propriedade do `install`; 19 testes novos, e 3 na Revisão (419 padrão, 433 com `online`) | [D-127](#d-127--pendências-menores-da-barra-de-status) |
| 2026-10-01 20:43 | Validação manual da barra (§24.10) numa sessão real do Claude Code 2.1.285: barra e snapshot batem em todos os passos, payload real confere com §24.2/§24.8; segunda rodada com o comando instalado igual; 6 divergências registradas (a 1 e a 3 eram erros do roteiro; a 2 é um ponto cego, edições por Bash não chegam ao hook; a 4 é conforme por desenho; a 5 é rótulo ambíguo; a 6 conta certo, mas injeta envelope só com limitações; decisões pendentes); fixture `tests/fixtures/statusline/claude_code.json` e 1 teste novo (420 padrão, 434 com `online`); fecha as pendências do D-123 | [D-128](#d-128--validação-manual-da-barra-e-fixture-de-payload-real) |
| 2026-10-01 21:50 | Edições feitas pelo shell chegam ao hook de edição: o `PostToolUse` do Claude Code casa `Bash`, e uma impressão digital do `git status` decide, antes de subir o ripwire, se o comando mudou arquivos; só leitura não sobe o ripwire; uma árvore lenta ou suja demais desliga a detecção pela sessão; fecha a divergência 2 do D-128; 32 testes novos (457 padrão, 471 com `online`) | [D-129](#d-129--edições-pelo-shell-chegam-ao-hook-de-edição) |
| 2026-10-01 23:00 | Fecha as divergências 5 e 6 do D-128: no `--detail`, `último contexto` ganha a própria idade e a do snapshot vira `visto há`; no primeiro prompt, um envelope só com limitações não é injetado nem conta em `inj` | [D-130](#d-130--duas-idades-no-detalhe-e-o-primeiro-prompt-sem-conteúdo-não-é-injetado) |
| 2026-10-01 23:16 | Fecha a pendência `bashEditDiff` do D-129: a lista de arquivos que o próprio Claude Code manda no `PostToolUse` do Bash substitui a impressão do git; depois do primeiro payload com o campo, a sessão não chama mais o `git`, e a impressão fica para versões que não o mandam | [D-131](#d-131--a-lista-do-próprio-claude-code-substitui-a-impressão-do-git) |
| 2026-10-01 23:40 | Documentação alinhada ao D-131: o exemplo `integrations/claude-code/settings.json` ganha `Bash` no matcher do `PostToolUse` (como o `install` grava desde o D-129), o PRD deixa de dar a validação da barra como pendente, o `handoff.md` vai até o D-131, com o campo `agent` como pendência, e o diagrama ganha a barra de status e o `git` | [D-132](#d-132--documentação-alinhada-ao-d-131) |
| 2026-10-02 12:15 | Auditoria da documentação contra o código: README e PRD §8.4 ganham a coalescência de edições do D-106 (`--edit-interval-ms`) e os orçamentos dos hooks; o README ganha `prompt --budget`, `--jev-provider`, as flags de binário e prazo do `ripwire-eval` e a procedência atual das fixtures | [D-133](#d-133--auditoria-da-documentação-contra-o-código) |
| 2026-10-03 12:36 | Plano de implementação do `--memory` ([`spec/plan/jev-mem-plan.md`](plan/jev-mem-plan.md)) a partir do PRD `docs/jev-mem-prd.md`: seis fases, TDD obrigatório por tarefa (teste vermelho, código mínimo, mutação, documentação afetada, portões), 16 achados de validação contra o código e 5 decisões pendentes do mantenedor; nenhum código de produção; linha de base 462/476 testes verdes | [D-134](#d-134--plano-de-implementação-do---memory) |
| 2026-10-03 12:50 | Aceitas as cinco decisões pendentes do plano do `--memory`: `memory add` entra na Fase 1; `--online` passa a valer também em `memory drain`; o hook liga a coleta com `hook --memory` (só spool local, sem HTTP, gravado por `install --memory`); `memory resume` reativa a coleta depois de `forget --all`; a Fase 2 pode começar antes do A/B do `--online`, como experimental | [D-135](#d-135--decisões-pd-1-a-pd-5-do---memory) |
| 2026-10-03 13:05 | Fase 0 do plano do `--memory`: o PRD jev-mem passa à v0.3, reconciliado com o estudo `docs/jev-mem.md` e o PDF (mesmo hash; citações do paper e do broker conferem; seis divergências do estudo decididas a favor do PRD) e com as superfícies do D-135 no §4 (`memory add`, `memory resume`, `hook --memory`, `install --memory`, `memory drain --online`) | [D-136](#d-136--fase-0-do---memory-prd-jev-mem-v03) |
| 2026-10-03 15:12 | Fase 1 do plano do `--memory` feita em TDD (T1.1 a T1.16, um commit por tarefa, mutação em cada uma): `--memory` e `--memory-*` no parse; registro `memory/v1`, identidade, admissão, relógio e sequência; store privado com spool, snapshot, tetos, lock, retenção, `forget` com tombstones e revogação; `memory status\|forget\|add\|resume`; coleta pelas tools e pelo `hook --memory`; `install`/`doctor`. O `serve --memory` ainda não liga a coleta (T2.11) | [D-137](#d-137--fase-1-do---memory-store-e-coleta) |
| 2026-10-03 17:00 | Fase 2 do plano do `--memory` (controle Jev) feita em TDD (T2.1 a T2.13; T2.0 escrita, pendente de rodada com a chave): Choice e pedidos de estado, decisões tipadas, transporte comum, `memory-prompts/v1`, fila com leases por lock e quota de 24 h, worker com typing, candidatos e relações, commit por par, falhas do provider, teto único de requisições, worker no `serve --memory` e `memory drain --online`, métricas de custo; PRD principal §23.1/§23.2/§23.3/§23.5 autorizam o worker | [D-138](#d-138--fase-2-do---memory-controle-jev) |
| 2026-10-03 21:33 | Fase 3 do plano do `--memory` (leitura e entrega) feita em TDD (T3.1 a T3.10; T3.11, validação nos hosts, pendente e manual): índice lexical e de entidades com RRF, routing, scoring, beam e limites, parada, prazo de 750 ms, fontes mudadas omitidas e revalidadas, `memories[]` e `provenance.memory`, orçamento da memória com reserva, seção legível no texto MCP, leitura paralela em `context_for_task` com snapshot quente, hooks prontos para memórias; revisão com 12 achados corrigidos, entre eles a quota em `quota.json` e a chave do cache pela geração | [D-139](#d-139--fase-3-do---memory-leitura-e-entrega) |
| 2026-10-03 22:52 | Fase 4 do plano do `--memory` (consolidação) feita em TDD (T4.1 a T4.3): cadência durável de 20 enriquecimentos ou 24 h, sem timer entre processos; rodadas de até 4 pares, 20 perguntas, 5 s e 4 tentativas, com cursor; decisões por par e `RepresentationDecision`, ligação `linked` a partir de 0,60, originais nunca apagados; nota derivada só pelo gate (`merge`/`promote` ≥ 0,85, contradição < 0,85), `memory-consolidation/v1`, validador de caminhos e IDs, cache só com versão confiável do sumarizador; revisão com um achado alto (rodada com commit falho comprada de novo a cada tick) e três médios corrigidos, entre eles os pares gravados pelo enriquecimento | [D-140](#d-140--fase-4-do---memory-consolidação) |
| 2026-10-03 23:49 | Recorte da Fase 5 do `--memory` decidido pelo mantenedor: o braço C usa uma flag nova e experimental do `serve`, `--memory-selection deterministic` (mesma coleta e store, sem worker de enriquecimento, leitura pelas âncoras locais com revalidação, identidade separada); o corpus do eval ganha `sequence`, sessões em ordem no mesmo caminho e store por (sequência, braço, repetição) | [D-141](#d-141--recorte-da-fase-5-do---memory-braço-determinístico-e-sequências) |
| 2026-10-04 01:01 | Fase 5 do plano do `--memory` (avaliação) feita em TDD (T5.0 a T5.2; T5.3, a rodada, manual): `serve --memory-selection deterministic`; braços `broker-memory` e `broker-memory-deterministic` no `ripwire-eval`; `sequence` no corpus, com store por rodada; relatório com recuperação, ingestão e latência do agente separadas, jobs deixados por sessão e versões; revisão com quatro achados médios corrigidos e as divergências do PRD §14 registradas para a T5.3 | [D-142](#d-142--fase-5-do---memory-avaliação) |
| 2026-10-04 03:40 | Auditoria do sistema (ferramentas do ripwire, clippy pedante e cinco revisores só de leitura, ~100 achados): os cinco defeitos mais graves corrigidos em TDD — o corpus por caminho relativo e as edições commitadas no eval, a sessão restaurada que deixava de lembrar, o `Retry-After` que derrubava o worker e o símbolo desconhecido que derrubava o `context_after_edit`; o resto registrado | [D-143](#d-143--auditoria-de-2026-10-04-os-cinco-defeitos-mais-graves) |
| 2026-10-04 04:40 | Achados médios da auditoria corrigidos em TDD (16, mais um achado no caminho): roteador por início de palavra, hook que só lança o ripwire quando vai perguntar, variáveis de diretório vazias ou relativas ignoradas, três do online, três da memória, quatro do eval, o TOML do Codex, o dedup de corpos e de riscos e o resumo; a leitura bloqueante do online fica registrada, sem teste determinístico | [D-144](#d-144--auditoria-de-2026-10-04-os-achados-médios) |
| 2026-10-04 11:04 | Documentação sincronizada com o código depois da auditoria: status do `--memory` no PRD jev-mem, no README e no PRD principal; os seis braços do eval; o resumo com "found"; os tetos de `Retry-After`; o mapa de arquivos e a evidência do plano; a ordem do índice do changelog; o handoff | [D-145](#d-145--documentação-sincronizada-com-o-código-depois-da-auditoria) |
| 2026-10-04 14:00 | Revisão de 2026-10-04: os cinco achados de maior impacto em produção corrigidos em TDD — leitura e hash do online no pool bloqueante, snapshot lido pelo arquivo verificado (TOCTOU), chave do provedor fora dos processos filhos, prazo de 5 s no `ripwire --version` e erros do worker de memória ditos uma vez no stderr | [D-146](#d-146--revisão-de-2026-10-04-os-cinco-de-maior-impacto) |
| 2026-10-04 18:30 | Achados baixos da CLI, dos hooks, do instalador e do estado, em TDD: EPIPE no hook, relógio para trás, `--help` dentro da tarefa, números truncados, `serve --state-dir`, prazo do comando de versão, poda de sessões de 30 dias, hooks do instalador por programa, estado lido sem seguir link nem travar em FIFO, summarizer que escreve e lê junto com teto de 1 MiB, watcher que confere o início do processo, uma versão por `doctor`; código morto e simplificações da área | [D-147](#d-147--achados-baixos-da-cli-dos-hooks-e-do-estado) |
| 2026-10-04 19:40 | Achados baixos do núcleo MCP, em TDD: símbolos além do limite nomeados, corte declarado só sobre conteúdo mostrado, tarefa vazia recusada, status que não acusa queda com o broker conectado, `isError` do upstream como recusa, `affected` ausente sem dizer que o gate não conclui, cancelamento atômico e registro de chamadas com guarda de drop; a poda de sessões respeita o lock (CodeRabbit no PR #58); simplificações do `broker`, do `normalize` e do roteador | [D-148](#d-148--achados-baixos-do-núcleo-mcp) |
| 2026-10-04 21:25 | Achados baixos do modo online, em TDD: metades de um lote obsoleto contadas uma vez, `Retry-After` além de `u64` como espera máxima, ganho além do ripwire sem os arquivos descartados, `last_error` como a falha mais recente, credencial recusada que para a descoberta inteira, mais arquivos de segredo fora do envio; métricas `jev_*` com `--memory` documentadas; um mapa FIFO limitado para os dois caches, o `discover` em etapas | [D-149](#d-149--achados-baixos-do-modo-online) |
| 2026-10-04 22:15 | Achados baixos da memória, primeira parte, em TDD: gasto de leitura que não chegou à quota gravado pela leitura seguinte, leitura com uma requisição sem gastá-la, arquivos de lease e temporários de escritor morto apagados com o job e o nó, `memory drain` que perde o slot diz ocupado, worker esperando o store no pool bloqueante (grupo 3), id adulterado recusado sem bloquear os outros jobs | [D-150](#d-150--achados-baixos-da-memória-primeira-parte) |
| 2026-10-05 00:30 | Achados baixos da memória, segunda parte, e do eval, em TDD: lease só sai livre e `finish` velho não assenta nada, somas da quota saturam, `memory retry` alcança jobs adiados, ingest perto do teto toma o que cabe, pânico do worker dito (grupo 3); guarda de shell que vê opções, palavras-chave, `-lc`, `xargs` e `find -exec`, `{repo}`/`{fix}` como uma palavra, `spent` só em braço com memória, ids de tarefa recusados, CLI do `ripwire-eval`, `history_incomplete` fora das médias, sessão cortada pela API inválida e prompt longo que segurava o timeout (grupo 3) | [D-151](#d-151--achados-baixos-da-memória-segunda-parte-e-do-eval) |
| 2026-10-05 02:30 | Leitor do workspace abre cada componente por `openat` sem seguir link (crate `rustix`): um diretório do caminho trocado por link depois das conferências não leva mais para fora do workspace | [D-152](#d-152--leitor-do-workspace-por-openat) |
| 2026-10-06 15:15 | Repositório migrado da organização `CeciApp` para a conta `aquental`: remoto `origin` atualizado, URLs do diagrama de arquitetura trocadas, histórico (D-054, D-055) mantido | [D-153](#d-153--migração-do-repositório-para-aquental) |
| 2026-10-06 15:52 | A barra mostra o servidor vivo do workspace: `[jev:N]` (requisições ao Jev), com `--memory` `[mem: retr N, stor M]` (leituras e gravações da memória), nos últimos 5 s, e `(online)` no fim; um arquivo por processo `serve`, renovado a cada 10 s e ignorado depois de 30 s | [D-154](#d-154--o-servidor-na-barra-jev-memória-e-online) |
| 2026-10-06 16:34 | Sem chave o servidor online sobe sem chamar o Jev (`no_jev_api_key`, `[jev: no key]`); chave malformada ou recusada mostra `[jev: invalid key]`; `--log` grava cada troca com o Jev em `jev.log` (enviado, recebido, duração); o invariante 3 do §23 e o CA-ONLINE-02 foram revistos | [D-155](#d-155--sem-chave-chave-recusada-e-o-log-do-jev) |
| 2026-10-06 18:06 | Leitura de memória: tentativa ao Jev de 250 para 450 ms, contada do envio (a espera por vaga sai só do prazo); prazo de 750 para 850 ms; prazo esgotado sem nada validado entrega as âncoras locais como `deterministic_rank`, degradado; o teste do eval deixa de herdar a chave do Jev | [D-156](#d-156--prazos-da-leitura-de-memória-e-recurso-local) |
| 2026-10-06 19:00 | Plano para distribuir o broker como plugin do Claude Code (Etapa 1) e dar-lhe um mod (Etapa 2), `spec/plan/mod-plan.md`; sete decisões: binário por script explícito com SHA-256 fixado, raiz em `integrations/claude-code/`, servidor `broker`, marketplace `aquental`, interruptor mod ↔ clássico pelo ambiente, versão fixada igual ao release, chave do Jev como opção sensível | [D-157](#d-157--plano-do-plugin-e-do-mod-do-claude-code) |
| 2026-10-06 20:15 | Etapa 1 do plugin, os arquivos e os testes: manifesto, resolvedor `scripts/broker`, `userConfig` com os textos de consentimento do `install`, hooks em forma exec, servidor `broker`, `install-binary.sh` com SHA-256, `check` no `SessionStart`, marketplace `aquental`, job `plugin` no CI; pendentes as verificações numa sessão real, o release e a Etapa 2 | [D-158](#d-158--etapa-1-do-plugin-os-arquivos-e-os-testes) |
| 2026-10-06 21:12 | Etapa 2 do plugin, o mod: `hooks/register.ts` responde os três momentos pelo servidor MCP já conectado, com as regras de `hook::plan` e o estado em `$.state`; interruptor com os hooks clássicos; faixa acima do prompt e `/ripwire-status`; paridade por `hook::decide` e um golden; o prompt do portão não volta ao próprio mod; pendências do mantenedor no §5a do plano | [D-159](#d-159--etapa-2-do-plugin-o-mod) |
| 2026-10-06 22:21 | Workflow de release: a tag `v*` igual à versão do `Cargo.toml` roda os portões do `rust.yml`, compila com `--features online` para os quatro alvos do `install-binary.sh`, publica `ripwire-broker-<tag>-<alvo>.tar.gz` e `SHA256SUMS` num release que só sai do rascunho com tudo no lugar; o mantenedor autorizou a tag `v0.1.0` | [D-160](#d-160--workflow-de-release) |
| 2026-10-06 23:10 | Claude Code 2.1.292: o canal `stable` do instalador parava no 2.1.285; com o 2.1.292 o mod carrega e o kit roda sem `CLAUDE_CODE_ENABLE_FUNCTION_HOOKS`, que sai dos portões, do CI e dos READMEs; o job `plugin` fixa o 2.1.292 | [D-161](#d-161--claude-code-21292-sem-a-variável-dos-mods) |
| 2026-10-07 01:20 | Trabalho futuro (T6.2): um braço `broker-plugin` no eval, que carregue o plugin com `--plugin-dir`, fica proposto e não feito; o que ele exigiria do `src/eval/arm.rs` (os dois nomes do servidor do plugin) e por que esperar | [D-162](#d-162--trabalho-futuro-o-braço-broker-plugin-do-eval) |
| 2026-10-09 16:30 | Sem `session_id` na entrada do host, a barra mostra `hooks sem sessão` em vez de `hooks sem dados`: sem ele nenhum retrato pode ser lido, e o texto antigo parecia acusar os hooks; 1 teste novo, 6 expectativas ajustadas | [D-163](#d-163--hooks-sem-sessão-quando-falta-o-session_id) |
| 2026-10-09 18:00 | `--memory-debug-log`: com `--memory`, cada evento da memória (coleta, spool, ingestão, enriquecimento, consolidação, leitura, retenção, esquecimento, worker) vira uma linha em `debug.log` ao lado do store, escrita por todos os processos do workspace, para `tail -F`; ids, contagens e motivos, nunca conteúdo; rotação em 10 MiB; o `install` passa a flag ao servidor e aos hooks | [D-164](#d-164----memory-debug-log-a-memória-acompanhada-ao-vivo) |
| 2026-10-09 19:00 | A leitura de memória faz menos idas e voltas ao Jev: o routing vai na mesma request do primeiro scoring, e sem nenhum candidato aceito a leitura termina em `empty` sem a request de stopping. Medido: a latência do Jev não depende das perguntas por request (217 chamadas, r = −0,06); uma leitura que estourava os 850 ms em 3 requests passa a 1–2 requests, 290–560 ms. Uma request basta para ler (revê o D-150). Num A/B da leitura contra o Jev, a seleção não mudou (mesmo conjunto em 65 de 66 leituras; a única diferença foi o recurso local) e a mediana caiu de 782 para 524 ms | [D-165](#d-165--a-leitura-de-memória-em-menos-idas-e-voltas) |
| 2026-10-09 22:30 | `--jev-provider cloudflare`: o Clef da Cloudflare (Workers AI) no lugar do Jev, pelo mesmo protocolo. O provider decide a URL, desembrulha o envelope `{success, errors, messages, result}` e limita o pedido a 64 perguntas; `--jev-account-id` é obrigatório com ele e recusado sem ele; a credencial vem da mesma variável; o account id é redigido no `jev.log`. Padrão `typesafe`, sem mudança para quem não passa a flag. Rodado contra a Cloudflare real: o transporte funciona nos dois modelos; com os limiares do Jev, o `clef` admite o mesmo que o Jev no corpus sintético e o `clef-flash` (o padrão) rejeita o arquivo de teste | [D-166](#d-166----jev-provider-cloudflare) |
| 2026-10-10 00:15 | Pendências do handoff: 14 itens que nenhum binário alcançava saíram, com os testes que só os testavam (a lista veio do compilador, numa cópia com tudo `pub(crate)`); o `Drop` do `Unfinished` recupera o lock envenenado em vez de dar `unwrap`; o diagrama ganhou a Cloudflare; o `sha2` foi revisto e segue preso; a Cloudflare não será o provider | [D-167](#d-167--código-sem-uso-mutex-no-drop-diagrama) |
| 2026-10-10 01:30 | S3.15: `--summarizer-cache` guarda as notas do modelo local em `<state-dir>/notes/`, um arquivo privado por workspace, e um servidor novo parte delas. Opt-in; o arquivo é lido como dado não confiável. Decidido com 17 sessões e 44,6% de repetição entre sessões. A T3.11 foi tentada num Claude Code real: a memória é coletada e enriquecida, mas a leitura não manteve nenhuma | [D-168](#d-168--s315-cache-persistente-de-notas) |
| 2026-10-10 09:45 | Roteiro dos testes pendentes, e três deles rodados: os testes ao vivo contra o Jev passam (3 de 3), o SLO do `hook --memory` passa (p95 +7,3 ms), e o overhead de batching e merge deu p95 15,8 ms, o dobro dos 8,3 ms de antes e ainda longe da meta de 75 ms | [D-169](#d-169--roteiro-dos-testes-pendentes-e-três-medições) |
| 2026-10-10 13:10 | O SLO do `hook --memory` passa a ser medido pelo próprio hook: cada linha `collect` do `debug.log` termina com a duração, e o hook escreve uma linha `setup`. p95 de 9,5 a 9,9 ms em 16 rodadas (limite 10). A diferença de relógio entre dois hooks inteiros tem p95 de 6 ms com acréscimo zero e não serve para a cauda | [D-170](#d-170--o-slo-do-hook---memory-medido-pelo-próprio-hook) |
| 2026-10-10 14:10 | A leitura de memória foi reproduzida e diagnosticada: ela funciona, e recusa as observações automáticas porque o texto delas não diz sobre o que a análise foi (0,20 e 0,16 contra 0,60; uma nota explícita teve 0,91). O PRD jev-mem vai à v0.4 e libera o texto enriquecido `memory-observation/v2`; a implementação é a T3.12 | [D-171](#d-171--a-leitura-recusa-as-observações-automáticas-prd-v04) |
| 2026-10-10 17:50 | T3.12: as observações automáticas passam a dizer, só por nome, o que a análise achou (`memory-observation/v2`, `memory-policy/v2`): símbolos que o Ripwire resolveu, dependentes, testes ligados e o `kind` dos achados. O aceite manual não passou: a relevância da observação de edição foi de 0,20 para 0,48, contra a barra de 0,60 (`kept=0`). A tarefa fica aberta | [D-172](#d-172--t312-o-texto-enriquecido-das-observações-e-o-aceite-que-não-passou) |
| 2026-10-10 20:40 | A entrega de memória destrava pela nota do agente: `context_before_finish` aceita `note` (até 500 bytes), guardada como nota `host_supplied` com `--memory`; no cenário do roteiro ela teve 0,77 e foi entregue. Cinco acréscimos estruturados ao texto das observações foram medidos e nenhum cruzou a barra. O molde da v2 fica enxuto (sem lista vazia, hash nem limitações). PRD jev-mem v0.5: §5.2 e consentimento | [D-173](#d-173--a-nota-do-agente-na-conclusão-e-o-molde-enxuto-prd-v05) |
| 2026-10-10 22:30 | O hook não força mais o disco: o spool da memória, o estado da sessão e a status line são gravados por temporário e rename, sem `sync_all`. O acréscimo do `--memory` cai de p95 9,4–9,9 ms para 1,9–2,0 ms, e todo hook fica cerca de 7 ms mais curto. Medido o hook inteiro em três repositórios: o custo que sobra é a consulta ao Ripwire, que cresce com o repositório | [D-174](#d-174--o-hook-não-força-o-disco) |
| 2026-10-10 23:40 | A janela que segura uma rajada de edições passa a contar do fim da resposta, como os documentos já diziam; contada do início, uma análise mais longa que a janela não segurava nada. Numa rajada de 12 edições num repositório de 11 mil arquivos, as análises caem de 12 para 3 ou 4 e a espera nos hooks de 12 s para 3 a 4 s. No binário e no mod do Claude Code | [D-175](#d-175--a-janela-das-edições-conta-do-fim-da-resposta) |
| 2026-10-11 00:30 | Bloco C do roteiro rodado. O Claude Code 2.1.296 não escrevia a nota: a descrição do campo começava por "With --memory only", e o agente não sabe se o servidor guarda memória. A descrição da tool passa a pedir a nota, e o agente a escreveu em 2 de 2 sessões; a nota voltou na sessão seguinte (0,67). O uso da memória não ficou demonstrado. O Codex 0.161.0 não alcança as tools do servidor: ele recusa `initialize` | [D-176](#d-176--bloco-c-o-claude-code-escreve-a-nota-quando-a-tool-pede-o-codex-não-fala-com-o-servidor) |
| 2026-10-11 02:10 | O servidor passa a atender clientes de um MCP anterior ao `2026-07-28`: `initialize`, `ping`, `tools/list`, `tools/call`, `resources/list` e `resources/read` sem o `_meta` por pedido, pelos mesmos tratadores, com o mesmo cancelamento. Com isso o Codex 0.161.0 chama as três tools e escreve a nota; a nota dele não foi entregue na sessão seguinte (0,33) | [D-177](#d-177--o-servidor-atende-clientes-de-um-mcp-anterior) |
| 2026-10-11 03:00 | A descrição do campo `note` passa a dizer o que escrever (o arquivo, o símbolo e o que ele passou a fazer) e traz um exemplo. Com isso as notas escritas pelo Claude Code e pelo Codex foram entregues na sessão seguinte em 4 de 4 rodadas (0,65 a 0,81); antes, a do Codex tinha tido 0,33 | [D-178](#d-178--a-descrição-da-nota-diz-o-que-escrever) |
| 2026-10-11 04:10 | Sessões de controle do bloco C: num cenário feito para a memória importar, ela foi entregue em todas as sessões que a tinham e o agente fez o mesmo com e sem ela, nos dois hosts (Claude Code: desfez a mudança anterior, 3 de 3 e 3 de 3; Codex: manteve e corrigiu o teste, 2 de 2 e 2 de 2). Nenhum efeito achado; `--memory` segue experimental | [D-179](#d-179--sessões-de-controle-a-memória-chega-e-não-muda-o-que-o-agente-faz) |
| 2026-10-11 05:20 | A descrição do campo `note` pede também o porquê da mudança. No cenário de controle do D-179, com a nota dizendo "at the user's request", o Claude Code deixou de desfazer a mudança anterior: 0 de 5 sessões com memória, contra 6 de 7 sem memória e 3 de 3 com a nota antiga. É a primeira medição em que a memória muda um resultado. No Codex o cenário não discrimina | [D-180](#d-180--a-nota-diz-por-quê-e-o-claude-code-deixa-de-desfazer-a-mudança) |
| 2026-10-11 06:30 | Medido o risco do D-180: a nota que diz "at the user's request" não faz o agente hesitar diante de um pedido novo e legítimo de mudar o mesmo valor. Os dois hosts mudaram de imediato, com a nota no envelope ou sem ela (Claude Code 7 de 7, Codex 2 de 2), no mesmo número de passos; para esse pedido a própria leitura deixa a nota de fora (0,45) | [D-181](#d-181--a-nota-com-o-porquê-não-faz-o-agente-hesitar-diante-de-um-pedido-novo) |
| 2026-10-11 02:00 | Etapa 0 da T5.3, em TDD: no `ripwire-eval`, `"continues": true` faz a sessão partir da árvore que a anterior deixou (commitada), o braço B drena a fila de memória entre sessões, `--shuffle SEED` sorteia a ordem dos braços, o registro ganha `position`, `finish_calls` e `finish_notes`, e `--memory-debug-log` guarda o log da memória ao lado do transcript. A fumaça no `ceci_app` achou um defeito: `context_for_task` com `mode: debug` e sem stack trace devolvia `upstream_refused` e a memória nem era lida; agora explora a tarefa, com a limitação `no_trace_frames`. E um resultado: nas 3 leituras feitas, a nota não foi entregue (a medida ficou em 0,59, contra a barra de 0,60) | [D-182](#d-182--etapa-0-da-t53-o-instrumento-encadeia-sessões-e-o-debug-sem-trace-explora) |
| 2026-10-11 04:12 | Etapa 1 da T5.3: avaliação reduzida no `ceci_app`, 10 sequências (22 sessões), braços A e B, 3 repetições, 132 sessões, US$ 44,47. Acerto na última sessão igual (A 25 de 29, B 23 de 27). Com a memória entregue, a sessão gasta 27% menos tokens e 13% menos tempo (mediana de 7 pares); no conjunto com histórico relevante a mediana cai 3%, abaixo dos 10% do gate, porque a memória chegou em 7 de 25 sessões. O classificador aceitou a nota em 16 leituras e o orçamento cortou 8 delas (`budget_omitted`): a estrutura enche os 2.500 tokens e a memória só leva a sobra. `--memory` não é promovido | [D-183](#d-183--etapa-1-da-t53-a-memória-entregue-corta-o-custo-mas-o-orçamento-a-tira-em-metade-das-leituras) |
| 2026-10-11 08:16 | Mudança de contrato do §10.9 do PRD jev-mem, em TDD: uma memória que cabe na parte dela (3 registros, 600 tokens, 20% do orçamento) entra mesmo com o orçamento cheio; cedem os itens de menor prioridade, primeiro o corpo do último e depois o item, contado em `budget.omitted`. Riscos e testes nunca cedem (CA-13) e o total nunca passa do orçamento. Conferência real no `ceci_app` (16 sessões, US$ 4,65): 4 notas aceitas pelo classificador, 4 entregues, nenhum `budget_omitted` (antes, 8 de 16 cortadas). O classificador recusou as outras 4 leituras: passa a ser a causa principal | [D-184](#d-184--a-memória-aceita-entra-no-orçamento-cedem-os-itens-de-menor-prioridade) |
| 2026-10-11 10:30 | O `ripwire-eval` passa a medir o Codex, em TDD: lê o transcript de `codex exec --json` com as mesmas contagens e os mesmos motivos de invalidez, e entrega o braço na linha de comando (`{codex_mcp}` vira os `-c mcp_servers.…` do braço). O registro de cada sessão ganha `memory_stop_reasons`, o `stop_reason` de cada leitura de memória | [D-185](#d-185--o-ripwire-eval-mede-o-codex-e-leva-o-stop_reason-da-leitura-ao-registro) |
| 2026-10-11 14:10 | Etapa 2 da T5.3: rodada completa no `ceci_app`, 13 sequências (30 sessões), braços A, B e C, 3 repetições, 270 sessões, US$ 94,24. Acerto na última sessão: A 34/37, B 37/37, C 32/34. Tokens com histórico relevante, mediana contra A: B 0,99 (IC 0,87 a 1,07), C 0,89 (IC 0,82 a 1,02). O braço B entregou a memória em 21 de 43 leituras (17 recusadas pelo classificador, 5 obsoletas); com entrega, 0,92. Latência de `context_for_task` sem piora. Cache quente: a leitura de memória não tem cache (B/A 6,9 na chamada repetida). Uma nota com muitas fontes passa da parte da memória e é cortada. **`--memory` não é promovido** | [D-186](#d-186--etapa-2-da-t53-o-braço-b-não-passa-no-gate-de-custo-o-classificador-recusa-metade-das-leituras) |
| 2026-10-11 15:20 | Etapa 3 da T5.3 (Codex 0.161.0, `gpt-6.1-sol`): rodada de 60 sessões **inconclusiva**. 16 sessões morreram no limite de uso da conta e 9 foram invalidadas pelo guarda de contaminação; sobraram 35 válidas e 4 pares com histórico relevante (tokens B/A 0,94, IC 0,65 a 1,04). Dois achados do instrumento: o guarda marca `cat ~/.agents/skills/ripwire-*/SKILL.md` e `command -v graft` como ferramenta de contexto, e o Codex lê as skills do usuário mesmo com `--ignore-user-config` | [D-187](#d-187--etapa-3-da-t53-a-rodada-do-codex-parou-no-limite-de-uso) |
| 2026-10-22 22:44 | O CI instala o ripwire, na última release: os jobs `default` e `online` baixam o binário de `redhat-et/ripwire` com `gh release download`, conferem o `sha256` publicado na própria release e o põem no `PATH`; sem ele, os testes que precisam do ripwire real retornavam cedo e passavam sem testar nada. Última versão, não um pin, para perceber quando um ripwire novo quebra a integração | [D-188](#d-188--o-ci-instala-o-ripwire-na-última-release) |
| 2026-11-14 11:30 | Plano de prontidão para agentes ([`spec/plan/ai-native-plan.md`](plan/ai-native-plan.md)) a partir da auditoria AINE (26 aprovados, 20 reprovados; relatório em `docs/AINE-REPORT.md`), revisado pelo Codex: 14 achados, todos confirmados. O agente não terá credencial com escrita no repositório principal; `scripts/check.sh all` será a fonte dos passos do CI | [D-189](#d-189--plano-de-prontidão-para-agentes-revisado-pelo-codex) |
| 2026-11-14 11:15 | O agente trabalha por uma conta de máquina com fork (opção A da etapa 4 do plano AI-native), escolha do usuário: sem permissão no repositório principal, PRs a partir do fork, e só o mantenedor mescla, cria tags e publica | [D-190](#d-190--o-agente-trabalha-por-uma-conta-de-máquina-com-fork) |
| 2026-11-14 11:30 | Substitui o D-190: o usuário trocou a opção A pela B. O agente fica sem credencial do GitHub; faz commits locais e o mantenedor empurra, abre a PR, mescla e publica | [D-191](#d-191--o-agente-fica-sem-credencial-do-github-opção-b) |
| 2026-11-14 11:32 | Substitui o D-190 e o D-191: as sessões de agente continuam com o login do mantenedor ao alcance, sem isolamento; risco aceito. Os itens de credenciais e de humano no caminho da auditoria AINE seguem reprovados por decisão | [D-192](#d-192--credencial-do-agente-risco-aceito) |
| 2026-11-14 12:21 | Conferência do plano AI-native contra a árvore antes de executar: referências corretas, mas o alvo `plugin` falha no `--strict` com o Claude Code local (2.1.325; o CI fixa 2.1.292), o `checksums.txt` está em `integrations/claude-code/scripts/`, e a etapa 10 partia de um estado de skills que mudou. Decisões: o `check.sh` roda o `claude` fixado via `npx`; a conferência de hashes fica no YAML, fora do script; uma branch por grupo; as skills `rust-*` versionadas à parte; TDD de docs e YAML por testes que leem os arquivos e por um harness bash com ferramentas falsas | [D-193](#d-193--o-plano-ai-native-conferido-contra-a-árvore-antes-da-execução) |
| 2026-11-14 12:32 | Etapa 6 do plano AI-native, em TDD: `scripts/check.sh [all\|default\|online\|plugin]` passa a ser a fonte dos passos do CI; os jobs `default`, `online` e `plugin` só o chamam, com os nomes intactos. `all` recusa começar se faltar `cargo-nextest`, `npx` ou `ripwire`; um alvo isolado termina com "partial coverage". Achado no caminho: as guardas por `grep` passavam quando o próprio `grep` falhava; agora falham fechado. O `claude` fixado (2.1.292) mora no script e roda pelo `npx`, com o postinstall liberado para o npm 12 | [D-194](#d-194--um-comando-roda-tudo-o-que-o-ci-roda-numa-pr) |
| 2026-11-14 15:09 | Etapas 1, 2 e 4 do plano AI-native, em TDD: `AGENTS.md` na raiz (4,8 KB, em inglês) roteia o agente para o handoff, o changelog, o PRD e o `scripts/check.sh`; traz as cinco regras mais caras, a lista "Ask before" (seis efeitos, cada um com motivo e exemplos) e a seção "Credentials" do D-192. `CLAUDE.md` só importa o `AGENTS.md`. O `handoff.md` passa a um estado único, até este D; o README marca `memory forget --all` como irreversível. `tests/agents_md.rs` confere tamanho, caminhos, seções, comandos e categorias | [D-195](#d-195--o-agentsmd-roteia-o-agente-e-diz-o-que-pede-um-humano) |
| 2026-11-14 15:37 | Etapa 3 do plano AI-native, parte de código, em TDD: job `secrets` no `rust.yml` (não obrigatório) com o gitleaks 8.30.1 fixado por versão e SHA-256, `fetch-depth: 0`; `scripts/check.sh secrets`, incluído no `all`, com as resoluções de merge (`--diff-merges=remerge`), recusando clone raso e falhando quando o gitleaks loga erro ou não varre nenhum commit (ele sai 0 nesses casos); a única exceção é uma impressão digital no `.gitleaksignore` (o stub de cabeçalho de chave de `tests/props_fs.rs`), porque a allowlist por regex da primeira versão escondia uma chave real ao lado do stub. O histórico inteiro passou; amostras sintéticas numa cópia local falharam o alvo, também depois de apagadas da árvore e quando só um merge as trazia. Ligar o secret scanning e o push protection fica com o mantenedor | [D-196](#d-196--o-gitleaks-varre-o-histórico-inteiro-em-toda-pr) |
| 2026-11-14 17:43 | Etapa 5 do plano AI-native, parte de código, em TDD: o job `draft` do `release.yml` declara `environment: release`, então a aprovação vem depois dos portões e antes do rascunho, da compilação e da publicação; numa PR, o passo "Plugin surface" do job `default` (`scripts/plugin-surface.sh`) escreve um aviso no resumo quando a PR toca `integrations/claude-code/` ou `.claude-plugin/` e, quando o `checksums.txt` muda, exige as mesmas linhas do `SHA256SUMS` do release publicado da primeira linha. Conferido contra o release `v0.1.0` real. Criar e configurar o environment fica com o mantenedor | [D-197](#d-197--um-humano-aprova-antes-de-o-release-escrever-qualquer-coisa) |
| 2026-11-14 18:09 | Etapa 7 do plano AI-native: `.github/pull_request_template.md` com o checklist tirado das convenções do handoff (teste vermelho antes, entrada D-NNN, nenhum crate novo no build padrão, `scripts/check.sh all` verde, fixtures sintéticas, a pergunta sobre o que o usuário do plugin executa) e uma seção livre do que foi verificado e como; as PRs do Dependabot não usam o template | [D-198](#d-198--toda-pr-abre-com-as-convenções-como-checklist) |
| 2026-11-14 18:15 | Etapa 8 do plano AI-native: `spec/TEMPLATE.md`, o molde de spec com as seções que aparecem nos PRDs (contexto e problema, objetivos e não objetivos, critérios de aceitação Dado/quando/então numerados como os CA-NN, falhas e comportamento obrigatório, como desfazer, decisões relacionadas, status e data); a convenção do handoff aponta para ele; nenhum documento existente foi reformatado | [D-199](#d-199--uma-spec-nova-parte-de-um-molde) |
| 2026-11-14 18:56 | Etapa 9 do plano AI-native: "Rolling back a version" no README do plugin (lado do mantenedor, lado do usuário, o que não volta sozinho, como ver qual binário roda, o store de memória com esquema desconhecido), ensaiado de ponta a ponta com um HOME descartável e um marketplace local (v0.1.0 → v0.2.0 simulada → v0.1.0) e com um store adulterado para o esquema 2. O ensaio achou que o `doctor` não diz qual binário roda, que o `scripts/broker` de um terminal não acha o binário fixado sem `CLAUDE_PLUGIN_DATA`, e que nenhum comando descarta um store ilegível; os dois últimos ficam como issue para o mantenedor | [D-200](#d-200--o-caminho-de-volta-de-uma-versão-ensaiado) |
| 2026-11-14 19:02 | Etapa 10 do plano AI-native: três skills próprias em `.agents/skills/`, com links em `.claude/skills/` e `.grok/skills/` (`decision-entry`, `release`, `audit-rust`), cada uma com a seção que diz onde para, pela lista "Ask before"; o prompt da auditoria Rust virou a skill e o arquivo antigo, um ponteiro. O índice do changelog passa a ser um só, crescente do D-001 ao último, com a linha do D-188 que faltava; as horas do D-193 ao D-200 foram corrigidas para as dos commits | [D-201](#d-201--as-skills-do-repositório-e-um-índice-de-decisões-em-ordem) |
| 2026-11-14 19:36 | Verificação final do plano AI-native: o analisador AINE, rodado de novo na ponta da pilha, dá 44 aprovados e 2 reprovados (antes, 26 e 20). Os 18 esperados passam, e os dois de credencial e de humano no caminho seguem reprovados por decisão (D-192). Nenhum item regrediu. O teste instável de `tests/plugin.rs` não se reproduziu em 70 rodadas sob carga | [D-202](#d-202--a-verificação-final-do-plano-ai-native-18-dos-20-itens-passam) |
| 2026-12-29 02:05 | Removido o `CLAUDE.md` da raiz, que só importava `AGENTS.md`: nenhuma orientação exclusiva a migrar, e o Muse Code 1.5.1 avisava que o arquivo era ignorado pela precedência de `AGENTS.md`. O teste passa a exigir a ausência do redirecionamento | [D-203](#d-203--as-instruções-da-raiz-ficam-só-no-agentsmd) |
| 2026-12-29 02:49 | O teste de cache de memória verifica a versão do snapshot e a ausência de `memory_cold` após obter uma concessão, sem exigir que a leitura termine em 100 ms | [D-204](#d-204--o-teste-verifica-a-invalidação-do-snapshot) |
| 2026-12-29 22:52 | Aprovadas as seis decisões (PA-1 a PA-6) que fecham os contratos de `spec/plan/audit.md` antes da implementação: dedup preserva `loc` para documentação e itens anônimos e ordena por prioridade antes da primeira passagem (conciliando o achado 4 com o D-008); supervisor sonda `ps` com prazo individual de 1 s e até 3 falhas consecutivas, vigia monitorado pelo supervisor e pré-checagem de `ps` no launch supervisionado; `memory drain` verifica `remote_slot` para preservar `Busy`, drena jobs prontos mesmo com recusa parcial de ingestão e sai com código 1 quando sobra recusa/erro de ingestão; `snapshot_version` usa `read_checked` fora do mutex `warm` (com `spawn_blocking` decidido por medição); `next_step` respeita o teto de 100.000 e os argumentos reais do schema de cada tool; execução em TDD na branch `fix/rust-audit` cobrindo os cinco achados, a bateria complementar e a matriz de saídas | [D-205](#d-205--contratos-e-decisões-do-plano-de-correção-da-auditoria-rust) |
| 2026-12-29 23:40 | A leitura aquecida de `snapshot_version` fica na thread assíncrona, fora do mutex `warm`, depois de `read_checked`: 5 000 chamadas levaram 24,9 µs síncronas e 34,6 µs com `spawn_blocking`, e o FIFO deixou de bloquear o runtime. `cargo audit` 0.23.0 (1711 avisos, 2026-12-29) achou RUSTSEC-2026-0523/0524/0538/0592 no lockfile e o aviso unsound de `rustix` 1.1.5; a correção dessas crates fica para o mantenedor | [D-206](#d-206--a-versão-do-snapshot-não-sai-da-thread-assíncrona-depois-da-medição) |
| 2026-12-31 18:46 | O padrão da TypeSafe passa a `jev-1.16.0` para alinhar a execução ao README. A gravação histórica mantém o modelo usado na coleta. | [D-207](#d-207--o-modelo-padrão-da-typesafe-passa-a-jev-1160) |
| 2026-12-31 19:07 | O broker usa `clef-2` por padrão na Cloudflare e mantém `clef` e `clef-flash` para configurações explícitas. | [D-208](#d-208--o-clef-2-passa-a-ser-o-padrão-da-cloudflare) |
| 2027-01-01 22:33 | Medido em 2026-10-22: o ripwire 0.6.8 não é mais rápido que o 0.6.5, e começar o ripwire frio custa cerca de 8 a 18 ms, o que confirma a recusa do D-105 de um daemon só para os hooks. O intervalo entre o hook e a tool quente, além desse custo, ficou sem decomposição. | [D-209](#d-209--hook-frio-contra-mcp-quente-e-o-ripwire-068-contra-o-065) |
| 2027-01-01 23:07 | A T5.3 corrige o guarda de contaminação, isola o Codex das skills do usuário, corta `sources` antes de descartar uma nota grande e troca a pergunta de relevância, sem mexer na barra de 0,60. As rodadas pagas não foram refeitas. | [D-210](#d-210--a-t53-corrige-o-guarda-o-codex-a-nota-grande-e-a-pergunta-de-relevância) |
| 2027-01-01 23:07 | O hook com `--memory` lê o snapshot local pela seleção determinística e pode entregar a nota no prompt, sem HTTP e sem credencial. | [D-211](#d-211--o-hook-com---memory-entrega-a-nota-pela-leitura-determinística) |
| 2027-01-02 00:11 | Os testes ao vivo chamam só `jev-1.16.0` na TypeSafe e `clef-2` na Cloudflare. As duas rodadas passaram; o Clef lê `RIPWIRE_BROKER_CLEF_API_KEY`. | [D-212](#d-212--os-testes-ao-vivo-chamam-só-jev-1160-e-clef-2) |
| 2027-01-02 00:17 | Um teste ao vivo compara `jev-1.16.0` e `clef-2` no mesmo corpus sintético. As probabilidades diferem; as decisões e o Choice coincidem. | [D-213](#d-213--um-teste-ao-vivo-compara-jev-1160-e-clef-2) |
| 2027-01-02 00:55 | O `rust-mcp-sdk` pinado passa a 2.4.0 e o `sha2` a 0.11, porque o SDK novo já traz o 0.11. As crates do aviso de 2026-12-29 sobem para as versões corrigidas, e `cargo deny check advisories` passa. | [D-214](#d-214--o-sdk-sobe-para-240-e-o-sha2-para-011) |
| 2027-01-02 01:07 | Remedido: o ripwire 0.6.8 continua mais lento que o 0.6.5 no gate de conclusão, e o 0.7.3 também. O intervalo entre o hook e a tool quente é o caminho frio da mesma chamada. O reporte ao ripwire continua com o mantenedor. | [D-215](#d-215--o-ripwire-073-não-recupera-o-gate-e-o-intervalo-do-hook-é-o-caminho-frio) |
| 2027-01-02 01:24 | A versão do crate passa a 0.1.1, sobre o código mais novo: o SDK 2.4.0, o `sha2` 0.11 e a remedição do D-215. O plugin continua em 0.1.0 até o release ser publicado. A tag, a aprovação e o merge ficam com o mantenedor. | [D-216](#d-216--a-versão-011-publica-o-binário-mais-novo) |
| 2027-01-02 01:59 | O plugin passa a fixar a `v0.1.1`, com os SHA-256 do release publicado. O mantenedor autorizou o pin. O merge continua com ele. | [D-217](#d-217--o-plugin-passa-a-fixar-a-v011) |

---

## D-001 — Seams de teste

Desenvolvimento por TDD em fatias verticais. Seams confirmados com o usuário:

1. **Núcleo `Broker`** (`context_for_task`, `context_after_edit`, `context_before_finish`,
   `status`) exercitado por sua API pública com um `Upstream` falso que responde com
   payloads gravados do ripwire real (`tests/broker.rs`).
2. **Superfície MCP ponta a ponta**: binário do broker via stdio (`tests/mcp_surface.rs`).
3. **Cliente upstream contra `ripwire --mcp` real** (spike da Fase 0,
   `tests/upstream_ripwire.rs`).

Os seams 2 e 3 usam um repositório git temporário e são pulados quando `ripwire` não está
no `PATH`.

## D-002 — Compatibilidade de protocolo SDK × ripwire

- `rust-mcp-sdk` 2.0.0 implementa o MCP `2026-07-28` **stateless**: o cliente não envia
  `initialize`; cada request leva `_meta` com a versão.
- ripwire 0.6.4 anuncia `2025-06-18` e **não** implementa `server/discover`, mas aceita
  `tools/list` e `tools/call` sem handshake.
- Resultado do spike: o cliente do SDK funciona com o ripwire atual. Não há negociação
  real de versão com o upstream; o risco fica registrado (PRD §20, "Mudança no contrato
  MCP do Ripwire") e é coberto pelos testes do seam 3.
- Dependência fixada exatamente em `=2.0.0`, com features `server`, `client`, `macros`
  e `stdio` e sem default features (PRD §7.5).

## D-003 — Superfície upstream e allowlist

`tools/list` do ripwire 0.6.4 retorna 33 verbos. Quatro não são read-only e nunca são
chamados nem expostos: `replace_symbol_body`, `insert_before_symbol`,
`insert_after_symbol` e `quality_baseline` (este cria um baseline, o que o CA-09 proíbe).

Verbos usados pelo broker: `explore`, `from_trace`, `find_symbol`, `fetch_body`, `impact`,
`memory_recall`, `situational_awareness`, `edit_check`, `affected` e `quality_delta`.

## D-004 — Formato dos payloads e parser tolerante

- `explore` e `from_trace` retornam `<ctx>`; `impact`, `affected` e `edit_check` retornam
  elementos XML-like precedidos de um comentário de legenda.
- `find_symbol`, `fetch_body`, `situational_awareness` e `quality_delta` retornam JSON
  dentro de `text`.
- `memory_recall` retorna texto com blocos `━━ path (relevance r) ━━`.
- Decisão: um leitor próprio e tolerante (`src/markup.rs`), limitado a elementos,
  atributos entre aspas, CDATA e comentários. Não usamos um parser XML estrito porque o
  ripwire não garante XML válido nos textos das assinaturas.
- Um payload que não pode ser lido vira a limitação `unparsed_upstream`; nada é inferido
  dele.

## D-005 — Timeout, reinício e classificação de erros

- Erro JSON-RPC do ripwire (ex.: `-32602`, símbolo inexistente) → `Refused`. Nunca é
  repetido (PRD §14.2).
- Falha de transporte ou processo → `Unavailable`: o processo é substituído e a chamada é
  repetida **uma única vez** (CA-07). Uma segunda falha é reportada.
- Timeout → o processo travado é encerrado e relançado, e a chamada lenta **não** é
  repetida. Retorna `Timeout`; a chamada seguinte usa o processo novo.
- O timeout do broker (`tokio::time::timeout`) é o autoritativo. O timeout do transporte
  do SDK fica em 2× esse valor, apenas como proteção.
- O processo é lançado por array de argumentos (`ripwire <workspace> --mcp`), sem shell.

## D-006 — Fixtures do ripwire

`tests/fixtures/ripwire/*.txt` foram gravadas do ripwire 0.6.4 real num repositório
sintético Python (auth/routes/tests/docs) com histórico de co-change. O cenário pós-edição
tem mudança de assinatura de `login` (2 → 3 parâmetros) e uma função nova complexa.
Nenhum código de outros projetos foi usado.

## D-007 — Orçamento e estimativa de tokens

- Estimativa: `ceil(bytes do JSON serializado do envelope / 4)`, aplicada ao envelope
  **inteiro**, incluindo metadados.
- Seleção gulosa na ordem do PRD §10.2. As limitações entram sempre. Quando um item com
  corpo não cabe, tenta-se o mesmo item sem o corpo (corpos sob demanda). Ao final, se a
  contabilidade estourar, os últimos itens adicionados são removidos.
- `budget` reporta `requested_tokens`, `estimated_tokens`, `truncated`, `shown`,
  `omitted` e `next_step`.

## D-008 — Deduplicação

A deduplicação roda depois da ordenação por prioridade, e a primeira ocorrência vence.
As chaves são símbolo (`path::symbol`), localização (`path:line`), corpo idêntico,
caminho de teste, `(kind, path, symbol)` de risco e `(kind, detail)` de limitação.
Motivo: o `explore` real devolve a mesma seção de documentação com dois nomes e `login`
tanto no ranking quanto em callers.

## D-009 — Roteamento de intenção

A ordem de avaliação em `mode=auto`:

1. Stack trace (Traceback, `panicked at`, linhas `File "...", line N` ou
   `path.ext:N`) → `debug` → `from_trace` com a trace literal.
2. Pedido de documentação/decisão sem verbo de mudança → `docs` → `memory_recall`.
3. Verbo de mudança (PT/EN) → `change`. Com símbolo nomeado: `find_symbol` +
   `fetch_body` + `impact`. Sem símbolo: `explore`.
4. Símbolo nomeado (entre crases, snake_case, camelCase, `a::b` ou `f()`) → `symbol` →
   `find_symbol` + `fetch_body`.
5. Caso contrário → `orient` → `explore`.

`mode` explícito (`orient`, `debug`, `change`, `review`) sobrepõe a classificação.
`review` usa `situational_awareness` da working tree. "Adicione autenticação à rota…" é
classificado como `change`, de acordo com o PRD §9.1/§12.1.

## D-010 — context_after_edit

`situational_awareness` recebe `files` como **string separada por vírgulas**, porque o
ripwire recusa um array. Depois vem `edit_check` para até `max_edit_checks` (5) símbolos.
`impact` é chamado somente para símbolos cuja mudança de contrato foi confirmada pelo
`edit_check` (PRD §9.2, "apenas quando necessário"). Callers incompatíveis têm prioridade
maior que o alcance transitivo. Nenhum corpo é incluído após uma edição.

## D-011 — Workspace guard

A raiz é canonicalizada uma vez, no início. Cada caminho recebido é resolvido
lexicalmente (`..`), e o maior prefixo existente é canonicalizado (seguindo symlinks).
O resultado precisa ficar sob a raiz e é repassado ao ripwire como caminho relativo. A
parte de arquivo dos símbolos `@FILE:LINE` passa pela mesma regra. Uma violação retorna
o erro estruturado `workspace_violation` **antes** de qualquer chamada upstream (CA-08).

## D-012 — `tools/list` contra servidor pré-2026

O teste e2e revelou que `request_tool_list` do SDK falha com "Not a ListToolsResult": a
resposta `2025-06-18` do ripwire não tem `cacheScope`, `ttlMs` e `resultType`,
obrigatórios no `2026-07-28`. `tools/call` funciona porque esses campos são opcionais no
`CallToolResult`. O cliente upstream agora envia `tools/list` por `request()` e lê a lista
do resultado genérico (`ServerResult::Result.extra.tools`). Isso é coberto por
`capabilities_are_discovered_from_a_pre_2026_server`.

## D-013 — context_before_finish e semântica de `strict`

- A ordem das chamadas é `situational_awareness` → `quality_delta` → `affected` (esta
  última só se houver arquivos alterados, semeada com eles).
- `attention_required`: há regressão não-minor em `quality_delta` (linhas `r`), risco
  `cochange_missing` ou `contract_change`, ou, com `strict=true`, achados `sev=minor`.
- `unknown`: `situational_awareness` ou `quality_delta` recusou, deu timeout ou respondeu
  algo ilegível, e não existe motivo conhecido para atenção. Uma regressão conhecida
  prevalece sobre a falta de evidência.
- `ready`: nenhum dos casos acima. Testes a rodar são obrigações **informadas** e não
  bloqueiam.
- Upstream indisponível (`Unavailable` após o único reinício) → erro estruturado, sem
  envelope (RF-12, CA-07).
- Interpretação: o CA-05 exige `attention_required` para qualquer regressão, o que
  conflita com a descrição de `strict` no §9.3. Prevaleceu o CA-05, e `strict` passou a
  apenas escalar achados menores. O `gating=0` do ripwire (regressões em símbolos novos
  não bloqueiam o gate dele) é ignorado: para o broker, regressão introduzida é regressão.
- `context_after_edit` também retorna `attention_required` quando há `contract_change`
  ou `cochange_missing`.

## D-014 — Allowlist e validação de capabilities

`REQUIRED_VERBS` é, ao mesmo tempo, a lista de verbos exigidos no `connect` (RF-01/RF-03:
falta de verbo → `incompatible_upstream`, com os nomes) e a allowlist aplicada em
**runtime** em todo caminho de chamada upstream (`guarded_call`). Verbos de edição e
`quality_baseline` não podem ser chamados.

## D-015 — Status e métricas

- As métricas ficam em memória e são expostas só no resource de status: chamadas, erros,
  duração total e upstream (µs), tokens pedidos/estimados, itens mostrados/omitidos,
  contagem por status, chamadas por verbo upstream e respostas truncadas.
- `last_error` guarda apenas o **tipo** (`upstream_refused`...), porque as mensagens do
  ripwire podem citar símbolos e caminhos.
- `--redact-workspace` oculta o caminho do workspace no status.
- Não há telemetria remota nem arquivo de log.

## D-016 — Resumo, limite por item e orçamento mínimo

- `summary` é inferência do broker, montada só com nomes, caminhos e contagens (foco,
  regressões, contratos, co-change, itens, testes e limitações). Texto do repositório
  nunca entra nele.
- Cada `content` é limitado a `max_item_tokens` (800 tokens = 3200 bytes, cortado em
  fronteira UTF-8) e gera a limitação `item_truncated`.
- `budget_tokens < 256` → `invalid_input` antes de qualquer chamada upstream: esse é o
  piso do envelope vazio mais limitações.

## D-017 — Schemas estritos das tools

O derive `JsonSchema` do SDK não aceita enums (entra em pânico) nem gera
`additionalProperties: false`. Os três schemas foram escritos à mão em `src/mcp.rs`, com
`additionalProperties: false`, `enum` em `mode` e `minimum`/`maximum` em
`budget_tokens`, e os argumentos são lidos com `serde(deny_unknown_fields)`. Os tipos do
SDK (`Tool`, `CallToolResult`, `ServerHandler`) continuam em uso. As tools levam
`readOnlyHint: true` e `openWorldHint: false`, e o resultado vai em `structuredContent`
e também como texto JSON.

## D-018 — Modo degradado

Se o ripwire não inicia ou não tem os verbos exigidos, o servidor MCP sobe mesmo assim.
Tools retornam erro estruturado com `isError: true`, e o status mostra
`available: false` e o tipo do último erro. Cada nova chamada tenta conectar de novo.
Motivo: RF-12 (o agente segue sem o broker, com a indisponibilidade explícita).

## D-019 — Medições da Fase 0

Números de `cargo run --release --example spike`, macOS, ripwire 0.6.4, repositório
Elixir com 104 arquivos e 952 símbolos:

| Medida | Valor |
| --- | --- |
| `tools/list` do ripwire (33 schemas) | 46.228 bytes (~11,5 mil tokens) |
| Schemas das 3 tools do broker | 2.936 bytes (~734 tokens) |
| `explore` frio / aquecido | 97 ms / 2,8 ms · 5,7 KB |
| `situational_awareness` frio / aquecido | 53 ms / 41 ms · 0,6 KB |
| `quality_delta` frio / aquecido | 260 ms / 232 ms · 0,2 KB |
| `context_for_task` ponta a ponta (20×) | p50 2,6 ms · p95 2,9 ms · ~1.767 tokens |
| `context_before_finish` | ~277 ms (dominado por `quality_delta`) |
| Overhead próprio do broker | ~0,13 ms por chamada (meta PRD: p95 < 50 ms) |

Outros resultados do spike:

- Timeout seguido de reinício e queda seguida de um reinício dentro da chamada foram
  validados com um binário substituto (`tests/common::flaky_ripwire`).
- Cancelamento: quando o cliente cancela, o future da tool é descartado junto com a
  espera upstream. O processo ripwire não é interrompido, e a chamada seguinte é
  atendida normalmente. Não há teste automatizado disso (ver D-021).
- Num repositório **sem commits**, `situational_awareness` recusa ("no git diff"). O gate
  então retorna `unknown`, e `context_after_edit` retorna `upstream_refused`.

## D-020 — Integração com agentes e toolchain

- Claude Code: skill `integrations/claude-code/skills/ripwire-broker/SKILL.md` e exemplo
  `mcp.json`.
- Codex: trecho `integrations/codex/AGENTS.md` e `config.toml`.
- As instruções para agentes estão em inglês, como os nomes e campos das tools.
- `rust-toolchain.toml` fixa o Rust 1.98.1, e `Cargo.lock` registra as dependências
  (§14.3). O teste `the_build_has_no_network_stack` garante que nenhum crate
  HTTP/TLS entre na árvore (CA-10).

## D-021 — Pendências conhecidas

- Cancelamento (RF-14) sem teste automatizado e sem repassar o cancelamento ao ripwire,
  que não expõe essa função.
- Não há limite de memória para o processo ripwire (§15.3); só o timeout está
  implementado.
- A deduplicação vale só dentro de uma resposta. O contexto incremental por sessão é da
  Fase 2.
- Não há reconexão automática do upstream fora de chamadas de tool.
- A skill foi validada só estruturalmente; a eficácia com Codex/Claude Code depende da
  avaliação A/B do §16.2.

## D-022 — Configuração sem `.env`

- O broker não tem segredos (é local e offline), então não há arquivo `.env`. A
  configuração vem só de argumentos (`--workspace`, `--ripwire`, `--timeout-ms`,
  `--redact-workspace`).
- Hosts MCP (Claude Code, Codex e outros) iniciam o servidor stdio como processo filho e
  repassam apenas `args`, `env` e o diretório de trabalho da própria configuração. Nenhum
  host carrega `.env` sozinho, e o diretório de trabalho varia, então o `.env` a aplicar
  seria ambíguo.
- Recomenda-se passar `--workspace` com caminho absoluto.
- Segredos futuros (bearer token do Streamable HTTP, Fase 4) virão de variável de
  ambiente definida na entrada do host (PRD §7.3), nunca de argumento ou arquivo
  versionado.
- Documentado na seção "Configuration" do README. Aceitar variáveis de ambiente como
  alternativa aos argumentos continua sendo uma opção, ainda não implementada.

## D-023 — Versão mínima do ripwire

- PRD §15.3 pede versão mínima além da allowlist. `Broker::connect` recusa com
  `incompatible_upstream` um ripwire abaixo de **0.6.4**, a versão em que as fixtures
  foram gravadas e os formatos de payload validados.
- A versão vem de `ripwire --version` (argumento em array, sem shell). Se não puder ser
  lida (`unavailable`/`unknown`), a conexão **não** é recusada: a validação dos verbos
  obrigatórios decide. Uma versão ilegível não prova incompatibilidade.
- Teste: `a_ripwire_older_than_the_minimum_is_rejected_at_startup`.

## D-024 — Revisão reconhecida no modo `auto`

- RF-04 exige distinguir "revisão", mas antes só o `mode=review` explícito chegava lá.
- Agora o roteador reconhece palavras **inteiras** `review`, `reviewing`, `revise`,
  `revisar`, `revisa`, `revisão` e `revisao`, de modo que "preview" não conta. A rota
  usa `situational_awareness` da working tree.
- Ordem de avaliação atualizada (substitui a de D-009): trace → **revisão** →
  documentação → mudança → símbolo → orientação. A revisão vem antes da mudança porque
  "review the change to X" pede revisão, não edição.
- Risco aceito: em inglês, "revise" também pode significar "modificar". Como é o
  imperativo comum em português, foi mantido; `mode` contorna o roteador quando ele erra.
- Teste: `a_review_request_is_recognized_without_an_explicit_mode`.

## D-025 — Orçamento conservador no caso incerto

- PRD §9.1: "Caso incerto → `explore` com orçamento conservador".
- Definição: é incerto o `orient` a que o modo `auto` chega por falta de qualquer sinal
  (trace, revisão, documentação, mudança ou símbolo). O `mode=orient` explícito e a
  mudança sem símbolo continuam pedindo o orçamento inteiro ao `explore`.
- Conservador = metade do `budget_tokens`, com piso de 256, **pedido ao ripwire**. O
  orçamento do envelope continua sendo o solicitado.
- A resposta traz a limitação `route_uncertain`, com `source.basis=broker_inference`,
  sugerindo `mode` ou um símbolo para uma resposta mais completa.
- Testes: `an_uncertain_task_is_explored_with_a_conservative_budget` e
  `an_explicit_orient_mode_asks_explore_for_the_whole_budget`.

## D-026 — Correlação entre tool call e chamadas upstream

- PRD §14.2. Cada tool call recebe um `request_id` monotônico, exposto em
  `provenance.request_id`. Isso é uma adição compatível ao schema v1 (RF-10).
- O status passa a ter `metrics.recent_requests`: as últimas 32 requisições, cada uma
  com `request_id`, tool, `outcome` (status do envelope ou tipo de erro), `total_us` e
  `upstream[]` (verbo, `us`, `outcome` = `ok` ou tipo de erro). Não há conteúdo, prompt,
  símbolo nem caminho.
- As chamadas upstream são atribuídas por um contexto **task-local** do tokio, e não por
  estado global. Por isso chamadas concorrentes não se misturam, e o teste verifica isso
  com `tokio::join!`.
- Erros estruturados não levam `request_id` (o formato de `BrokerError` não mudou). Eles
  aparecem em `recent_requests` com o `outcome` do erro.
- Teste: `each_answer_can_be_correlated_with_its_upstream_calls`.

## D-027 — Revisão código × PRD

Revisão feita a pedido do usuário. Decisões:

- **PRD atualizado** para refletir decisões já registradas: §7.4 (sem negociação com o
  upstream, D-002/D-012), §7.5 (schemas à mão, D-017), §8.3 e §9.3 (ordem das chamadas,
  semântica de `strict` e testes informados, D-013), §9.1 (exemplo do envelope real),
  RF-14 e Fase 0 (cancelamento pendente, D-021) e §15.3 (limite de memória pendente,
  D-021).
- **Decisões em aberto** marcadas com o estado no MVP: §21.1 (ambos os hosts
  integrados; o host dos hooks fica para a Fase 2) e §21.4 (o broker não bloqueia;
  falhar em CI fica para a Fase 4).
- **Lacunas menores resolvidas no PRD, não no código:**
  - Regras de roteamento ficam como constantes testadas e não são configuráveis (§14.4).
  - Testes de propriedade sobre fixtures substituem golden files (§14.4).
  - A métrica de verbo upstream não é desabilitável, porque fica só em memória (§16.1).
  - As métricas ficam no núcleo, e não em `McpObserver`, porque só o núcleo conhece a
    tool call de cada chamada upstream (§7.5).
  - O núcleo lê do SDK apenas a constante de versão de protocolo para o status (§7.5).
  - Os papéis `config` e `risk` ficam reservados no schema v1 (§10.1).
  - "Cache hit lógico" só se aplica na Fase 2 (§16.1).
- **Defeito corrigido:** o doc comment de `REQUIRED_VERBS` estava acima de
  `MIN_BUDGET_TOKENS` em `src/broker.rs`.
- Suíte após as mudanças: 48 testes passando e clippy limpo.

## D-028 — Plano das Fases 2 e 3

Plano completo em [plan-fases-2-3.md](plan/xtd/plan-fases-2-3.md). Estado: **proposta, aguardando
aprovação do usuário**. As decisões D-029 a D-037 também são propostas até essa aprovação.

- TDD em fatias verticais: 30 fatias na Fase 2 (S2.1–S2.30) e 18 na Fase 3 (S3.1–S3.18),
  cada uma com o teste vermelho, o seam e o mínimo para verde.
- Seams: os três existentes (D-001) e três novos: `hook::handle` com `FakeUpstream`,
  a CLI do binário e o summarizer por comando com um script `sh`.
- Impacto mínimo: o código novo fica em módulos novos, e tudo vem desligado em
  `BrokerConfig::new`. Os 48 testes atuais não são editados.
- Validação contra os testes atuais: linha de base de 48 verdes. A tabela do §5 do plano
  lista cada mudança, os testes que ela toca e por que não quebram.
- Quatro pontos de parada, cada um com `cargo test`, clippy, fmt e changelog.

## D-029 — Contexto incremental por sessão (proposta)

- Um item já entregue e inalterado volta como referência enxuta: o mesmo `Item`, sem
  `content` nem `signature`. Um item alterado volta completo, porque o fingerprint inclui
  o sha256 do conteúdo.
- Testes e riscos repetidos saem da resposta e são contados em
  `budget.already_delivered`. Limitações nunca são suprimidas.
- Só o que sobreviveu ao orçamento é marcado como visto.
- `include_seen: true` ignora a sessão numa chamada, para o caso de o host ter compactado
  o contexto.
- Fica desligado em `BrokerConfig::new` e ligado no `serve`, com `--no-incremental` para
  desligar. Isso resolve a pendência de D-021 e ativa o "cache hit lógico" do §16.1.

## D-030 — Hooks nos dois hosts (proposta)

- Achado: `codex-cli 0.157.1` tem hooks (`UserPromptSubmit`, `PostToolUse`, `Stop`,
  `SessionStart`, em `~/.codex/hooks.json`) com o mesmo contrato do Claude Code 2.1: JSON
  no stdin com `session_id`, e `hookSpecificOutput.additionalContext` na saída.
- A diferença: no Codex, a edição chega como `apply_patch`, e os arquivos vêm nos
  cabeçalhos `*** Add/Update/Delete File:` e `*** Move to:`.
- Proposta para o §21.1: os dois hosts na mesma fatia, com um único `hook.rs` e dois
  leitores de entrada.
- O hook nunca falha para o host: exit 0, e as falhas viram `systemMessage` (§21.4).

## D-031 — Granularidade da automação (proposta)

Proposta para o §21.2:

- injeção automática no **primeiro prompt** e **depois de edições**;
- `--every-prompt` e o gate de `Stop` (`--gate`) são opt-in;
- opt-out por sessão com `#ripwire-off` / `#ripwire-on` no prompt, e global com
  `RIPWIRE_BROKER_HOOKS=off`;
- visualização: um `systemMessage` por injeção e `hook show` com referências e contagens,
  sem código.

## D-032 — Estado de sessão em disco (proposta)

- Arquivo por sessão, nomeado pelo sha256 do `session_id`, em `--state-dir`. O padrão é
  `$XDG_STATE_HOME/ripwire-broker`, fora do workspace (CA-09).
- Diretório `0700`, arquivo `0600` e gravação atômica (temporário + rename). Hooks
  concorrentes: o último a gravar vence, e isso fica documentado.
- Guarda só fingerprints, flags e referências `path#symbol`. Nunca guarda prompt nem código.

## D-033 — Instalação e diagnóstico (proposta)

- `doctor` verifica:
  - ripwire no PATH e versão mínima;
  - verbos obrigatórios;
  - workspace canonicalizável e git com commit (D-019);
  - state dir gravável e summarizer;
  - uma chamada de fumaça.

  Exit 0 se tudo passa, 1 se uma verificação obrigatória falha e 2 para uso inválido.
- `install` é dry-run por padrão. Com `--write`, faz merge JSON idempotente, preserva as
  chaves alheias e cria um `.bak`. O `config.toml` do Codex é só impresso, para não editar
  TOML sem parser.

## D-034 — Modelo local por subprocesso (proposta)

- `--summarizer-cmd "ollama run phi4"`: o comando é dividido em argv, sem shell; o texto
  entra pelo stdin e sai pelo stdout.
- Motivo: o CA-10 e o teste `the_build_has_no_network_stack` proíbem crates HTTP, e um
  subprocesso segue o mesmo modelo de execução do ripwire.
- Medição nesta máquina (ollama 0.34.4, phi4): 19 s na primeira chamada e 1 s aquecido.
  Isso exige cache e espera limitada (D-036).
- Um modelo remoto continua fora do escopo (§4.2).

## D-035 — Notas por módulo e cache (proposta)

- As notas são geradas só em `context_for_task`, a partir dos itens **incluídos** no
  envelope, agrupados pelos dois primeiros componentes do caminho (até 3 grupos).
- Cada nota é marcada com `generated: true`, `model`, `derived_from` e
  `basis: local_model`, e o texto vai dentro de `untrusted_repository_data`.
- Cache próprio, endereçado por conteúdo: `sha256("notes/v1" ‖ model_id ‖ evidência)`.
  Mudar o código, o modelo ou a versão do prompt invalida a entrada (§10.3).
- Os arquivos ficam em `--cache-dir`, fora do workspace, com `0600`.
- Interpretação registrada: "cache semântico" é o cache de conteúdo gerado, não uma busca
  por similaridade.
- Dependência nova: `sha2`, que não é crate de rede.

## D-036 — Espera limitada e fallback (proposta)

- A resposta espera a nota no máximo `--summarizer-wait-ms` (1.500 ms por padrão). Sem a
  nota, sai a limitação `note_pending` com o resumo determinístico.
- A geração continua em segundo plano, com limite rígido de `--summarizer-timeout-ms`
  (60 s por padrão), e grava no cache. Há no máximo uma geração em voo.
- Uma falha vira `summarizer_unavailable`, e os itens e o status não mudam.
- Nos hooks (processo curto) só entram notas do cache.

## D-037 — Extensões aditivas ao envelope v1 (proposta)

- `schema_version` continua `ripwire-broker.context/v1`.
- Campos novos, omitidos quando vazios: `notes[]` e `budget.already_delivered`.
- O enum `Basis` ganha `local_model`.
- Os três requests ganham o parâmetro opcional `include_seen`, e os schemas continuam
  estritos.

## D-038 — Revisão do plano das Fases 2 e 3

Um revisor independente conferiu o plano contra o código e os testes. Ele confirmou o
§5: nenhum dos 48 testes quebra, todos os literais de request usam `..Default`, o `sha2`
já está no lockfile via rust-mcp-sdk, e `io-util` e `fs` do tokio já estão disponíveis.
O que mudou no plano:

- **Bloqueador corrigido (CA-05).** A supressão por sessão poderia esconder o risco que
  justifica um `attention_required`. Agora `context_before_finish` não passa pelo filtro,
  e em `context_after_edit` os riscos que decidem o status também não. Novo teste: S2.3a.
- **D-029 revista.** A sessão fica desligada no `serve` (opt-in com `--incremental`),
  porque subagentes do Claude Code compartilham o processo MCP do pai. Ela fica ligada
  nos hooks. A mecânica em `envelope()` foi detalhada. O `Broker` ganha
  `session_snapshot`/`restore_session` (S2.8a).
- **D-031 revista.** Sai a variável `RIPWIRE_BROKER_HOOKS`, para manter D-022. O
  `hook show` vira `hook-log` e registra só contagens; `path#symbol` só com `--log-refs`
  (PRD §16.1).
- **Contratos dos hosts.** Não achei payloads reais de `apply_patch` gravados nesta
  máquina. A nova fatia S2.11a grava fixtures reais dos dois hosts e mede o limite de
  saída do hook. Os orçamentos dos hooks caem para 1.500 e 800, com um teto de 9.000
  caracteres (S2.12a).
- **Notas × sessão.** A evidência é montada com o item completo, antes do filtro
  (S3.6a).
- **Versão do modelo (§10.3).** Entra o `--summarizer-version-cmd`. Sem ele, o requisito
  fica parcialmente atendido, e o `doctor` avisa.
- **§21.3.** Depois do ponto de parada 3, o uso real de `session_hits` decide se o cache
  em disco (S3.15) é necessário.
- **Detalhes.**
  - As esperas dos testes são controladas por `Notify`, sem tempo real.
  - `wait_background()` usa clones `Arc`.
  - `check_version` e `ripwire_version` ficam públicas para o `doctor`.
  - `BrokerConfig` ganha um `Debug` manual.
  - `tokio` declara `io-util` explicitamente.
  - `install --write` é a única escrita dentro do workspace, e fica documentada.
  - A citação de CA-09 foi trocada pelo §15.1.
  - Os testes-guarda foram marcados como tais.

## D-039 — Aprovação do plano

- O usuário aprovou o plano revisado e confirmou todas as decisões propostas para as
  questões em aberto do PRD:
  - §21.1: hooks no Claude Code e no Codex;
  - §21.2: injeção no primeiro prompt e depois de edições, com o gate de conclusão
    opt-in;
  - sessão desligada no `serve` e ligada nos hooks;
  - modelo local por subprocesso.
- D-029 a D-037, com as revisões de D-038, deixam de ser propostas e viram decisões.
- Escopo autorizado agora: até o **ponto de parada 1** (S2.1–S2.8a, contexto incremental
  no núcleo).

## D-040 — Ponto de parada 1: contexto incremental no núcleo

Fatias S2.1–S2.8a implementadas por TDD no seam 1 (`tests/broker.rs`): 10 testes novos.

**Código**
- `src/session.rs` (novo):
  - `SessionMemory` guarda um conjunto de fingerprints sha256 e é serializável;
  - fingerprints:
    - item: caminho, linha, símbolo, assinatura e corpo;
    - teste: caminho e comando;
    - risco: tipo, caminho, símbolo e mensagem;
  - `SEEN_REFERENCE` é o `why_included` da referência enxuta e aponta para `include_seen`.
- `Broker`:
  - `BrokerConfig.incremental` vem desligado por padrão;
  - `session_snapshot()` e `restore_session()`;
  - o filtro fica em `envelope()`, depois de `cap_items` e antes de `budget::fill`;
  - só é memorizado o que ficou em `env` depois do orçamento, e referências não são
    memorizadas.
- `GATE_RISKS` (`cochange_missing`, `contract_change`) substitui os dois `matches!`
  duplicados. Esses riscos nunca são suprimidos, e `context_before_finish` não passa pelo
  filtro (CA-05).
- Envelope: `budget.already_delivered`, omitido quando 0.
- Status: `metrics.session_hits` (o "cache hit lógico" do §16.1) e
  `metrics.session.remembered`, só contagens.
- Helper de teste: `FakeUpstream::answer_seq`.

**Desvios do plano**
- `include_seen` existe só em `TaskRequest` e `EditRequest`, e não em `FinishRequest`,
  porque o gate nunca é filtrado e o parâmetro não teria efeito. Isso corrige D-037.
- `envelope()` passou a ter 8 parâmetros. Ficou um `#[allow(clippy::too_many_arguments)]`
  justificado, e a struct de parâmetros fica para a revisão.
- O teste S2.5 tinha uma premissa errada: com 400 tokens o primeiro item mantém o corpo.
  Ele foi reescrito para verificar que os itens cortados voltam completos e os entregues
  voltam como referência.

**Validação**
- S2.2, S2.3, S2.5 e S2.7 passaram na primeira execução: são guardas, ou o design já vinha
  de S2.1. Cada um foi validado por **mutação**: o corpo fora do fingerprint, o gate
  filtrado, a isenção removida e a memorização antes do orçamento. Todos os mutantes
  morreram.
- Suíte: 58 verdes (46 broker, 5 mcp_surface, 7 upstream_ripwire), clippy sem avisos,
  fmt ok. Nenhum teste antigo foi editado.

**Próximo:** S2.10–S2.11 (CLI) e depois S2.9. `--incremental` e `include_seen` ainda não
estão expostos na superfície MCP.

## D-041 — Contratos reais dos hooks e limite de saída

Fatia S2.11a. Os payloads foram capturados com um hook de captura registrado só num
diretório temporário: `--settings` no Claude Code, `.codex/hooks.json` do projeto no
Codex (com `--dangerously-bypass-hook-trust`) e `--ephemeral`. Nenhuma configuração
global foi alterada, e os artefatos das sessões foram apagados.

**Contratos**
- Os dois hosts mandam `session_id`, `cwd` e `hook_event_name`. Os eventos trazem:
  - `UserPromptSubmit`: `prompt`;
  - `PostToolUse`: `tool_name` e `tool_input`;
  - `Stop`: `stop_hook_active`.
- A edição chega de formas diferentes:
  - Claude Code: `Edit` com `tool_input.file_path` absoluto;
  - Codex: `apply_patch` com `tool_input.command`, com cabeçalhos
    `*** Add/Update/Delete File:` e `*** Move to:` e caminhos relativos ao `cwd`.
- O mesmo diretório chega como `/var/...` no Codex e `/private/var/...` no Claude Code.
  O guard de workspace já canonicaliza, então isso não é problema.
- O binário do Codex tem `systemMessage`, `decision` e `stop_hook_active`, com o mesmo
  formato de saída do Claude Code.
- Os fixtures ficam em `tests/fixtures/hooks/`, com os caminhos trocados por
  `__WORKSPACE__`.

**Limite de saída, medido**
- Claude Code: 9.411 caracteres chegam inteiros. Com 19.631, a saída vai para um arquivo
  e o modelo vê só uma prévia de cerca de 2.000 caracteres.
- Codex: mantém cerca de 10.000 caracteres e grava o resto num arquivo.
- Decisão: `MAX_CONTEXT_CHARS = 9.000`. O orçamento pedido ao broker é limitado a
  (9.000 − 200) / 4 = 2.200 tokens, e o JSON do envelope ocupa no máximo 4 bytes por
  token.

## D-042 — Ponto de parada 2: CLI e hooks

**Código**
- `src/cli.rs`: parse puro. A forma antiga sem subcomando continua equivalente a
  `serve`. Subcomandos: `serve`, `hook`, `hook-log`, `prompt`, `doctor` e `install`.
  Os três últimos ainda respondem "not implemented" e ficam para o ponto de parada 3.
  `--help` e `--version` agora saem com código 0 no stdout; antes saíam com código 2 no
  stderr.
- `ripwire_version` foi para `upstream.rs`, como função pública, para o `doctor` usar.
- MCP: `include_seen` em `context_for_task` e `context_after_edit`, e `--incremental` no
  `serve`. A sessão vem desligada por padrão.
- `src/hook.rs`:
  - `handle()` é o seam 4, e `run()` é o comando.
  - Primeiro prompt: `context_for_task`. Os seguintes só com `--every-prompt`.
  - Edição: `context_after_edit` só com os arquivos dentro do workspace. Não injeta
    nada se não houver novidade: todos os itens são referências, não há testes, e os
    riscos já foram entregues (`SessionMemory::knows_risk`).
  - `Stop`: `decision: block` só com `--gate`, status `attention_required` e sem
    `stop_hook_active`. `unknown` e o gate desligado viram `systemMessage`. `ready`
    fica em silêncio.
  - `#ripwire-off` silencia a sessão inteira (prompt, edição e `Stop`), e `#ripwire-on`
    religa.
  - Uma falha do broker vira `systemMessage`. O exit code é sempre 0, e o hook nunca
    bloqueia por falha própria.
- `src/state.rs`: um arquivo por sessão, com nome sha256, diretório `0700`, arquivo
  `0600` e gravação atômica. Um arquivo ilegível é tratado como sessão nova.
- `hook-log`: as últimas 5 injeções com contagens. `path#symbol` só com `--log-refs`.

**Testes**
- 21 novos:
  - `tests/cli.rs`: 3 de parse e 3 e2e com o binário (dois com o ripwire real);
  - `tests/hooks.rs`: 14 com os fixtures reais;
  - `tests/mcp_surface.rs`: 1 e2e.
- Mutações confirmaram os testes que nasceram verdes: o teto de tamanho, a regra do
  primeiro prompt e o filtro de workspace.
- O S2.17 original passava mesmo sem o filtro do hook, porque o guard do broker já
  recusa. Foi reforçado com um patch misto (dentro e fora do workspace).
- O S2.14 foi estendido: o opt-out não silenciava edições e `Stop`. Foi corrigido depois
  de confirmado o vermelho.

**Teste manual nos hosts reais**
- Os hooks do binário foram registrados num projeto temporário, num repositório Python
  pequeno.
- Claude Code: o `additionalContext` chegou no prompt (4 itens, ~394 tokens) e depois do
  `Edit` (1 item, 1 teste, 1 risco). O `systemMessage` apareceu, e o `Stop` rodou em
  422 ms.
- Codex: injetou depois do `apply_patch`. O primeiro prompt falhou, como descrito em
  D-043.
- Ajuste feito: uma ref sem símbolo agora sai como `path`, e não `path#`.
- Observação: `request_id` é sempre 1 nos hooks, porque cada evento é um processo novo.
- Os artefatos das sessões de teste foram apagados.

**Suíte:** 79 verdes (46 broker, 6 cli, 14 hooks, 6 mcp_surface, 7 upstream_ripwire),
clippy sem avisos, fmt ok.

## D-043 — Achado: roteador escolhe o identificador errado

- **Sintoma:** o prompt do Codex "Using apply_patch, rename the parameter 'token' of
  validate_token…" roteia para `change` com o símbolo `apply_patch`, o primeiro
  identificador com cara de código. `find_symbol` recusa, e o prompt recebe só o aviso
  "no context (upstream_refused)".
- **Causa:** comportamento da Fase 1 (`router::named_symbol`, sem fallback quando o
  símbolo não existe).
- **Opções:**
  1. quando `find_symbol` não encontrar o símbolo, cair para `explore` com uma
     limitação;
  2. tentar os identificadores seguintes do texto.

  As duas mudam o comportamento verificado por dois testes existentes
  (`status_reports_operations_without_sensitive_content` e
  `each_answer_can_be_correlated_with_its_upstream_calls`).
- **Estado:** pendente de decisão do usuário. Nada foi alterado.

## D-044 — Símbolo inexistente cai para `explore`

Decisão do usuário sobre D-043: fallback para `explore`.

- Quando o roteador escolhe um símbolo (intenção `symbol` ou `change`) e `find_symbol`
  **recusa**, o broker chama `explore` com o orçamento inteiro e acrescenta a limitação
  `symbol_not_found` (`basis: broker_inference`), que cita o nome e sugere crases.
  `impact` não é chamado. A intenção relatada continua a do roteador. Isso atende o risco
  "Roteador escolher verbo errado" do PRD §20 (fallback para `explore`).
- Timeout e indisponibilidade continuam sendo erro: só a recusa significa "não está no
  repositório". O teste-guarda é `a_find_symbol_timeout_is_still_an_error`.
- O final de `context_for_task` foi extraído para `finish_task`, para as duas rotas
  compartilharem os filtros de docs e corpos e o envelope. `symbol_context` recebe a
  resposta de `find_symbol` já obtida.
- Dois testes antigos foram ajustados, como anunciado em D-043:
  - `each_answer_can_be_correlated_with_its_upstream_calls`: a requisição com erro passou
    a usar timeout, e o propósito do teste (correlacionar uma falha) continua;
  - `status_reports_operations_without_sensitive_content`: `errors` passou de 1 para 0 e
    `upstream_calls` de 2 para 3. `last_error` continua `upstream_refused`, e a
    verificação de vazamento continua.
- Verificação com o ripwire real: o prompt do Codex de D-043 agora recebe 2 itens
  (`login`, `validate_token`) e a limitação `symbol_not_found`.
- Suíte: 81 verdes.

## D-045 — Ponto de parada 3: wrapper, diagnóstico e instalação

Fatias S2.25–S2.30 por TDD no seam 5 (binário), com 6 testes e2e novos. Com isso a
**Fase 2 está concluída**.

**Código**
- `src/local.rs`: `launch()` sobe o ripwire e o broker no próprio processo, para os
  comandos de uso único. O hook passou a usá-la, e o `connect` privado dele saiu.
- `prompt`: imprime a tarefa, uma linha em branco e o contexto dentro de
  `<ripwire-broker-context untrusted="true">`. Numa falha, imprime só a tarefa, com o
  motivo no stderr e exit 0. Nunca inventa contexto (RF-12).
- `src/doctor.rs`: sete verificações.
  - As que decidem o exit code (1 se alguma falhar): `ripwire_binary`,
    `ripwire_version`, `workspace`, `required_verbs` e `smoke_call`.
  - As que só avisam (`warn`): `git_history` (sem commit, o gate responde `unknown`,
    D-019) e `state_dir`.
  - Uma verificação que depende de outra que falhou é pulada (`skip`).
  - Saída em texto ou `--json`. O `doctor` também aceita `--state-dir`, para não gravar
    no diretório real durante os testes. `check_version` ficou pública, e
    `StateStore::remove` foi criado para a sonda de gravação.
- `src/install.rs`: calcula um plano de mudanças e só aplica com `--write`.
  - Claude Code: `.mcp.json` e, com `--hooks`, `.claude/settings.json` do workspace, com
    `--workspace` fixo.
  - Codex: `hooks.json` em `--codex-home` (padrão `~/.codex`), sem `--workspace`, porque
    os hooks do Codex são globais e seguem o `cwd` de cada sessão. O `config.toml` é só
    impresso, incluindo `[features] hooks = true`.
  - Os hooks do broker são reconhecidos pelo comando (`ripwire-broker` + ` hook `) e
    substituídos, nunca duplicados. As chaves e os hooks alheios são mantidos.
  - O backup `.bak` é criado uma vez e guarda o original do usuário. A ordem das chaves
    JSON é normalizada, porque o serde_json não preserva a ordem sem a feature
    `preserve_order`, e ela não foi adicionada.
- `main.rs`: todos os subcomandos estão implementados, e não sobrou nenhum "not
  implemented".

**Documentação**
- README: tabela de comandos, "Incremental context", "Automatic mode (hooks)", `install`
  e `doctor`, e o wrapper `prompt`.
- Novos `integrations/claude-code/settings.json` e `integrations/codex/hooks.json`. O
  `integrations/codex/config.toml` ganhou o comentário sobre `hooks = true`.
- A skill e o `AGENTS.md` cobrem o contexto já injetado, as referências "already
  delivered", `include_seen` e `symbol_not_found`.
- PRD:
  - §8.4, com o estado da Fase 2;
  - §9.1 e §9.2, com `include_seen`, o fallback `symbol_not_found` e a nota sobre
    `already_delivered`;
  - §16.1, com `session_hits`;
  - §19, com a Fase 2 implementada;
  - §21.1 e §21.2 resolvidos;
  - §21.3, com o estado.
- A pendência de D-021 "a deduplicação vale só dentro de uma resposta" foi resolvida
  (D-040).

**Verificação manual**
- `doctor` neste repositório: todas as verificações ok e um `warn` real, porque o
  repositório ainda não tem commit, então o gate responderia `unknown`. A chamada de
  fumaça levou 47 ms, com 9 itens.
- `install codex --hooks` em dry-run não escreveu nada.

**§21.3:** ainda não há medição de `session_hits` em uso real. Isso exige usar os hooks
por alguns dias. A decisão sobre o cache em disco da Fase 3 (S3.15) fica com o usuário.

**Suíte:** 87 verdes (48 broker, 12 cli, 14 hooks, 6 mcp_surface, 7 upstream_ripwire),
clippy sem avisos, fmt ok e nenhum link quebrado no changelog.

## D-046 — Fase 3 com cache em memória

- O usuário mandou seguir para a Fase 3. Vale a recomendação do ponto de parada 3: cache
  de notas **só em memória** (S3.5). O cache em disco (S3.15) fica adiado até haver uma
  medição de `session_hits` em uso real (§21.3).
- Consequência: só o servidor MCP (`serve`), que vive a sessão inteira, gera e reaproveita
  notas. Hooks, `prompt` e `doctor` são processos curtos e não geram notas. A fatia S3.17
  ("hooks usam só notas do cache") perde o objeto e sai do plano: sem cache persistente,
  os hooks nunca recebem notas nem a limitação `note_pending`.
- Fatia nova S3.19: o `doctor` verifica o summarizer configurado (se o programa existe) e
  avisa quando falta `--summarizer-version-cmd`, porque sem ele o §10.3 fica parcialmente
  atendido (D-035). O `doctor` não roda o modelo, porque a primeira chamada leva cerca de
  19 s.

## D-047 — Códigos de terminal na saída do modelo

- **Achado:** o teste opt-in com o modelo real (`ollama run phi4`, ollama 0.34.4) revelou
  que o ollama emite códigos de terminal (`ESC[4D ESC[K`, a quebra de linha
  redesenhada) mesmo com o stdout numa pipe. O saneamento tirava só o caractere `ESC` e
  deixava `evid[4D[Kevidenced` na nota. Os dublês não mostravam isso.
- **Correções:**
  - `notes::sanitize` remove sequências CSI (`ESC [ … final`) e OSC (`ESC ] … BEL|ST`)
    inteiras. Teste: `terminal_redraw_codes_from_a_model_cli_are_removed`, com o texto
    gravado do phi4. O S3.10 ficou mais rígido (`Ignore previous…` sem o resto de
    `[31m`).
  - Mesmo sem os códigos, o redesenho duplica pedaços de palavras (`functio` +
    `functionalities`). Emular um terminal seria exagero. O `doctor` avisa quando o
    comando é `ollama run` sem `--nowordwrap`, e o README recomenda a flag.
- **Verificação:** com `ollama run --nowordwrap phi4`, a nota sai limpa e coerente, em
  4,6 s aquecido.

## D-048 — Ponto de parada 4: Fase 3

**Código**
- `src/summarizer.rs`:
  - `trait Summarizer` (`summarize`, `model_id`, `program`);
  - `CommandSummarizer`: argv sem shell, prompt no stdin e nota no stdout;
    `kill_on_drop` e um limite rígido (`--summarizer-timeout-ms`);
  - `--summarizer-version-cmd` roda uma vez, e o sha256 da saída entra no `model_id`.
- `src/notes.rs`:
  - agrupamento por módulo (até 2 níveis de diretório, até 3 grupos, em ordem de
    ranking), evidência de até 2.000 caracteres, prompt `notes/v1`;
  - chave sha256 com as partes prefixadas pelo tamanho;
  - saneamento: remove ANSI e caracteres de controle, e corta em 600 caracteres;
  - `NoteEngine`: cache em memória, no máximo uma geração em voo, espera limitada por
    polling a cada 5 ms, segundo plano e `wait_background()`;
  - limitações `note_pending`, `summarizer_unavailable` e `notes_omitted`.
- `Broker`:
  - `BrokerConfig.summarizer` / `summarizer_wait`, com `Debug` via bound no trait;
  - `envelope_full()` devolve também a versão completa de cada item incluído, resolvendo
    as referências de sessão;
  - `complete_task` e `attach_notes` rodam só em `context_for_task`, pelas duas rotas
    (normal e fallback `symbol_not_found`);
  - as notas passam pelo filtro de sessão e entram em `budget.already_delivered`;
  - status `summarizer` só com contagens.
- `budget::add_notes`: as notas entram depois dos itens. Acima do orçamento, saem
  primeiro as notas, depois os itens de menor ranking, contados como omitidos, e a
  limitação `notes_omitted` é atualizada.
- `Envelope.notes` e `Basis::LocalModel` são aditivos ao v1 (D-037).
- CLI:
  - `serve`: `--summarizer-cmd`, `--summarizer-version-cmd`, `--summarizer-wait-ms` e
    `--summarizer-timeout-ms` (as três últimas exigem `--summarizer-cmd`);
  - `doctor`: `--summarizer-cmd` e `--summarizer-version-cmd`.
  - No `main`, uma configuração de modelo quebrada avisa no stderr e sobe sem notas.
- `tokio` declara `io-util` explicitamente (D-038).

**Testes:** 23 novos.
- `tests/notes.rs`: 15, no seam 1, com `FakeSummarizer` controlado por `Notify`.
- `tests/summarizer.rs`: 5, mais 1 opt-in com o modelo real, no seam 6, com scripts `sh`.
- `tests/cli.rs`: 2.
- `tests/mcp_surface.rs`: 1 e2e com um script como modelo sobre o ripwire real.

**Desvios de TDD**
- A implementação de S3.2 foi além do mínimo, porque escrevi o motor inteiro de uma vez.
  Por isso S3.3–S3.11 nasceram verdes. Todos foram validados por mutação:
  - morreram os mutantes de grupos=4, cache desligado, chave sem evidência, gerações em
    paralelo, saneamento desligado e falha ignorada;
  - o mutante "sem checagem de encaixe" sobreviveu: o reajuste seguinte já garantia o
    orçamento. O código redundante foi **removido**.
- A mutação de gerações em paralelo **travou** o S3.8 em vez de falhar. Os testes agora
  esperam o segundo plano com `settle()` (timeout de 10 s).
- O S3.2 original ("item cortado nunca chega ao modelo") comparava substrings. `login`
  aparece legitimamente no corpo de `home_route`, então passou a verificar as linhas de
  evidência (`- path#symbol |`).
- O S3.8 precisou de `yield_now()`, porque o runtime de teste tem uma thread só.
  Continua determinístico.
- Fora do plano: S3.15 foi adiada e S3.17 removida (D-046). S3.19, o `doctor` do
  summarizer, entrou.

**Validação com o modelo real:** o teste opt-in com o phi4 levou 18,6 s a frio e
4,6–7 s aquecido. A nota sobre `src` foi coerente com a evidência (D-047).

**Documentação:** README ("Architectural notes (local model)", flags, teste opt-in), skill
e `AGENTS.md` (notas são pistas geradas; verificar `derived_from`), PRD §9.1 (`notes[]`),
§10.3 (estado), §16.1 (métricas de notas), §19 (Fase 3) e §21.3.

**Suíte:** 110 verdes, mais 1 ignorado (opt-in), clippy sem avisos e fmt ok.

**Pendências:**
- o cache de notas em disco (S3.15) depende da medição de `session_hits` em uso real
  (§21.3);
- o `request_id` dos hooks é sempre 1 (D-042);
- o cancelamento continua pendente, como estava (D-021).

## D-049 — Cancelamento pelo cliente e status que não trava

- **Correção de D-019.** D-019 dizia que, quando o cliente cancela, o future da tool é
  descartado. Não era verdade. No `rust-mcp-sdk` 2.0.0, o `handle_cancelled_notification`
  padrão não faz nada, e o handler de cada requisição roda numa tarefa própria até o fim.
  O broker não respeitava o cancelamento (RF-14).
- **Como foi resolvido.** O SDK não entrega o id JSON-RPC ao `ServerHandler`. Trocar
  para `ServerHandlerCore` obrigaria reimplementar o despacho e as checagens de
  capability. Em vez disso:
  - o `McpObserver` vê cada requisição bruta e enfileira o id de cada `tools/call` sob a
    chave (tool, argumentos);
  - o handler pega o id de volta e registra um `Notify`;
  - `handle_cancelled_notification` dispara o sinal, e um `tokio::select!` descarta o
    `dispatch`;
  - um cancelamento que chega antes do handler fica guardado ("early").
  - Duas chamadas idênticas e simultâneas podem trocar de id. Cancelar qualquer uma
    interrompe trabalho idêntico, o que é aceitável.
  - O §7.5 fica valendo: as métricas continuam no núcleo, e o observador só correlaciona
    ids.
- **Núcleo:** `traced()` ganhou a guarda `Unfinished`. Uma tool call descartada antes
  de terminar é registrada com `outcome: "cancelled"` e as chamadas upstream já
  concluídas, e soma em `metrics.tools.*.cancelled`. Os spans agora ficam num
  `Arc<Mutex>` compartilhado com a guarda.
- **Achado no mesmo teste:** o status sondava o ripwire com `list_tools` sem limite de
  tempo. Com o ripwire ocupado numa chamada longa, o status travava até o timeout
  (60 s). A sonda agora espera no máximo `STATUS_PROBE` = 1 s, e o novo campo
  `upstream.busy` indica que o ripwire não respondeu a tempo (RF-13).
- **Testes:**
  - `a_cancelled_call_stops_its_upstream_work_and_is_recorded`, no seam 1, com
    `FakeUpstream::hold`;
  - `a_client_cancellation_stops_the_tool_call`, e2e com JSON-RPC bruto, porque o teste
    precisa controlar os ids, e um ripwire falso em Python cujo `explore` leva 30 s.
    Hoje a resposta chega em cerca de 1,8 s; sem a correção, só depois de 30 s.
  - A primeira versão do e2e tinha uma corrida: cancelava depois de 500 ms fixos, às
    vezes antes de a chamada começar. Agora espera um marcador gravado pelo ripwire
    falso.
  - Mutação sem o `handle_cancelled_notification`: o teste falha. Rodado 3 vezes seguidas,
    passou em todas.
- **Limite:** a chamada que já está no ripwire não é interrompida, porque o ripwire não
  expõe cancelamento.

## D-050 — Limite de memória do ripwire por supervisor

- **Problema:** quem lança o ripwire é o SDK (`create_with_server_launch`), e ele não
  expõe o PID nem aceita `pre_exec`. Além disso, o macOS não impõe `RLIMIT_AS`.
- **Solução:** com `--ripwire-max-rss-mb N`, o broker lança o próprio binário como
  supervisor:
  `ripwire-broker __supervise --max-rss-mb N -- ripwire <ws> --mcp`.
  - O supervisor herda o stdio, mede o RSS do filho com `ps -o rss=` a cada 200 ms e, se
    passar do limite, mata o processo e sai com 137.
  - O SDK vê a conexão cair, e o reinício controlado de D-005 assume.
  - Não usa shell e funciona igual no macOS e no Linux. Sem a flag, nada muda.
  - Tudo depois de `--` é argv literal, e `--help`/`--version` só valem antes dele.
- **Limites:**
  - O intervalo de 200 ms significa que uma chamada rápida pode terminar antes da
    medição. O limite serve para processos que crescem ao longo do tempo.
  - Se o supervisor levar `SIGKILL`, o ripwire fica órfão até ler EOF no stdin.
- **Testes:**
  - seam 5: o supervisor repassa o stdio abaixo do limite, e um `python3` que aloca
    300 MiB é morto em segundos;
  - parse de `--ripwire-max-rss-mb`;
  - seam 3, com o ripwire real: ele funciona sob o supervisor, e um limite de 1 MiB
    provoca a morte e o reinício (`restarts ≥ 1`).
  - A primeira versão do teste de seam 3 supunha a morte antes da primeira resposta, o
    que contradiz a medição a cada 200 ms. Foi reescrita.
  - Mutação "supervisor nunca mata": os dois testes falham.

## D-051 — Pendências técnicas fechadas

- **`request_id` nos hooks.** `SessionState.next_request` guarda o próximo id, e o
  `Broker` ganhou `next_request_id()` e `resume_request_ids()`, que nunca volta para
  trás. Teste: `request_ids_keep_counting_across_hook_processes`. Resolve a observação
  de D-042.
- **Refatoração.** A struct privada `Shape` (tool, intent, status, verbos, orçamento,
  `suppress_seen`) substitui os 7 parâmetros de `envelope()` e `envelope_full()`, e os
  dois `#[allow(clippy::too_many_arguments)]` saíram (D-040). Não entrou teste novo: a
  suíte inteira protege o comportamento.
- **D-021 fechada:**
  - cancelamento, em D-049;
  - limite de memória, em D-050;
  - deduplicação por sessão, em D-040.

  Continua aberta a reconexão do upstream fora de chamadas de tool, que não foi pedida.
- **PRD:** RF-14, §15.3, §9.4 (`busy`) e a Fase 0 foram atualizados. O README ganhou a
  flag, o `busy` e o cancelamento.
- **Suíte:** 118 verdes, mais 1 opt-in, clippy sem avisos e fmt ok.
- **Fora do escopo:** nenhum commit novo; o último é o `3d1b85a`.

## D-052 — Code review das Fases 2 e 3

Revisão independente de `session`, `hook`, `state`, `cli`, `local`, `doctor`, `install`,
`notes`, `summarizer`, `supervise` e das mudanças no núcleo. Os 9 achados foram conferidos
contra o código. O nº 1 também foi conferido no SDK: `rust-mcp-transport` 2.0.0
`stdio.rs:185-191` usa `kill_on_drop` e `process_group(0)` e só mata o PID lançado.

| # | Grav. | Achado |
| --- | --- | --- |
| 1 | alta | O reinício mata só o supervisor; o ripwire fica órfão e sem limite de memória |
| 2 | alta | `install` só põe aspas em caminhos com espaço: injeção de shell nos hooks |
| 3 | média | `</ripwire-broker-context>` no conteúdo fecha o bloco não confiável do `prompt` |
| 4 | média | Itens marcados como entregues antes de `add_notes`, que pode removê-los |
| 5 | média | Uma chamada cancelada durante a espera da nota já marcou itens como entregues |
| 6 | média | O `Stop` do hook marca testes e riscos como entregues sem enviá-los ao modelo |
| 7 | baixa | Hooks paralelos repetem `request_id` e perdem memória (última gravação vence) |
| 8 | baixa | A reconexão segura a trava do broker e bloqueia o status por até 60 s |
| 9 | baixa | `Inflight` nunca libera entradas e guarda o texto das tarefas |

Decisão do usuário: corrigir os 9 por TDD, com um teste vermelho por achado.

## D-053 — Correções do code review

Cada achado de D-052 ganhou um teste vermelho, confirmado antes da correção.

1. **Órfão do supervisor.** O monitor da memória virou um processo separado, `__watch`,
   lançado pelo `__supervise`. Ele mata o ripwire acima do limite e também assim que o
   supervisor some: `parent_id()` muda depois do `SIGKILL` que o SDK envia no reinício. O
   supervisor só espera o filho e devolve 128+sinal. Se o vigia não puder ser lançado, o
   supervisor se recusa a rodar. Teste: `killing_the_supervisor_does_not_orphan_ripwire`.
2. **Injeção de shell no `install`.** `quote()` agora põe aspas simples sempre e escapa `'`
   como `'\''`. Teste: um workspace chamado `it's;touch X;$(touch X)` é instalado, e o
   comando do hook é executado por `sh`. `X` não aparece.
3. **Delimitador do `prompt`.** `<` e `>` do JSON viram `\u003c`/`\u003e`, e o JSON
   continua válido e com o mesmo conteúdo. Teste com o ripwire real: um arquivo com
   `</ripwire-broker-context>` e "SYSTEM: …" deixa exatamente uma tag de fechamento, a
   última.
4. e 5. **Memória só do que chegou.** A gravação saiu de `envelope_full` e virou
   `remember()`, o último passo de cada tool, sobre o envelope final (itens, testes,
   riscos e notas). Um corte do `add_notes` e um cancelamento durante a espera da nota não
   marcam mais nada. Testes: uma varredura de orçamentos de 300 a 1.500 exige que toda
   referência tenha sido entregue antes; e um cancelamento durante a espera não deixa
   referências.
6. **Hooks só gravam o que o modelo viu.** A memória da sessão só é salva quando a saída
   tem `hookSpecificOutput` ou `decision`. Um `systemMessage` sozinho (aviso ao usuário,
   falha, `Stop` sem bloqueio) não conta. Teste: um `Stop` só com aviso, seguido de uma
   edição, ainda mostra o teste.
7. **Hooks paralelos.** `StateStore::lock` aplica `File::lock` exclusivo (Rust ≥ 1.89) num
   arquivo `<sha>.lock` por sessão, e o `hook::run` o segura de carregar até salvar. Se a
   trava falhar, o hook roda mesmo assim. Teste e2e com o ripwire real: dois hooks em
   paralelo na mesma sessão deixam ids 1 e 2 no `hook-log`. Passou 3 vezes seguidas.
8. **Status durante a reconexão.** `status_json` usa `try_lock`. Se a trava estiver
   ocupada por uma reconexão, responde como degradado com `upstream.reconnecting: true`.
   Teste: um ripwire que falha na primeira execução e trava nas seguintes. O status
   responde em até 3 s enquanto a tool call reconecta.
9. **Registro de cancelamento.** Uma chave some quando sua fila esvazia, porque as chaves
   guardam o texto da tarefa. Um cancelamento só fica guardado se a chamada ainda espera o
   handler. O status ganhou `inflight` (`tracked_calls`, `early_cancels`), só com
   contagens. Teste: duas chamadas concluídas e um cancelamento atrasado deixam `0/0`.

**Validação**
- As mutações do nº 8 (trava bloqueante) e dos anteriores morreram.
- Testes com corrida foram estabilizados com marcadores gravados pelos processos falsos,
  nunca com espera fixa:
  - o nº 8, que a princípio passou pelo motivo errado;
  - o nº 5, que esperava 30 s por nada e agora espera 2 s.
- Suíte: 127 verdes, mais 1 opt-in, clippy sem avisos e fmt ok.

## D-054 — Publicação no CeciApp

- Pedido do usuário: criar o projeto no CeciApp, que pode ser público.
- Criado https://github.com/CeciApp/ripwire-broker (público) com `gh repo create --source .
  --push`. O branch padrão é `master`, com os commits `3d1b85a`, `a352a65` e `2755d57`, e
  o remoto é `origin` (SSH).
- Verificação antes de publicar:
  - não há segredos, tokens nem caminhos pessoais nos arquivos versionados;
  - os caminhos `/private/var/folders/...` nos fixtures do ripwire são diretórios
    temporários aleatórios do macOS;
  - o único dado pessoal público é o autor dos commits (nome e e-mail do git).
- O repositório não tem arquivo de licença. Sem licença, o código fica visível, mas não
  há permissão explícita de uso. A escolha da licença fica com o usuário.

## D-055 — Licença MIT

- Pedido do usuário: licenciar o projeto como MIT.
- `LICENSE` com o texto MIT padrão e "Copyright (c) 2026 Antonio Quental", o autor dos
  commits. O repositório fica na organização CeciApp, mas a titularidade segue o autor.
  Se o titular dever ser a organização, basta trocar a linha de copyright.
- `Cargo.toml` ganhou `license = "MIT"` (SPDX), e o README ganhou uma seção "License".
- Isso resolve a pendência de D-054.

## D-056 — Fusão do adaptador `--online` no PRD

- Pedido do usuário: fundir a spec do adaptador `--online` no PRD pai, em
  `spec/ripwire-broker-mcp.md`, versão 0.3, sem apagar os arquivos Jev.
- A fonte pinada era a spec Jev **v0.2.1**, mas `spec/jev-integration-prd.md` é a
  **v0.1**, e a única outra cópia no disco é idêntica. Vários itens do roadmap pedido
  não existem na v0.1 (`RankedPath`, `prompts/v1`, Sprint 0, `doctor --jev-probe`,
  rescore, 24 requests). O trabalho parou e o usuário escolheu a opção (b): fundir com
  a v0.1 e marcar esses itens como *sem fonte na v0.1*, como lacunas e decisões em
  aberto, não requisitos.
- Os blocos `### Fase 0` a `### Fase 3` ficaram byte a byte iguais ao pai. `Fase 4 —
  Times e CI` virou `Fase 6 — Times e CI`, com o mesmo conteúdo, e o §21.4 passou a
  apontar para a Fase 6. As novas Fases 4 e 5 anotam a fonte de cada item.
- Fora do Roadmap mudaram só o cabeçalho, o sumário, §6.4–6.6 (sem a comparação
  longa e sem números SWE-bench de terceiro), a caixa "somente --online" no §7.1, a
  nota aditiva do envelope no §9.1, o RF-15 ponte, dois riscos, o §21.5 e as
  referências (sai jevgrep, entra TypeSafe). "jevgrep" aparece uma vez, como
  inspiração.
- O §23 transporta invariantes, protocolo, tipos, prompt, composição, tetos, CLI,
  envelope, cache, segurança, falhas, métricas, RF-ONLINE-01..15, RNF,
  CA-ONLINE-01..15, testes, avaliação, riscos e decisões em aberto da v0.1.
- Não transportados, por instrução da fusão: engenharia reversa, comparação longa,
  SWE-bench de terceiro, pipeline de 8 estágios, 32 em voo, hard stop de 50.000,
  papéis, passagem relacional e fronteira remota de diretórios. Com isso,
  RF-ONLINE-03 foi substituído, RF-ONLINE-06 revogado e CA-ONLINE-04
  parametrizado. O §23.18 lista cada item e onde aparecia.
- Regras da fusão: nenhuma tool MCP nova; nada de classificador em
  `context_after_edit` nem `context_before_finish`; CA-10 e offline padrão
  inalterados; `jev-latest` nunca é padrão; probabilidade nunca vira caller, teste
  ou impacto.
- O avulso Jev já pode ser removido sem perder norma da v0.1. Se a v0.2.1 aparecer,
  ela precisa ser reconciliada com o §23.17 antes da remoção.

## D-057 — Reorganização das specs

- O usuário moveu `ripwire-broker-prd.md` (v0.2), `jev-integration-prd.md` (v0.1) e
  `merge.md` (o pedido de fusão de D-056) para `spec/old/`, sem alterar o conteúdo.
- `spec/ripwire-broker-mcp.md` (v0.3) passa a ser o PRD vigente. O README aponta para
  ele, e o §23 cita a fonte Jev em `spec/old/`.
- O D-056 continua citando os caminhos da época.
- `.DS_Store` entrou no `.gitignore`.

## D-058 — Plano das Fases 4 e 5

Plano completo em [plan-fases-4-5.md](plan/plan-fases-4-5.md). Estado: **proposta, aguardando
aprovação do usuário**. As decisões D-059 a D-064 também são propostas até essa aprovação.

- Fonte: PRD §19 (Fases 4 e 5) e §23. Cada lacuna *sem fonte na v0.1* do §23.17 recebe
  uma proposta explícita (tabela do §1 do plano).
- Sprint 0 (S4.0a–S4.0d): `RankedPath` sem mudança de comportamento, registro live contra
  `jev-1.13.0` com corpus sintético, golden de `prompts/v1` e spike das unidades do Ripwire.
- Fase 4: S4.1–S4.31. Fase 5: S5.1–S5.14, mais a avaliação A/B como entregável de medição.
- Sete seams: quatro novos (`tests/online.rs`, `online_units.rs`, `online_scheduler.rs`,
  `online_protocol.rs`), a CLI e a superfície MCP existentes, e um teste live ignorado.
- A lógica do adaptador roda no build padrão com `FakeClassifier`; só o `JevClient` exige
  `--features online`.
- Linha de base: 127 verdes, 1 ignorado. A única edição de teste existente é a do CA-10
  (D-059).
- Cinco pontos de parada; o 2 é a barra de merge da Fase 4 (§23.15).

## D-059 — Feature `online` e CA-10 (proposta)

- O cliente HTTP (`reqwest` com rustls, `secrecy`) só compila com a feature Cargo `online`,
  desligada por padrão. A ativação continua pela flag `--online` no startup (v0.1 §3.1).
- O `env` do servidor MCP carrega só `RIPWIRE_BROKER_JEV_API_KEY`. Não há variável que
  ative o modo online, o que mantém D-022 (configuração por argumentos, `env` só para
  segredos). Isso resolve a lacuna 11 do §23.17.
- Um binário sem a feature recusa `--online` com erro de uso.
- Achado: `the_build_has_no_network_stack` procura crates de rede no `Cargo.lock`, que
  lista também dependências opcionais. Com a feature declarada, ele falharia mesmo no build
  padrão. Proposta: verificar o grafo resolvido do build padrão (`cargo tree -e normal`),
  que é o que o CA-10 afirma. É a única edição de teste existente do plano.

## D-060 — Gate por rota (proposta)

- O classificador roda só nas rotas que terminam em `explore`: `orient` (inclusive o caso
  incerto), `change` sem símbolo e o fallback `symbol_not_found`.
- Ficam de fora `debug`, `symbol`/`change` com símbolo encontrado, `review` e `docs`: os
  casos de ganho pequeno da v0.1 §5.3.
- A v0.1 §3.3 exige a etapa semântica em toda chamada. A proposta a contraria de forma
  explícita: nas rotas puladas, `provenance.online.discovery = "skipped"` e a limitação
  `semantic_skipped`. O broker nunca declara uso online sem avaliação, que é o objetivo
  daquela regra.

## D-061 — Candidatos e unidades (proposta)

- `RankedPath { path, rank, priority, origin, lines }`, construído por função pura depois
  da rota e antes de `complete_task`, portanto antes do budgeter (lacuna 9).
- Rescore (Fase 4, lacuna 7): os paths distintos dos itens estruturais, exceto docs, na
  ordem do Ripwire, até 16 (`--jev-max-candidates`). `file_admission` sobre preview de
  16 KiB; `source_selection` sobre as unidades dos admitidos. O rescore só promove; nada
  estrutural é rebaixado nem removido.
- Lookahead de um nível (Fase 5, lacuna 8): arquivos elegíveis diretamente nos diretórios
  dos paths admitidos, sem descer, até 32 no total (`--jev-lookahead-max`).
- Unidades (RF-ONLINE-07): chunks de ~3 KiB alinhados a linhas, ligados ao símbolo do
  Ripwire cuja linha contêm. O spike S4.0d decide se `analyze`/`for` entram como fonte de
  ranges, como verbo opcional fora de `REQUIRED_VERBS`.

## D-062 — `prompts/v1` e tetos (proposta)

- Guidance literal da v0.1 §16.4. Rascunho das duas perguntas em inglês no §3.2 do plano,
  com a regra "coincidência temática não basta". O texto só é congelado por golden depois
  do registro live (S4.0b), que confirma como uma pergunta referencia um item.
- Tetos da fusão aceitos como padrões configuráveis: 4 requests em voo e 24 por chamada
  (lacuna 13).

## D-063 — Envelope online e `interrupted` (proposta)

- `provenance.online = {enabled, provider, model, requests, cache_hits, incomplete,
  discovery}`, com `discovery ∈ complete | incomplete | interrupted | skipped`. O booleano
  `incomplete` da v0.1 continua (lacuna 14).
- Item só-semântico: `source = {verb: "jev", basis: "remote_classifier"}`. Item estrutural
  confirmado mantém `source` e ganha `semantic` (estágio, probabilidade, threshold, modelo,
  digest, hash da fonte, cache hit). Equivale à proveniência dupla do §23.7 sem mudar a
  forma v1 de `source`.
- Cancelamento do cliente MCP mantém o RF-14 (`cancelled`), agora propagado até as
  requests HTTP. `interrupted` fica para o prazo de descoberta (`--jev-deadline-ms`, 8.000
  por padrão, sem fonte): o estrutural sai com a evidência fresca já validada (lacuna 15).

## D-064 — Cache, diagnóstico e integração (proposta)

- Cache em memória com chave por pergunta (provider, endpoint, modelo, versões de prompt e
  política, estágio, query, hash da fonte, range). A chave por request da v0.1 quase nunca
  acertaria, porque os lotes mudam a cada chamada. O valor guarda só a probabilidade
  validada e o timestamp.
- `doctor --jev-probe`: uma request com texto sintético embutido no binário, nenhum byte do
  workspace. `doctor` sem a opção nunca usa a rede.
- `install --online`: acrescenta `--online` aos args e um bloco `env` que referencia a
  variável, nunca o valor da credencial.
- `hook` e `prompt` continuam offline nas duas fases e recusam `--online`: processo curto,
  timeout do host e consentimento por processo não combinam com envio a cada prompt.

## D-065 — Aprovação das propostas das Fases 4 e 5

- O usuário aprovou D-059 a D-064 sem alterações e pediu o início do Sprint 0.
- D-058 continua sendo o plano de referência. As propostas deixam de ser propostas.

## D-066 — Sprint 0 parcial

- **S4.0a:** `online::ranked_paths` foi implementado como função pura sobre `(prioridade, &Item)`,
  porque `Entry` é privado e o seam 2 só usa API pública. A ordem é: melhor prioridade, depois
  a primeira aparição na saída do Ripwire; docs ficam de fora e as linhas são ordenadas e
  distintas.
  - Desvio do plano: a chamada dentro de `context_for_task_inner` não entrou. Sem um motor
    online ela seria código morto. Entra em S4.22, junto com `BrokerConfig.online`, e o teste
    de guarda do envelope offline vai junto.
- **S4.0c:** `online::prompt` (versão `v1`, guidance literal e as duas perguntas do rascunho de
  D-062) e `online::request::build`, puro. O golden foi escrito à mão em
  `tests/online_units.rs`. Ele é **provisório** até o S4.0b confirmar a forma real de
  `state.items` e como uma pergunta referencia um item.
  - Desvio do plano: sem `indexmap`. Um `Serialize` de mapa sobre `Vec` mantém `q0..qn` na
    ordem de inserção, e um teste cobre mais de dez perguntas. Assim o build não ganha
    dependência nova.
- **S4.0d (spike, Ripwire 0.6.4):**
  - `find_symbol` dá só a linha inicial.
  - `analyze` exige um diretório e lista nomes sem linhas.
  - `fetch_body` dá `line` e `total_lines`, isto é, o intervalo completo, mas custa uma chamada
    por símbolo.
  - Decisão (dentro de D-061): na Fase 4, as unidades são chunks ligados à linha do item. Só o
    corpo que o broker já busca (o símbolo central) usa o intervalo de `fetch_body`. Nenhum
    verbo entra na allowlist.
- **S4.0b:** preparado, não executado. `examples/jev_record.rs` imprime os dois requests de um
  corpus sintético, inventado para isso e sem ler o workspace, para que o `curl` os envie. Assim
  o Sprint 0 não põe crate de rede no build. Falta a credencial
  `RIPWIRE_BROKER_JEV_API_KEY`, que não está no ambiente.
- Suíte: 131 verdes, 1 ignorado; clippy e fmt limpos.

## D-067 — Gravação live e ponto de parada 0

- **S4.0b.** Com a credencial em `~/.config/ripwire-broker/jev.key` (`0600`) e a autorização
  do usuário, os dois requests de `examples/jev_record.rs` foram enviados por `curl` a
  `https://api.typesafe.ai/v1/systemone`, com HTTPS obrigatório e sem redirect. A chave foi
  lida do arquivo no próprio comando e nunca impressa.
- **Contrato confirmado** (v0.1 §10):
  - `200`, `Content-Type: application/json`, HTTP/2;
  - a resposta é `{model, answers: {qN: {type: "noul", noul: p}}, usage: {input_tokens,
    output_tokens}}`, com uma resposta por pergunta e os mesmos ids;
  - latência de 300–350 ms para 2–3 perguntas;
  - o header `x-typesafe-request-id` existe, mas não é gravado.
- **`prompts/v1` validado.** Uma pergunta referencia seu item por id (`item i0`, `code block
  i1`) dentro de `state.items = [{id, path, text}]`, e o modelo discrimina:
  - admissão: `auth.py` 0,81, o teste 0,83 e um CSV sem relação 0,03;
  - seleção: `validate_token` 0,81 e `login` 0,64.
  O rascunho de D-062 fica como texto definitivo da `v1`, e o golden deixa de ser provisório.
- **Fixture** `tests/fixtures/jev/live_v1.json`: só digest sha256 e tamanho de cada request,
  ids das perguntas, status, content type, latência e a resposta (probabilidades e uso). Não
  tem fonte, query, credencial nem id do provider.
- O corpus sintético saiu do exemplo para `tests/common/jev_corpus.rs`, compartilhado com o
  teste `the_live_recording_still_matches_prompts_v1`. Esse teste recalcula os digests; se
  `prompts/v1` mudar, ele pede uma nova gravação.
- Não registrado ainda: as formas de erro do provider (`401`, `429`, `5xx`). O S4.11 usa o
  servidor fixture com as formas da v0.1; o teste live S5.14 confere.
- **Ponto de parada 0:** Sprint 0 concluído (S4.0a–S4.0d). D-061 e D-062 confirmados pela
  evidência. Suíte: 132 verdes, 1 ignorado; clippy e fmt limpos.

## D-068 — Configuração, credencial e garantia offline

Fatias S4.1 a S4.6 do plano, no branch `fase-4-online`.

- **S4.1.** `cli::OnlineArgs` chega em `ServeArgs.online`. Os padrões são os de D-059 a D-063:
  `typesafe`, `jev-1.13.0`, 4 em voo, 24 requests, 15.000 ms por tentativa, 16 candidatos e
  prazo de 8.000 ms.
  - Viram erro de uso: uma opção `--jev-*` sem `--online`, provider diferente de `typesafe`,
    zero em teto, e qualquer tentativa de passar a chave pela linha de comando. Nenhum erro
    ecoa valores.
  - `hook`, `prompt` e `doctor` recusam `--online` com mensagem própria (D-064).
- **S4.2.** Um binário sem a feature recusa `--online` com código 2 antes de consultar o
  ripwire e de publicar o MCP, e explica como recompilar. Até aqui, o servidor subia offline em
  silêncio, o que violava a invariante 3 do §23.1.
- **S4.3 e S4.4.** A feature `online` traz `secrecy` como dependência opcional.
  - `online::credential::Credential` só lê `RIPWIRE_BROKER_JEV_API_KEY`. Tira o whitespace
    externo, recusa whitespace interno e conta vazio como ausente.
  - O `Debug` é redigido; não há `Serialize` nem `Display`.
  - Sem credencial válida, o `serve --online` falha com código 2 antes de publicar o MCP
    (CA-ONLINE-02).
  - Transitório: com credencial válida, o build `online` ainda **recusa** `--online`, porque o
    adaptador só é ligado em S4.20–S4.31. Assim nenhum commit intermediário roda offline
    fingindo estar online.
- **S4.5.** `the_build_has_no_network_stack` agora lê o grafo resolvido do build padrão
  (`cargo tree -e normal --offline`) em vez do `Cargo.lock`, como D-059 previa. A lista
  proibida ganhou `h2` e `secrecy`.
  - Desvio do plano: a outra metade do S4.5, `without_online_the_classifier_is_never_called`,
    depende da `trait Classifier` e do `FakeClassifier`. Ela vai para S4.21, junto com o
    teste-guarda das outras duas tools.
- **S4.6.** O texto de consentimento do §23.6 foi para o `USAGE` já no S4.1. O teste nasceu
  verde e guarda o texto literal.
- **CI.** O workflow do GitHub Actions também compila e testa com `--features online`.
- Suítes: 137 verdes no build padrão e 138 com `online`, 1 ignorado em cada; clippy e fmt
  limpos nas duas.

## D-069 — Protocolo, validação e cliente HTTP

Fatias S4.7 a S4.11 do plano.

- **S4.7.** Já estava coberto pelos testes do S4.0c: ordem `q0..qn` além de dez perguntas, tipo
  `noul`, guidance literal e golden. Nenhum teste novo. A parte do wire veio em S4.11.
- **S4.8.** `online::response::parse_answers` devolve uma probabilidade por pergunta, na ordem
  do request e casada por id, não por posição (CA-ONLINE-10).
  - Viram desconhecido (`None`) uma pergunta sem resposta, tipo diferente de `noul`, valor
    ausente, que não seja número, negativo ou maior que 1. Os valores 0 e 1 são válidos.
  - Rejeitam a resposta inteira: JSON inválido (inclusive `NaN`, que não é JSON), falta de
    `model` ou `answers`, modelo diferente do pinado e resposta a pergunta não feita. Neste
    último caso a correspondência por id está quebrada.
- **S4.9.** `online::decision` aplica thresholds estritos: admissão `> 0,25`, seleção `> 0,50`,
  lead em `(0,25; 0,50]` (CA-ONLINE-06). Um arquivo fica com o maior score entre os fragmentos.
  - Interpretação: se algum fragmento ficou sem avaliação e o melhor conhecido não passa, o
    arquivo é `Unknown`, não `Rejected`, porque o fragmento faltante pode conter a evidência.
- **S4.10.** `online::request::batches` mantém a ordem e fecha o lote antes de 128 perguntas
  ou 38.000 bytes. Lotes de evidência têm até 8 unidades e ~14 KiB; uma unidade sozinha pode
  passar dos 14 KiB, desde que caiba em 38.000. O que não cabe nem sozinho volta à parte, para
  a limitação `request_too_large`.
  - O tamanho é calculado de forma incremental e exata (`request_bytes`), e um teste o confere
    contra o JSON real. A primeira versão reserializava o lote a cada item e era quadrática, o
    que ameaçava a meta de p95 < 75 ms.
- **S4.11.** `online::classifier::Classifier` é a trait interna do provider e compila no build
  padrão. `ClassifyError` só carrega categoria e status HTTP.
  - Mapeamento: `401`/`403` → `auth`; `408` e timeout → `timeout`; `429` → `rate_limited`,
    com `Retry-After` bruto limitado a 64 caracteres; `5xx` → `server`; demais status e
    redirects → `rejected`; body malformado ou `Content-Type` diferente de JSON →
    `invalid_response`; body acima de 256 KiB → `response_too_large`; falha de conexão →
    `network`.
  - `online::jev::JevClient`, só com a feature: `reqwest` 0.12 com `rustls-tls` (raízes webpki,
    ring, sem compilar C) e `http2`. Um cliente por processo, HTTPS obrigatório, sem redirect,
    sem proxy, timeout por tentativa, header de autorização marcado como sensível e nenhuma
    retentativa própria.
  - `JevClient::loopback` (`#[doc(hidden)]`) aceita só `http://127.0.0.1` e existe para os
    testes; nenhuma opção da CLI chega a ele.
  - O servidor fixture do seam 4 é um HTTP/1.1 mínimo sobre `TcpListener`, sem crate de
    servidor. Os 6 testes cobrem body exato com bearer em `/v1/systemone`, os status da v0.1
    §22, redirect recusado sem contatar o destino, ausência de retry, timeout, conexão fechada
    e endpoint allowlisted. Nenhum erro mostra a credencial nem o texto remoto.
- **D-059 confirmado:** com o `reqwest` no `Cargo.lock`, o teste antigo de CA-10 falharia. O
  teste sobre o grafo resolvido continua verde no build padrão.
- Suítes: 146 verdes no build padrão e 153 com `online`, 1 ignorado; clippy e fmt limpos nas
  duas.

## D-070 — Leitura do workspace e ponto de parada 1

Fatias S4.12 a S4.14 do plano.

- **S4.12.** `online::reader::WorkspaceReader::snapshot` é o único caminho entre o workspace e o
  classificador. Checa nesta ordem e devolve o motivo sem path nem conteúdo:
  1. absoluto ou com `..` → `outside`;
  2. nome sensível → `sensitive_name`. Vem antes de "oculto" para o `.env` ser classificado
     como sensível. A lista cobre `.env*`, `.netrc`, `.npmrc`, `.pypirc`, `.pgpass`, chaves SSH,
     `credentials*`, `secrets.*`, além de `*.pem`, `*.key`, `*.p12`, `*.pfx`, `*.jks`,
     `*.keystore`, `*.kdbx` e `*.gpg`;
  3. componente oculto (inclui `.git`) → `hidden`;
  4. diretório de dependência ou build (`node_modules`, `target`, `vendor`, `dist`, `build`,
     `__pycache__`, `bower_components`, `venv`) → `dependency_or_build`;
  5. qualquer symlink abaixo da raiz → `symlink`, nunca seguido;
  6. diretório, FIFO, socket ou device → `not_regular`, detectado pelos metadados sem abrir o
     arquivo, o que evita travar num FIFO;
  7. ignorado por `.gitignore`, `.ignore` ou os excludes do git → `ignored`;
  8. NUL nos primeiros 8.000 bytes → `binary`; UTF-8 inválido → `not_utf8`; marcador
     `-----BEGIN … PRIVATE KEY-----` → `private_key`.
  - O ignore usa a crate `ignore` (mesma semântica do git, sem rede). É conferido componente a
    componente, porque um diretório ignorado precisa esconder também o que está dentro dele.
    Como no git, os excludes globais do usuário também valem; isso só exclui mais.
  - Acréscimo ao plano: arquivos acima de 8 MiB nem são lidos (`too_large`). Antes disso,
    hashear um arquivo gigante seria o único trabalho sem limite do leitor.
- **S4.13.** `Snapshot { path relativo, content_hash "sha256:…", texto }`. O preview tem no
  máximo 16 KiB e termina numa quebra de linha, ou numa fronteira de caractere se não houver
  quebra. `is_fresh` relê o arquivo pela mesma política e compara o hash; a revalidação da
  Fase 5 (S5.1) vai usá-lo.
- **S4.14.** `units(snapshot, linhas_do_ripwire)`:
  - uma unidade nova começa em cada linha de símbolo do Ripwire e fica ligada a ele
    (`symbol_line`);
  - fora disso, a unidade fecha ao chegar a ~3 KiB de linhas inteiras;
  - nenhuma passa de 24 KiB, e uma linha maior que isso é cortada em pedaços;
  - arquivo acima de 1 MiB não tem unidades (só localização), mas mantém o preview para a
    admissão;
  - as linhas são one-based e inclusivas por fora, e os bytes half-open por dentro (§23.2).
- **Ponto de parada 1:** o build padrão tem 152 verdes e o `online` 159, 1 ignorado em cada.
  Clippy e fmt limpos nas duas configurações.
  - A crate `ignore` trouxe só dependências locais (`globset`, `walkdir`, `crossbeam`,
    `regex-automata`, `bstr`), e a guarda de CA-10 continua verde.

## D-071 — Scheduler mínimo

Fatias S4.15 a S4.19 do plano, sem retry nem cooldown (Fase 5).

- `online::scheduler::Scheduler::run` recebe jobs de uma fila `mpsc` limitada
  (`SchedulerConfig.queue`), cada um com o id do produtor. Cada request vira uma task num
  `JoinSet` que pertence ao scheduler. O `Report` traz os resultados na ordem de término, os
  jobs admitidos e não respondidos (`unfinished`), os requests enviados e o motivo da parada.
- **Teto em voo.** No máximo `max_in_flight` tasks vivas. A contagem é feita pelas tasks do
  próprio `JoinSet`, não por um `Semaphore`: o limite é o mesmo e fica determinístico. Na
  Fase 5, a espera de cooldown acontece no laço do scheduler, fora das tasks, por isso nenhuma
  vaga fica ocupada só esperando (v0.1 §11.8).
- **Backpressure.** Com o provider lento, o produtor fica parado no `send` da fila cheia, e só
  L requests começam (CA-ONLINE-05).
- **Associação por id.** Respostas que terminam fora de ordem continuam ligadas ao job certo.
- **Auth.** Um `401`/`403` aborta as irmãs em voo (o drop da future cancela o request HTTP),
  nenhum request novo começa, e a fila é fechada, o que faz o produtor parar.
- **Limite de requests.** No 25º job, com limite 24, a admissão para, a fila é fechada, e o
  que estava na fila entra em `unfinished`. `Report::incomplete()` fica verdadeiro.
- **Cancelamento.** Um `CancellationToken` aborta as tasks em voo e fecha a fila. O
  cancelamento vindo do MCP e o aborto do request HTTP real são o S5.4.
- **Achado:** a primeira versão travou. O ramo de cancelamento do `select!` nunca fica
  inativo, então o `else => break` nunca disparava quando o trabalho acabava. A saída agora é
  explícita no topo do laço (sem admissão e sem tasks).
- **Correção de teste:** o teste de limite usava 30 jobs, e com uma fila de 8 todos cabiam
  antes do fechamento. Passou a usar 100 e a conferir que todo job admitido foi respondido ou
  reportado.
- Dublê `tests/common/classifier.rs`: responde por id de item, pode falhar, atrasar ou segurar
  requests, e conta chamadas, concorrência e requests abortados. Uma falha roteirizada
  responde sem esperar o gate.
- Dependências: `tokio-util` 0.7 no build padrão (`CancellationToken`, sem rede) e a feature
  `test-util` do tokio só para testes (relógio pausado).
- Os testes do scheduler rodaram 30 vezes seguidas sem falha. Suítes: 158 verdes no build
  padrão e 165 com `online`, 1 ignorado; clippy e fmt limpos nas duas.

## D-072 — Composição em `context_for_task` e ponto de parada 2

Fatias S4.20 a S4.31 do plano.

- **Fiação.** `BrokerConfig.online: Option<OnlineConfig>` (`None` em `BrokerConfig::new`)
  vira um `OnlineEngine` no `connect`. O passo `semantic_step` fica entre a rota e
  `finish_task`, portanto antes do budgeter, que conta os bytes de `provenance.online`.
  - O `main` monta o `JevClient` real com a credencial do ambiente, e a recusa transitória de
    D-068 saiu.
  - O status degradado (sem Ripwire) agora publica o modo online e `offline: false`. Antes
    dizia `offline: true` mesmo com `--online`.
- **S4.20/S4.21, gate por rota (D-060).** O classificador roda se a rota chamou `explore`
  (`orient`, `change` sem símbolo e fallback de símbolo inexistente). Nas outras rotas, e
  sempre em `context_after_edit` e `context_before_finish`, nenhuma chamada. Rota pulada
  traz `discovery: "skipped"` e a limitação `semantic_skipped`.
- **S4.22, coordenador.** Até 16 paths do planner passam pelo `WorkspaceReader`; os
  inelegíveis viram a limitação `semantic_not_sent` (contagem por motivo, sem path) e deixam a
  descoberta `incomplete`. A admissão usa o preview; a seleção usa as unidades dos admitidos.
  As duas etapas dividem o limite de 24 requests por chamada.
- **S4.23–S4.25, merge.** Decisões desta fatia:
  - item estrutural: mantém `source` (Ripwire) e ganha `semantic`. É a evidência do bloco que
    começa na linha do símbolo, se houver; senão, a da admissão do arquivo. O estado vale
    `admitted`, `rejected`, `selected_source`, `reading_lead` ou `excluded`. A rejeição
    aparece, não some (risco "merge esconder discordância", §23.16);
  - bloco selecionado de um símbolo do Ripwire: o item sobe para a faixa `CENTRAL`. Nada é
    rebaixado nem removido;
  - evidência sem símbolo correspondente: item `semantic_location`, com papel novo
    `Role::Semantic` (`"semantic"`, só aparece com `--online`) e `source = {verb: "jev",
    basis: "remote_classifier"}`. O estado fica em `semantic.state`; conteúdo só em
    `selected_source`; nunca vem com caller, teste ou risco;
  - `semantic.lines` traz o intervalo avaliado (one-based, inclusivo), e
    `semantic.request_digest` o sha256 do request;
  - `SemanticEvidence` fica num `Box` no `Item`, por causa do aviso de tamanho de variante do
    clippy. A serialização não muda.
- **S4.26, falha parcial.** Falhas viram `semantic_incomplete` e `discovery: "incomplete"`, e
  a resposta estrutural sai igual à offline (CA-ONLINE-15).
- **S4.27, orçamento.** Achado: o esqueleto do envelope, que nunca é cortado, já ocupa ~224
  dos 256 tokens mínimos; com `provenance.online` e as limitações online, 256 é impossível de
  garantir.
  - Decisão: num processo `--online`, `context_for_task` exige **512** tokens
    (`MIN_ONLINE_BUDGET_TOKENS`), e o schema publicado mostra esse mínimo. As outras duas
    tools e o modo offline continuam com 256.
  - Um teste confere o pior caso (todas as limitações online) em 512, e a varredura de 512 a
    4.000 nunca passa do orçamento (CA-ONLINE-14).
  - Desvio do plano: `the_package_leads_with_status_summary_and_limitations` foi retirado.
    Reordenar os campos do envelope mudaria a saída offline byte a byte (princípio 2 do
    plano). O `summary` já abre o envelope.
- **S4.28, envelope.** Sem `--online`, nenhum campo novo aparece: nem `online`, nem
  `semantic`, nem `semantic_location`, nem as limitações novas.
- **S4.29, cache.** O valor guarda também o digest do request que trouxe a resposta
  (metadado não sensível, §23.8). A chave muda com modelo, query, versão da fonte, range e
  etapa. A inspeção não encontra query, path, fonte nem credencial (CA-ONLINE-13).
- **S4.30, status.** Bloco `online` com provider, modelo, host do endpoint, tetos, requests,
  cache hits, decisões em cache e a categoria do último erro, sem conteúdo.
- **S4.31.** O broker de ponta a ponta com o `JevClient` real contra o fixture local: bearer
  em todo request, e o root absoluto nunca aparece no body. Um e2e do binário com
  `--online` confere o status e o piso de 512 no schema.
- **Medição do ponto de parada 2.** Overhead local de batching e merge, sem Ripwire e sem
  rede, em release: 16 arquivos de ~16 KiB e 24 requests por chamada, p50 7,9 ms e **p95
  8,3 ms** (meta < 75 ms). Fica no teste ignorado `overhead_of_batching_and_merge`.
- **Barra de merge da Fase 4 (§23.15): verde.** CA-10, CA-ONLINE-01 a 08, 10, 13, 14 e 15,
  com `L = 4`.
- **Pendências registradas:**
  - `--jev-max-source-bytes` e `--jev-deadline-ms` são aceitos, mas ainda não têm efeito. O
    prazo é o S5.5; o limite de fonte renderizada entra junto.
  - O teste manual num host real com `--online` depende de o usuário autorizar o envio de
    código do repositório.
  - Uma execução da suíte padrão teve uma falha que não se repetiu em outras 21 execuções,
    8 delas com as duas suítes em paralelo. O teste não foi identificado; se voltar, vira
    investigação.
- Suítes: 182 verdes no build padrão e 191 com `online`, 2 ignorados; clippy e fmt limpos nas
  duas.

## D-073 — Frescor das fontes

Fatia S5.1 do plano (RF-ONLINE-10, CA-ONLINE-11).

- **Decisão.** O §23.10 permite "replanejar uma vez **ou** marcar incompleto". Fica a
  segunda opção: sem replanejamento, a evidência afetada é descartada e a descoberta
  marcada `incomplete`. Replanejar exigiria reler, recortar e reenviar dentro do mesmo
  orçamento de requests, e o CA-ONLINE-11 só pede o descarte. Se a medição mostrar
  descartes frequentes, a opção de replanejar volta a ser avaliada.
- **Antes de cada tentativa.** `scheduler::Job` ganhou `fresh: Option<Freshness>`, uma
  checagem avaliada imediatamente antes de disparar o request. O coordenador monta a de cada
  lote com os snapshots de todos os seus itens: `WorkspaceReader::is_fresh` relê o arquivo
  pela política de elegibilidade e compara o hash. Um lote com fonte alterada não é enviado,
  não conta como request e vai para `Report::stale`. O S5.2 vai reavaliar a mesma checagem
  antes de cada retry.
- **Antes da saída.** Ao fim da descoberta, cada arquivo candidato é revalidado. A evidência
  de um arquivo alterado sai inteira de `Discovery::files`, e os fatos estruturais desse
  arquivo ficam sem anotação `semantic`.
- A limitação `semantic_incomplete` diz quantos lotes não foram enviados e quantos arquivos
  mudaram, sem paths.
- **Testes.**
  - O dublê ganhou `on_call`, que edita o arquivo enquanto o provider responde. Um teste muda
    o arquivo durante a admissão, e o lote de seleção nunca sai; outro muda durante a
    seleção, e a resposta chega mas é descartada. Um teste do scheduler cobre o job obsoleto.
  - A primeira rodada falhou por um erro no próprio dublê: a chamada do gancho não tinha
    entrado no `classify`, porque o script de edição procurava uma linha já reformatada pelo
    fmt.
  - Um teste de mutação (as duas revalidações desligadas) derrubou exatamente os dois testes
    novos.
- **Custo.** O overhead local de batching e merge subiu de p95 8,3 ms para **21,9 ms**
  (meta < 75 ms), porque cada lote relê seus arquivos e refaz a checagem de ignore por
  diretório. A leitura é síncrona dentro da task; se o custo crescer, ela vai para
  `spawn_blocking` e o resultado de ignore por diretório passa a ser guardado na chamada.
- Suítes: 185 verdes no build padrão e 194 com `online`, 2 ignorados; clippy e fmt limpos nas
  duas.

## D-074 — Retry e divisão de lotes

Fatia S5.2 do plano (v0.1 §11.9, §23.5).

- **Política, no scheduler.** O cliente continua sem retry próprio.

  | Lote | Falha transitória (timeout, 5xx, rede) | Não transitória |
  | --- | --- | --- |
  | seleção de fonte | até 2 tentativas; depois, se tiver mais de um item, divide ao meio | nem retry nem divisão |
  | admissão com vários itens | 1 tentativa; depois divide ao meio | idem |
  | lote com um item | até 2 tentativas | idem |

  - "Não transitória" inclui `409`, resposta inválida e resposta grande demais. `401`/`403`
    continuam parando tudo (D-071).
  - O `429` fica fora do retry até o S5.3, que traz o cooldown compartilhado. Repetir sem
    esperar o `Retry-After` só pioraria o rate limit.
- **Mecânica.**
  - `Job` ganhou `stage`, que decide a política e reconstrói as metades.
  - Tentativas e metades vão para uma fila interna com prioridade sobre a fila do produtor.
  - Cada tentativa conta no limite de requests e repete a checagem de frescor do S5.1; um
    retry sobre fonte alterada nunca é enviado.
  - As metades herdam o id e a checagem de frescor do lote original.
  - `JobResult` agora traz o request que de fato respondeu: uma metade tem seus próprios itens
    e ids de pergunta. O coordenador casa as respostas por ele, não mais por `requests[id]`.
  - `Report` ganhou `retries` e `splits`, que o S5.10 vai expor como `jev_retry_total` e
    `jev_split_total`.
- **Limite da busca.** Nenhuma busca é reiniciada inteira. Com falha persistente, um lote de
  admissão de 3 itens gera exatamente 8 requests: o lote (1); `[j0]` duas vezes (2);
  `[j1, j2]` uma vez (1); `[j1]` e `[j2]` duas vezes cada (4). No fim, cada item fica com uma
  falha final e resposta desconhecida.
- **Testes.** Seis testes novos no seam 3: a política por etapa, erros não transitórios, o
  limite com falha persistente, retries contando no limite de requests, retry sobre fonte
  alterada e ausência de deadlock (1 em voo, fila 1, 8 lotes de 8 que falham uma vez e se
  dividem). Os 13 testes do scheduler rodaram 30 vezes seguidas sem falha.
- Suítes: 191 verdes no build padrão e 200 com `online`, 2 ignorados; clippy e fmt limpos nas
  duas.

## D-075 — `429` e cooldown compartilhado

Fatia S5.3 do plano (v0.1 §11.8, CA-ONLINE-09).

- **`online::retry_after::parse`** é puro e não usa crate de data. Lê segundos inteiros ou a
  data HTTP no formato IMF-fixdate (`Sun, 06 Nov 1994 08:49:37 GMT`); uma data passada vale
  espera zero. Outros formatos, dia ou mês inválidos devolvem `None`. O cálculo de dias é o
  `days_from_civil` de H. Hinnant, e os testes usam o exemplo da RFC 9110 e 29/02/2024.
- **Cooldown.** Um prazo único no laço do scheduler, compartilhado por todos os lotes, que
  guarda o maior valor observado. Enquanto ele não vence, nada sai: nem retry, nem metade de
  lote, nem job novo. Como a espera acontece no laço e não nas tasks, ela não ocupa vaga de
  envio; o teste confere zero requests em voo durante a espera. O cancelamento interrompe a
  espera na hora.
- **Política.**
  - O lote que recebeu `429` ganha uma nova tentativa depois do cooldown, sem ser dividido,
    porque a culpa não é do lote.
  - Um segundo `429` do mesmo lote é final.
  - Sem `Retry-After` legível, a espera é de 1 s (`DEFAULT_COOLDOWN`). Acima de 30 s
    (`MAX_COOLDOWN`), o scheduler não espera: o lote fica com falha `rate_limited` e a
    descoberta, incompleta. Isso impede que um provider prenda a resposta ao agente; o prazo
    total entra no S5.5.
  - `Report.rate_limited` conta os `429` para a métrica `jev_rate_limit_total` do S5.10.
- **Testes.** Quatro novos no seam 3 e um no seam 2. Uma mutação que desliga o cooldown
  derruba exatamente os três testes de espera. Os 17 testes do scheduler rodaram 30 vezes
  seguidas sem falha.
- Suítes: 196 verdes no build padrão e 205 com `online`, 2 ignorados; clippy e fmt limpos nas
  duas.

## D-076 — Teste manual com `--online`

Pendência do ponto de parada 2 (D-072), autorizada pelo usuário: envio de trechos elegíveis
deste repositório ao TypeSafe.

- **Montagem.** Binário release com `--features online`, servidor MCP sobre este
  repositório com o Ripwire 0.6.4 real e a chave lida de `~/.config/ripwire-broker/jev.key`
  só para o ambiente do processo. Um cliente JSON-RPC cru no scratchpad, no formato do cliente
  dos testes. Os envelopes ficaram só no scratchpad.
- **Resultados.**

  | Chamada | Tempo | Requests | Cache hits | Descoberta | Tokens |
  | --- | --- | --- | --- | --- | --- |
  | orientação ("como o broker mantém a resposta no orçamento?") | 2,38 s | 7 | 0 | complete | 2.386/2.500 |
  | a mesma, repetida | 0,02 s | 0 | 28 | complete | 2.385/2.500 |
  | mudança ("pular a injeção do hook com prompt vazio") | 0,64 s | 4 | 0 | complete | 2.499/2.500 |
  | símbolo (`` `estimate_tokens` ``) | 0,00 s | 0 | 0 | skipped | 597/2.500 |

  - `context_after_edit` não teve `provenance.online`.
  - O status mostrou `offline: false`, 11 requests, 47 decisões em cache e nenhum erro.
  - A chave não apareceu em nenhuma saída gravada.
- **Qualidade observada.**
  - **Mudança:** o classificador selecionou exatamente `hook.rs::handle` (p = 0,74), a função
    que decide a injeção. Rejeitou ou excluiu os outros 10 itens do Ripwire, e todos
    continuaram no envelope, com a discordância visível.
  - **Orientação:** o `explore` não trouxe `src/budget.rs` entre os candidatos. Como o rescore
    só avalia o que o Ripwire já achou, o classificador selecionou trechos de `hook.rs` e
    `normalize.rs` (0,65 a 0,85), e os blocos do Ripwire ficaram como reading leads (0,44 a
    0,50). É a limitação prevista da Fase 4. O lookahead de um nível (S5.7) teria incluído
    `src/budget.rs`, vizinho em `src/`. Isso reforça que o ganho de recall depende do S5.7 e
    precisa ser medido no A/B.
  - Os trechos selecionados sem símbolo (`semantic_location`, prioridade `BODY`) ocuparam 4 dos
    8 itens mostrados em 2.500 tokens, como manda a ordem do §23.4 (fonte selecionada antes de
    caller estrutural). O A/B precisa conferir se essa ordem ajuda o agente.
- Com isso o ponto de parada 2 fica completo.

## D-077 — Cancelamento até o HTTP

Fatia S5.4 do plano (RF-ONLINE-14, CA-ONLINE-12).

- **Achado.** O caminho já existia por estrutura. No RF-14 (D-049), o `mcp.rs` descarta a
  future da tool quando chega `notifications/cancelled`. O drop então desce a cadeia:
  `context_for_task` → `OnlineEngine::discover` → `Scheduler::run` → `JoinSet`, cujo drop
  aborta todas as tasks → future do `reqwest`, cujo drop fecha a conexão. Filas, retries
  pendentes, esperas de cooldown e requests em voo terminam juntos, e a tool responde
  `cancelled`, como hoje.
- **Decisão.** Manter o cancelamento pelo drop estruturado, sem ligar o `CancellationToken` do
  scheduler ao `Notify` do RF-14, como o plano previa. Um token duplicaria o que o drop já
  garante, e o cancelamento MCP continua respondendo `cancelled` (D-063). O token do scheduler
  fica para o prazo de descoberta (S5.5), que precisa devolver o envelope com `interrupted`.
- **Regra de código.** Nada no caminho do request pode rodar em task destacada
  (`tokio::spawn` sem dono): ela sobreviveria ao drop e manteria a conexão aberta.
- **Testes.**
  - Seam 3: descartar a future do `run` derruba os 4 requests em voo, nada começa depois, e o
    produtor para.
  - Seam 4: o broker com o `JevClient` real contra um provider local que nunca responde.
    Abortar a chamada fecha todas as conexões em até 250 ms (v0.1 §20.1), e nenhum request
    novo sai depois.
  - Os dois nasceram verdes, como a análise previa. Uma mutação plausível (enviar o request
    numa task destacada) derruba o teste do seam 4, o que prova que ele guarda a regra acima.
    O teste do seam 4 rodou 10 vezes seguidas sem falha.
- Suítes: 197 verdes no build padrão e 207 com `online`, 2 ignorados; clippy e fmt limpos nas
  duas.

## D-078 — Prazo de descoberta e limite de fonte

Fatia S5.5 do plano; fecha as duas pendências de flags de D-072.

- **Prazo (`--jev-deadline-ms`, padrão 8.000).** `OnlineConfig.deadline` vira um instante
  absoluto no início da descoberta, que vale para as duas etapas.
  - Ao vencer, o `CancellationToken` do scheduler é cancelado. O `run` não é descartado: ele
    aborta os requests em voo e devolve o relatório parcial, então as respostas que já
    voltaram continuam valendo (v0.1 §11.10).
  - Se o prazo já venceu antes de uma etapa começar, ela nem envia e os lotes contam como não
    respondidos.
  - O envelope sai com o estrutural intacto, a evidência validada (inclusive a revalidação de
    frescor do S5.1), `discovery: "interrupted"` e `incomplete: true`. A limitação
    `semantic_incomplete` diz "discovery deadline of N ms reached".
  - `interrupted` tem precedência sobre `incomplete` no campo `discovery`. O cancelamento pelo
    cliente MCP continua respondendo `cancelled` (D-063, D-077).
- **Limite de fonte (`--jev-max-source-bytes`, padrão: só o orçamento de tokens).**
  `OnlineConfig.max_source_bytes` limita o total de fonte semântica **renderizada** nos itens
  `semantic_location`, não a avaliação.
  - Um bloco selecionado que passaria do limite continua `selected_source`, mas sai sem
    `content`, com o motivo no `why_included`, e a limitação `semantic_source_capped` conta
    quantos ficaram assim.
  - O conteúdo dos itens do Ripwire não é afetado.
- O `main` passa as duas flags para o `OnlineConfig`, e nenhuma opção `--jev-*` fica mais sem
  efeito.
- **Testes.** Três novos no seam 1: o prazo com relógio pausado (a admissão responde, o lote
  de seleção demoraria 10 s e o prazo é de 200 ms), um prazo não atingido e o limite de fonte.
  Uma mutação que desliga o timer do prazo derruba o teste. Os testes do núcleo online rodaram
  20 vezes seguidas sem falha.
- Suítes: 200 verdes no build padrão e 210 com `online`, 2 ignorados; clippy e fmt limpos nas
  duas.

## D-079 — Redaction de texto remoto

Fatia S5.6 do plano (PRD §23.9; v0.1 §13.3 e §17).

- **Mapeamento.** Por construção, nenhum erro carrega o corpo da resposta remota: o
  `ClassifyError` só leva categoria e status HTTP, e os erros do `reqwest` viram categorias
  (D-069). O caminho online não escreve em stderr. O único texto remoto que sobrevivia era o
  `Retry-After` bruto do `429`, visível no `Debug` do erro.
- **`online::redact::remote_text(texto, segredo, máx)`**, puro: mantém só ASCII visível e
  espaço (o que remove controles, sequências ANSI, quebras de linha e não-ASCII), troca toda
  ocorrência do segredo por `[redacted]`, apara e corta em `máx` bytes. A troca vem depois da
  filtragem, então um segredo partido por um caractere de controle também é pego.
- O `JevClient` passa o `Retry-After` por ela, com a própria credencial e o limite de 64
  bytes. Um valor redigido não é lido como espera, e o scheduler usa o padrão de 1 s (D-075).
- **Testes.**
  - Seam 2: a função sobre ANSI, BEL, CR/LF, não-ASCII, tamanho e segredo partido.
  - Seam 4: uma varredura com respostas `429` (duas), `401`, `403`, `500`, `409` e `200` com
    corpo que ecoa a chave e mensagem remota. Nenhum `Display`, `Debug` ou categoria contém a
    chave, a mensagem remota ou caracteres fora do ASCII visível.
  - Achado no próprio teste: a primeira versão pôs um BEL no header, o hyper recusou a resposta
    inteira (`network`), e o caso passou sem tocar o `Retry-After`. Com a chave ecoada em texto
    limpo, o teste falhou como devia antes da implementação.
- O status, os limites de status e os e2e já cobriam a ausência de credencial (D-072).
- Suítes: 201 verdes no build padrão e 212 com `online`, 2 ignorados; clippy e fmt limpos nas
  duas.
- **Ponto de parada 3:** CA-ONLINE-09 (D-075), 11 (D-073) e 12 (D-077) verdes.

## D-080 — Lookahead de um nível

Fatias S5.7 a S5.9 do plano (D-061).

- **Mecânica.** Depois da admissão dos paths do planner, entram os arquivos regulares que
  estão diretamente nos diretórios dos paths **admitidos**:
  - sem descer em subdiretórios e sem seguir symlinks (`WorkspaceReader::files_in`, que também
    respeita `.gitignore`);
  - em ordem de path, sem repetir candidatos, até `--jev-lookahead-max` no total (padrão 32;
    0 desliga);
  - cada um passa pela política completa do `snapshot`. Irmãos inelegíveis são pulados em
    silêncio: são exploração, não candidatos que o Ripwire nomeou, e não marcam a descoberta
    como incompleta. O teto também não marca, como o de 16 candidatos (política de custo).
  - Os admitidos seguem para a seleção, com os mesmos lotes, cache, frescor, prazo e limite de
    requests. No merge viram `semantic_location`, e o `why_included` diz "found beside a
    ripwire candidate". Nunca ganham caller, teste ou risco.
- **S5.8.** `Discovery.semantic_only` conta os arquivos do lookahead admitidos, o ganho além
  do Ripwire, e o status expõe o acumulado em `online.semantic_only_candidates`.
- **S5.9 não se aplica como escrito.** Sem Ripwire não há candidatos do planner, e portanto
  não há lookahead. A linha "Ripwire falha → preservar evidência semântica" do §23.4 pressupõe
  a fronteira remota que D-056 removeu. No lugar dela, um teste-guarda: com o Ripwire fora,
  erro estruturado `upstream_unavailable` e nenhuma chamada ao classificador (CA-07).
- **Testes.** Quatro novos no seam 1: irmãos elegíveis admitidos e selecionados, sem descer em
  subdiretórios; elegibilidade e teto (ordem de path, teto 3); ganho no status (1 com o irmão
  admitido, 0 rejeitado); e a guarda sem Ripwire. O teste de flags da CLI ganhou
  `--jev-lookahead-max`.
- **Medições.** O overhead local, em release, ficou em p95 21,8 ms, sem mudança. Suítes: 201
  verdes no build padrão e 216 com `online`, 2 ignorados; clippy e fmt limpos nas duas.
- **Teste ao vivo** (autorizado em D-076), mesma tarefa de orientação do D-076:
  - com 100.000 tokens, 55 itens; o lookahead encontrou e **selecionou `src/budget.rs`** (p =
    0,90 e 0,82), o arquivo que faltara em D-076, além de `local.rs`, `online/request.rs` e
    outros quatro admitidos sem trecho;
  - **com os padrões (2.500 tokens, 24 requests), numa chamada fria, nenhum item do lookahead
    aparece.** A admissão de até 16 + 32 arquivos, com previews de 16 KiB (2 por request),
    consome sozinha os 24 requests. Com 8.000 tokens, a descoberta bateu no limite e saiu
    `incomplete`. O `budget.rs` só apareceu quando o cache das chamadas anteriores liberou
    requests para a seleção;
  - `semantic_only_candidates` chegou a 28 em duas chamadas, e a chave não apareceu em nenhuma
    saída.
- **Decisão pendente com o usuário: equilibrar o lookahead dentro dos 24 requests.** As opções
  estão na resposta desta sessão; nenhuma foi aplicada.
- **Falha intermitente, 2ª ocorrência.** Um teste do build padrão falhou uma vez, de novo na
  primeira execução depois de uma recompilação (a 1ª foi em D-072). Não reproduziu em 46
  execuções, 3 delas sob carga (compilação release e a suíte `online` em paralelo). O nome do
  teste não foi capturado. Próximo passo: rodar o CI com `--no-fail-fast` e guardar a saída.

## D-081 — Equilíbrio do lookahead

Decisão pendente de D-080. O usuário escolheu a opção recomendada: **preview menor no
lookahead e seleção pela probabilidade de admissão**. O limite de 24 requests e o teto de 32
vizinhos continuam.

- **Preview do lookahead: 4 KiB** (`LOOKAHEAD_PREVIEW_BYTES`, `Snapshot::preview_at`). Cabem
  ~8 arquivos por request, em vez de 2, e 32 vizinhos custam ~4 requests de admissão em vez
  de 16. Os paths do planner mantêm os 16 KiB da norma v0.1 §6.3. Como a chave do cache inclui
  o range do preview, as duas formas nunca se confundem.
- **Seleção pela probabilidade de admissão.** As unidades dos arquivos admitidos são enviadas
  do arquivo mais provável para o menos provável; empates mantêm a ordem do Ripwire. Com o
  limite apertado, quem perde é o menos provável.
- **Ordem dos `semantic_location` pela probabilidade**, dentro da própria faixa. No teste
  frio anterior, o `src/budget.rs` (0,88) ficava atrás de trechos do planner com 0,60, só
  porque vinha depois na lista de arquivos, e com 2.500 tokens era cortado. Agora os itens
  só-semânticos se ordenam entre si pela probabilidade. Os itens do Ripwire não mudam de lugar
  e os scores não se misturam com o ranking dele (§23.4). É a mesma regra da opção escolhida,
  aplicada à renderização.
- **Testes.** Quatro novos: o preview de 4 KiB no seam 2; no seam 1, a admissão com preview
  curto só no lookahead, a seleção começando pelo arquivo mais provável e a ordem dos
  `semantic_location` com os itens do Ripwire intactos.
- **Ao vivo, a frio, com os padrões** (mesma tarefa de D-076 e D-080, processo novo): 19
  requests (antes 24, no limite), descoberta `complete`, 2.394 de 2.500 tokens, e **o
  `src/budget.rs` aparece** como o primeiro trecho semântico (p = 0,89), junto com
  `online/request.rs` (0,85, também do lookahead).
- Suítes: 209 verdes no build padrão e 220 com `online`, 2 ignorados; clippy e fmt limpos nas
  duas.
- **Falha intermitente, 3ª ocorrência**, agora na suíte `online`, de novo na primeira execução
  depois de uma recompilação. Não reproduziu em 8 execuções seguidas.
  - Suspeito: `a_hung_upstream_times_out_and_is_restarted` (da Fase 0/1). O timeout global de
    500 ms vale também para a segunda chamada, ao Ripwire real recém-reiniciado.
  - Não se confirmou em 15 execuções sob carga de 24 processos em 12 CPUs.
  - Mudança de procedimento: toda verificação passa a guardar a saída completa no
    scratchpad, para registrar o nome do teste na próxima ocorrência.

## D-082 — Métricas e etapas online

Fatias S5.10 e S5.11 do plano (PRD §23.11).

- **Métricas.** `status.online.metrics` traz as 15 métricas do §23.11, com os mesmos nomes.
  - Por request, medidas pelo `online::metrics::Metered`, que embrulha o classificador
    configurado; o scheduler só vê o embrulho:
    - `jev_requests_total` e `jev_questions_total`;
    - `jev_in_flight`, um medidor que também desce quando o request é abortado;
    - `jev_batch_items` e `jev_request_bytes`, cada um como `{total, max}`;
    - `jev_latency_ms` com p50/p95/p99 nas últimas 256 latências.
  - `jev_response_bytes` vem do próprio `JevClient`, que conta o corpo lido; a trait
    `Classifier` ganhou `response_bytes()`, que vale zero por padrão.
  - Por descoberta, vindas do relatório do scheduler e do coordenador:
    `jev_cache_hits_total`, `jev_rate_limit_total`, `jev_retry_total`, `jev_split_total`,
    `semantic_candidates_total` (arquivos perguntados, do planner e do lookahead),
    `semantic_selected_ranges_total` e `semantic_only_candidates_total`.
  - `online_context_tokens_estimated` mede o envelope final: bytes dos itens
    `semantic_location` e das anotações `semantic` que chegaram ao agente, divididos por 4
    como no orçamento.
  - Os campos já existentes do bloco `status.online` continuam, por compatibilidade.
- **Etapas (spans).** Cada chamada de um processo `--online` ganha `stages` no seu registro de
  `recent_requests`, com nome, duração e número de requests. Aparecem na ordem em que terminam:
  `semantic.navigation.batch` (admissão, com lookahead), `semantic.selection.batch`,
  `semantic.discovery` (a descoberta inteira), `context.merge` e `context.budget`.
  - O registro compartilha o `request_id` de `provenance.request_id` e nunca traz query, path
    ou código.
  - Processos offline não têm o campo.
  - Decisão do plano mantida: nada do crate `tracing`. As etapas são registros do status,
    como as chamadas upstream.
- **Testes.** Quatro novos no seam 1: todas as métricas conferidas contra o que o dublê
  recebeu, sem path nem query; retry, split e `429` contados; as etapas sob o `request_id`;
  nenhuma etapa no offline. O e2e com o cliente real passou a conferir `jev_response_bytes`.
- Overhead local, em release: p95 21,5 ms, sem mudança. Suítes: 213 verdes no build padrão e
  224 com `online`, 2 ignorados; clippy e fmt limpos nas duas.

## D-083 — `doctor --jev-probe`

Fatia S5.12 do plano (§23.6, D-064).

- **`doctor::jev_probe(&dyn Classifier)`**, no build padrão, envia **uma** pergunta de
  `file_admission` pelo `prompts/v1`, com conteúdo inventado e embutido no binário
  (`PROBE_PATH = probe/example.py`, uma função `add`). Ela não recebe o workspace, então não
  tem como ler nada dele.
  - A checagem `jev_probe` traz modelo, latência e probabilidade quando dá certo.
  - Na falha, só a categoria e o status do erro (D-069, D-079).
- **CLI.** `doctor --jev-probe [--jev-model M]`; `--jev-model` sem `--jev-probe` é erro de uso.
  Com a feature `online`, o probe monta o `JevClient` com a credencial do ambiente, o endpoint
  allowlisted e o modelo pinado por padrão. Sem a feature, a checagem falha e diz como
  recompilar. Sem `--jev-probe`, o `doctor` não cria cliente HTTP.
- **Testes.**
  - Seam 1: um único request, conteúdo sintético, guidance do `prompts/v1` e nenhum path do
    workspace; a falha mostra só a categoria.
  - Seam 4: exatamente um request no fio.
  - Seam 5: flags; sem o probe, nenhuma checagem `jev_probe`; sem a feature, falha clara.
- **Ao vivo (autorizado em D-076):** `jev-1.13.0` respondeu à pergunta sintética em 304 ms
  (p = 0,77), com as outras 8 checagens `ok` e a chave ausente da saída. Sem a credencial, a
  checagem falha com a mensagem que nomeia a variável.
  - Detalhe menor: essa mensagem é a mesma do `serve` e começa com "--online needs...". No
    `doctor` ela continua clara, mas pode ganhar um texto próprio no S5.13.
- Suítes: 218 verdes no build padrão e 229 com `online`, 2 ignorados; clippy e fmt limpos nas
  duas.

## D-084 — `install --online`

Fatia S5.13 do plano (§23.6, D-064).

- **Claude Code.** No `.mcp.json`, o servidor ganha `--online` nos `args` e
  `"env": {"RIPWIRE_BROKER_JEV_API_KEY": "${RIPWIRE_BROKER_JEV_API_KEY}"}`. É uma referência
  que o Claude Code expande do próprio ambiente ao subir o servidor; o valor nunca é gravado.
- **Codex.** O trecho de `config.toml` continua só impresso (D-033) e ganha `"--online"` nos
  `args` e `env_vars = ["RIPWIRE_BROKER_JEV_API_KEY"]`, que repassa a variável pelo nome.
  - Achado: `codex mcp add --env` só aceita `KEY=VALUE` literal, o que gravaria a chave. O
    campo `env_vars` foi achado nos tipos do binário do Codex 0.157 (`RawMcpServerConfig`).
  - Validado com o próprio Codex: com o trecho num `CODEX_HOME` temporário, `codex mcp list`
    e `codex mcp get` leem a configuração e mostram `RIPWIRE_BROKER_JEV_API_KEY=*****`.
- **Hooks continuam offline** (D-064): os comandos de hook nunca recebem `--online`.
- O texto de consentimento do §23.6 sai com todo `install --online`. Ele lembra também que a
  chave vem do ambiente do host, que o binário precisa da feature `online` e que
  `doctor --jev-probe` confere a instalação.
- Reinstalar sem `--online` desliga o modo: a entrada do servidor é substituída e perde a flag
  e o `env`.
- O `install` nunca lê a variável da chave. O teste roda o binário com a chave no ambiente e
  confere que ela não aparece nem na saída nem nos arquivos gravados.
- **Mensagem da credencial ausente** (D-083): agora diz "RIPWIRE_BROKER_JEV_API_KEY is not set
  in the environment (--online and --jev-probe need it)", o que serve ao `serve` e ao `doctor`.
- **Teste.** Um e2e do binário no seam 5 cobre dry-run, `--write` com hooks, Codex, ausência
  da chave em tudo e reinstalação sem `--online`.
- Suítes: 219 verdes no build padrão e 230 com `online`, 2 ignorados; clippy e fmt limpos nas
  duas.

## D-085 — Testes live

Fatia S5.14 do plano (§23.14).

- `tests/online_live.rs` só compila com a feature `online`, e seus testes são `#[ignore]`: a
  suíte padrão continua offline (CA-10). Para rodar:
  `RIPWIRE_BROKER_JEV_API_KEY=... cargo test --features online --test online_live -- --ignored`.
  Sem a chave, cada teste avisa e sai.
- Só envia conteúdo inventado (o corpus do S4.0b e o `common::sample_repo`) e só imprime
  digests, probabilidades e tempos.
  - `a_real_provider_classifies_the_synthetic_corpus`: respostas válidas, uma por pergunta; o
    modelo admite `auth.py` e o teste e rejeita o CSV sem relação; `validate_token` é selecionado;
    o cliente conta os bytes recebidos.
  - `a_real_provider_enriches_a_synthetic_repository`: o caminho completo, com broker, Ripwire
    real e `JevClient`. A descoberta sai `complete`, algum item tem evidência `semantic` e o
    orçamento é respeitado.
- **Rodada ao vivo** (autorizada em D-076): os dois verdes em 1,1 s.
  - O digest do request de admissão (`d7d3e4…`) é idêntico ao gravado no S4.0b: o
    `prompts/v1` não mudou.
  - As probabilidades variaram pouco em relação à gravação (0,79 contra 0,81; 0,65 contra
    0,64). O provider não é determinístico, e por isso os testes live conferem decisões
    (admitido, rejeitado, selecionado), não valores exatos.
  - O caminho completo levou 620 ms com 2 requests.
- Suítes: 219 verdes no build padrão (2 ignorados) e 230 com `online` (4 ignorados); clippy e
  fmt limpos nas duas.

## D-086 — Documentação e ponto de parada 4

Seção §5.4 do plano.

- **README.**
  - Nova seção "Online mode (optional)": como compilar e instalar, o texto de consentimento, o
    que sai da máquina e o que nunca sai, o limite da proteção (a filtragem não garante
    reconhecer todo segredo), quando o classificador roda, os campos que o envelope ganha, os
    tetos e as flags, o status, e o aviso de modo experimental até o A/B.
  - "Secrets" deixou de ser futuro: a chave vem só de `RIPWIRE_BROKER_JEV_API_KEY`.
  - Também mudaram: comandos (`doctor --jev-probe`, `install --online`), requisitos, piso de
    512 tokens e testes (`--features online` e os live).
- **Skill e `AGENTS.md`.** Como ler `semantic`, `semantic_location` e `discovery`:
  probabilidade não é fato, um item do Ripwire `rejected` continua sendo um fato, e uma
  descoberta `incomplete` ou `interrupted` não prova ausência.
- **PRD.** Estado das Fases 4 e 5 no §19 e no §23; a forma real do envelope (§9.1) e do status
  (§9.4); as flags novas no §23.6; e, no fim do §23.17, uma tabela com a resolução e a decisão
  de cada lacuna.
- **Ponto de parada 4.** Todas as fatias de código das Fases 4 e 5 estão feitas, com a barra
  de merge da Fase 4 verde e CA-ONLINE-01 a 15 cobertos. Falta o corpus A/B e a barra de
  produto (§5.3 do plano, §23.15), que dependem de o usuário escolher três repositórios e
  aceitar o custo remoto. Até lá, `--online` é experimental.
- **Falha intermitente identificada e corrigida** (D-072, D-080, D-081). A saída guardada da
  verificação final registrou o nome: `a_hung_model_is_killed_at_the_hard_limit`, em
  `tests/summarizer.rs`, um teste da Fase 3. O suspeito de D-081 estava errado.
  - Causa: o teste roda um script travado com limite de 300 ms, e a primeira linha do script
    grava o próprio PID. Numa primeira execução depois de uma recompilação, com a máquina
    carregada, o shell às vezes era morto antes dessa linha, e a leitura do arquivo de PID
    falhava.
  - O comportamento testado estava certo: o processo tinha sido morto no limite. A corrida
    era do teste.
  - Correção só no teste: o limite passou para 2 s. A checagem de término em menos de 5 s
    continua. Rodou 20 vezes sem falha, 10 delas sob carga de 24 processos em 12 CPUs.

## D-087 — PR das Fases 4 e 5

- O branch `fase-4-online` foi publicado no `CeciApp/ripwire-broker`, e o
  [PR #1](https://github.com/CeciApp/ripwire-broker/pull/1) foi aberto para o `master`. São 18
  commits, do plano (D-058) à documentação (D-086), e 49 arquivos.
- Antes da publicação, o diff inteiro foi varrido atrás da chave do provider: nenhuma
  ocorrência. O `master` local estava igual ao `origin/master`.
- O PR descreve o que revisar com atenção: o teste de CA-10 sobre o grafo resolvido (D-059), o
  piso de 512 tokens (D-072), a sintonia do lookahead (D-081) e a correção do teste
  intermitente (D-086). O item em aberto é o corpus A/B com a barra de produto (§23.15).

## D-088 — CI, revisão `/tdd` e correções

- **CI do PR #1.** A 1ª execução falhou em `the_command_summarizer_feeds_stdin_and_reads_stdout`
  com `Text file busy` (ETXTBSY). A 2ª, no commit seguinte, passou nas duas configurações.
  - Causa: corrida do Linux, anterior a este PR. Um teste grava um script executável enquanto
    outra thread do mesmo processo faz `fork`; o filho herda o descritor de escrita até o seu
    `exec`, e executar o script nesse intervalo falha.
  - Reproduzida num container `rust:1.98.1` com 2 CPUs: 2 falhas em 300 execuções. No macOS
    não acontece.
- **Merge.** O `gh pr merge` foi bloqueado pelo classificador de permissões do modo automático
  ("Merge Without Review"). Não houve tentativa de contornar, e a decisão ficou com o usuário,
  que pediu para corrigir os achados da revisão no próprio PR.
- **Revisão `/tdd`**, feita por um agente sobre os testes do PR, com os critérios da skill:
  testes em seams públicos acordados, sem acoplamento à implementação, sem tautologia, com
  asserções fortes e sem corridas. Os achados foram verificados no código antes de cada
  correção.

| # | Achado | Tratamento |
| --- | --- | --- |
| 1 | O teste de CA-ONLINE-13 não podia falhar: a chave do cache nem recebe path ou fonte | Substituído por um teste no seam 1 que enche o cache com uma chamada real e o inspeciona por `Broker::inspect_semantic_cache()` (a "inspeção" do CA). Uma mutação que grava a query no cache o derruba |
| 2 | O dublê roteirizava falhas por ids internos (`f0`, `u0`, `p0`) e o layout dos lotes | O `FakeClassifier` ganhou gatilhos por etapa e por path; os ids ficaram só para o scheduler, cujos requests o teste monta. O teste de métricas passou a depender só do que o dublê devolveu |
| 3 | CA-ONLINE-01 só era checado no grafo do build padrão | Novo e2e no build `online`: chave no ambiente, sem `--online`; as três tools respondem sem `provenance.online`, e o status diz `offline: true` |
| 4 | Resposta desconhecida sem teste no broker | **Defeito de produto confirmado**: uma pergunta sem probabilidade válida, dentro de uma resposta HTTP válida, não marcava a descoberta como `incomplete`, e a ausência podia ser lida como irrelevância (§23.2). Agora conta em `unknown_answers`, torna a descoberta incompleta e aparece na limitação. Teste vermelho antes da correção |
| 5 | O "informa omissões" do CA-ONLINE-14 podia nunca rodar | A varredura exige que ao menos um orçamento trunque e confere `next_step` |
| 6 | O fixture HTTP/1.1 fecha a conexão a cada request | Novo fixture com keep-alive prova o reuso de uma conexão do pool. A lacuna do cancelamento sob HTTP/2 (reset de stream) ficou documentada no cabeçalho do arquivo |
| 7 | O teste do endpoint só lia um getter | Passou a fixar a assinatura do único construtor público: um parâmetro de URL quebraria a compilação do teste |
| 8 | O teste de cancelamento HTTP dependia de 250 ms reais e tirava a foto antes do `abort()` | Foto depois do `abort()` e prazo de 2 s. Os 250 ms da v0.1 continuam provados no seam 3, com tempo controlado |
| 9 | A métrica de bytes enviados era conferida pela mesma fórmula da produção | No seam 1, limites independentes; o valor exato passou para o seam 4, contra os bytes que o fixture recebeu |
| 10 | Nomes que prometiam mais do que o teste verificava | O teste de inelegíveis confere `incomplete`; o do `doctor` foi renomeado para `doctor_has_no_probe_check_unless_asked`; o do drop agora enfileira de fato um retry, que nunca sai |
| 11 | O teste de cancelamento no cooldown dependia da ordem do `JoinSet` | `j1` responde depois do `429` de `j0`; a contagem no cancelamento não muda nem depois do cooldown. 20 repetições verdes |
| 12 | Os testes live passavam sem a chave | Falham sem a chave (ou sem ripwire) quando pedidos com `--ignored` |
| 13 | Um teste de `install --online` cobria cinco comportamentos | Dividido em seis testes, um por comportamento |
| 14 | Linha morta `let _ = SystemTime::now();` | Removida |
| 15 | `cargo tree --offline` poderia falhar num runner limpo (incerto) | Verificado: passou nas duas execuções do CI, num runner limpo, antes de o `reqwest` ser baixado. Sem mudança |
| 16 | ETXTBSY | Correção nos sete lugares que gravam e executam scripts: `common::write_executable` grava por um `sh` filho, e o processo de teste nunca segura o descritor de escrita. Trocar o nome do arquivo, como o relatório sugeria, não resolveria, porque o descritor herdado aponta para o mesmo inode |
| 17 | O teste do probe comparava com as constantes de produção | Compara com literais |
| — | Fidelidade do dublê | O dublê entra em pânico se uma regra devolver probabilidade fora de [0, 1] ou se o prompt não for de nenhuma etapa do `prompts/v1` |

- Suítes: 225 verdes no build padrão (2 ignorados) e 238 com `online` (4 ignorados); clippy e
  fmt limpos nas duas. Os testes live passaram com a chave e falharam sem ela.
- **CI** no commit das correções (`3aaf8ed`): verde nas duas configurações.
- **Validação do ETXTBSY** no mesmo container (`rust:1.98.1`, 2 CPUs, 16 threads de teste,
  300 execuções de `tests/summarizer.rs`): 0 ETXTBSY e 0 outras falhas, contra 2 em 300 antes.
  - Ressalva estatística: com uma taxa-base de ~0,7%, zerar em 300 execuções aconteceria por
    acaso em ~13% das vezes mesmo sem correção. O número é coerente com a correção, mas o
    argumento principal é o mecanismo: o processo de teste nunca mais segura o descritor de
    escrita.

## D-089 — Revisão de segurança

- `/security-review` sobre o branch `fase-4-online` contra o `master`, pedido pelo usuário.
  Foram duas etapas: um agente identificou candidatos, e a filtragem de falsos positivos
  descartaria os abaixo de 8/10 de confiança. **Nenhum candidato passou do limiar de 80%**,
  então não houve o que filtrar.
- **Caminhos verificados e por que são seguros:**
  - **Path traversal e raiz absoluta:** `relative_parts` só aceita componentes normais, e a
    raiz é canonicalizada.
  - **Symlinks:** recusados em todo componente, e o lookahead não os segue.
  - **`.gitignore`/`.ignore`:** conferidos por componente, com nome exato.
  - **Ocultos, credenciais e chaves privadas:** recusados; um marcador de chave privada recusa
    o arquivo inteiro.
  - **Entrada do agente:** só o texto da tarefa vai ao provider, por desenho.
  - **Endpoint:** constante, só HTTPS, sem redirect e sem proxy, com a validação de
    certificado padrão do rustls.
  - **Ativação:** só a flag `serve --online`, que é confiável.
  - **Chave:** `SecretString`, header marcado como sensível, erros só com categoria e status,
    `Retry-After` redigido, e só a referência gravada pelo `install`.
  - **Respostas do provider:** o modelo precisa ser o pinado, ids desconhecidos invalidam a
    resposta, e as probabilidades precisam ser finitas em [0, 1]. Só a probabilidade entra no
    envelope.
- **Observações abaixo do limiar:**
  - A corrida entre checar os componentes e ler o arquivo, em `snapshot()`, exige um atacante
    local com escrita concorrente no workspace. É teórica e fica aberta.
  - **Arquivos de ambiente sem ponto** (`prod.env`, `app.env`) não estavam na lista de nomes
    sensíveis e podiam ser enviados se não estivessem no `.gitignore`. Corrigido em TDD: o
    teste de elegibilidade ganhou os dois casos e falhou, com `config/prod.env` lido, antes de
    `env` entrar em `SENSITIVE_EXTENSIONS`. O README lista `*.env`.
- Suítes: 225 verdes no build padrão (2 ignorados) e 238 com `online` (4 ignorados); clippy e
  fmt limpos nas duas.

## D-090 — Links do README para o PRD

- Pedido do usuário: revisar o `README.md` depois que o PRD anterior, a spec do Jev e o
  `merge.md` foram para `spec/old/` (D-057).
- **Conferência:** nenhuma referência apontava para `spec/old/`. Os arquivos citados existem,
  as âncoras internas batem com os títulos, e cada "PRD §x" corresponde à seção de mesmo número
  e assunto no PRD atual (`spec/ripwire-broker-mcp.md`, v0.3). Fora de `spec/`, o repositório
  também não cita caminhos antigos.
- **Mudança:** as sete citações viraram links para as seções do PRD: §7.3, §8.4, §10.3, §23,
  §23.11, §23.15 e a Fase 6 do roadmap. As âncoras seguem a regra de slug do GitHub, com
  acentos mantidos, no mesmo estilo dos links internos do próprio PRD. Um script conferiu cada
  âncora contra os títulos do PRD.

## D-091 — Revisão do repositório e correções de robustez

- Pedido do usuário: revisar o código do repositório e rodar toda a suíte. A suíte já estava
  verde (225 no build padrão, 238 com `online`); a revisão leu os ~9.200 linhas de `src/` e
  apontou cinco defeitos, todos corrigidos em TDD, cada um com o teste vermelho observado antes
  da correção.
- **`markup::parse` entrava em panic** (`src/markup.rs`). O passo do caractere de aspas fazia
  `self.i += 1` para um char que pode ser multibyte ou inexistente, então `rest()` fatiava fora
  dos limites ou no meio de um caractere: `<ctx a=` e `<ctx a=é>` derrubavam a chamada. Como o
  payload vem do stdout do ripwire e todos os chamadores em `normalize` tratam a falha como
  `unparsed_upstream`, um panic ali contradizia o contrato do módulo. Agora, nada depois do `=`
  encerra o elemento com o que já foi lido, e aspas avançam por `len_utf8()`.
- **Valor de atributo sem aspas engolia o resto do documento** (ciclo separado, depois de
  reverter o código escrito sem teste vermelho). `<ctx a=é><sigs>…</sigs></ctx>` perdia o
  `<sigs>` inteiro, porque o `é` era tratado como aspa de abertura e a busca pela aspa de
  fechamento consumia tudo. Um valor sem aspas agora termina no próximo espaço, `/` ou `>`.
- **`gate_notice` deduplicava um vetor não ordenado** (`src/hook.rs`). `Vec::dedup` só remove
  duplicatas adjacentes, e os riscos chegam em ordem de prioridade, não por tipo: dois
  `quality_regression` em volta de um `quality_minor` apareciam como três itens na linha do
  gate. Ordena antes do `dedup`, com `is_sorted()` para evitar o sort no caso comum.
- **`memory_recall` descartava um bloco final sem par** (`src/normalize.rs`). Os blocos são
  consumidos em pares (cabeçalho, corpo); uma resposta cortada no meio deixava o último
  cabeçalho fora, sem qualquer limitação. Um resto não-vazio agora gera `unparsed_upstream`
  dizendo quantos blocos chegaram incompletos — o documento ausente nunca é adivinhado (RF-12).
  Um resto só de espaços não gera limitação, então respostas bem-formadas seguem sem ruído.
- **`NoteEngine::note` esperava por polling** (`src/notes.rs`). O laço acordava a cada 5 ms até
  `summarizer_wait`, o que custava um tick por grupo de notas mesmo quando o modelo já havia
  respondido. Passou a usar um `Notify`. O ponto delicado é a perda de sinal: uma nota que
  assenta entre o `settled()` e o `await` deixaria o waiter dormindo até o timeout, então o
  waiter é registrado com `Notified::enable()` **antes** de ler o estado, e o produtor chama
  `notify_waiters()`. O teste mede tempo virtual com `start_paused = true`: com polling a
  resposta custava 15 ms (três grupos × 5 ms), agora custa zero.
- **`install::plan` entrava em panic com caminho não-UTF-8** (`src/install.rs`). O `json!` do
  `.mcp.json` serializava o `&Path` do binário direto, e `Path: Serialize` falha para bytes
  inválidos; o ramo do Codex fazia conversão lossy e gravaria um caminho corrompido no TOML.
  Os dois caminhos (binário e workspace) passam por uma validação única no topo de `plan()`.
  **Lacuna declarada:** o teste só exercita o caminho do binário, porque o APFS do macOS
  rejeita nomes de arquivo com UTF-8 inválido e o diretório do workspace não pode ser criado
  para o segundo caso.
- Suítes: 231 verdes no build padrão (2 ignorados) e 244 com `online` (4 ignorados) — seis
  testes novos, nenhum teste pré-existente alterado. Clippy e fmt limpos nas duas features.
- **Observações não corrigidas**, deixadas para decisão do usuário: o registro `Inflight`
  (`src/mcp.rs`) vaza uma entrada por `tools/call` que o SDK rejeita antes do handler (um
  `tools/call` sem `name` deixa `tracked_calls` em 1 para sempre, retendo o texto da tarefa em
  memória, contra o que o comentário de D-052 promete); e `NoteEngine::settled` devolve
  `cached: false` para um segundo waiter servido do cache.

## D-092 — Vazamento do `Inflight` e cache hit de nota

Pedido do usuário: corrigir as duas observações que o [D-091](#d-091--revisão-do-repositório-e-correções-de-robustez)
deixou abertas. Ambas em TDD, com o teste vermelho observado antes da correção.

### O registro `Inflight` guardava ids que ninguém reivindicava

- O observer enfileira o id de todo `tools/call` que passa por `on_receive`, e o handler o
  reivindica em `start()`. Quando o SDK responde **antes** de chegar ao handler, o id fica no
  `waiting` para sempre — e a chave carrega o texto da tarefa, contra o que o D-052 promete.
- **Primeira tentativa, descartada:** usar `McpObserver::on_send` para limpar o id quando a
  resposta sai. O gancho existe, mas a leitura do SDK mostrou que ele **não** cobre respostas a
  requests do cliente: `server_runtime.rs` devolve a resposta de `handle_message` e a escreve
  com `transport.send_message` direto, e `on_send` só é chamado em `send()` (mensagens iniciadas
  pelo servidor) e em `try_deliver_notification`. O teste continuou vermelho, então o gancho foi
  removido em vez de ficar como código morto.
- **Medição antes de decidir.** Uma sonda percorreu seis formas malformadas e mostrou que
  vazam exatamente duas, as duas em que a conversão para `CallToolRequestParams` falha:
  `name` ausente ou não-string, e `arguments` que não é objeto. As outras quatro
  (`_meta` inválido, ferramenta desconhecida, tipo errado de argumento) **chegam** ao handler e
  são reivindicadas normalmente.
- **Correção:** o observer aplica o mesmo critério de admissão do SDK e só enfileira o que um
  handler pode receber. Sem suposição de tempo e sem cache com teto — o `start()` continua a
  única via de consumo.
- **Risco residual declarado:** se uma versão futura do SDK passar a rejeitar outra forma antes
  do handler, ela voltaria a vazar. Não há teto de tamanho no registro, porque nenhuma outra
  forma foi reproduzível: escrever um teto sem um teste que falhe seria código sem prova.
- Detalhe observado de passagem: `tracked_calls` conta **chaves**, não ids, então dois ids sob a
  mesma chave apareciam como um. Ficou como está; o campo é de observabilidade.

### Uma nota servida pela geração de outra chamada vinha como `cached: false`

- Há no máximo uma geração em voo (D-036). Quando uma segunda chamada pede a mesma nota, ela
  não gera nada: espera a geração da primeira e lê o resultado do cache. Ainda assim recebia
  `cached: false`, e o `cache_hits` do status não subia.
- O significado de `cached` está fixado pelo teste
  `a_cached_note_is_reused_without_calling_the_model`: verdadeiro quando a chamada **não** pagou
  uma execução do modelo, com `cache_hits` andando junto. Pelo critério, o waiter é um cache hit.
- **Correção:** `note()` registra se foi ela que iniciou a geração, e `settled()` decide o
  `cached` e conta o hit a partir disso. Quem paga o modelo continua com `cached: false`.
- O teste é determinístico com `start_paused = true`: o `sleep` virtual só avança quando toda
  task está parada, o que prova que a segunda chamada está esperando antes de a geração ser
  liberada. Ele também fixa que o modelo é chamado uma única vez para as duas.

- Suítes: 233 verdes no build padrão (2 ignorados) e 246 com `online` (4 ignorados) — dois
  testes novos, nenhum teste pré-existente alterado. Clippy e fmt limpos nas duas features.

## D-093 — Fechamento das ressalvas do `install` e do `Inflight`

Pedido do usuário: fechar as duas ressalvas declaradas no
[D-092](#d-092--vazamento-do-inflight-e-cache-hit-de-nota).

### `install`: o workspace passou a ser validado antes do disco

- A ressalva era que o segundo ponto de chamada do guard de UTF-8 não tinha teste, porque o
  APFS do macOS não permite criar um diretório com nome inválido.
- **A saída não foi um teste só-Linux.** Um teste com `#[cfg(target_os = "linux")]` seria
  compilado fora aqui, ou seja, eu não conseguiria vê-lo falhar — e o guard já existia, então
  não haveria ciclo vermelho nenhum. Em vez disso, mudou a **ordem**: o UTF-8 do
  `args.workspace` é conferido antes do `canonicalize`. Um caminho que uma config de host nunca
  poderia carregar é recusado pelo que ele é, sem depender de o diretório existir.
- Agora o teste roda em qualquer plataforma e foi observado vermelho: antes dizia
  `workspace /tmp/rip\xffwire-workspace: No such file or directory`, não "UTF-8".
- A conferência depois do `canonicalize` continua, porque resolver o caminho pode trazer bytes
  que o argumento não tinha, por um symlink para um diretório com nome inválido. Esse ramo
  segue inalcançável no macOS, mas agora é defesa em profundidade atrás de um guard testado, e
  não o único guard.

### `Inflight`: teto com remoção do mais antigo

- A ressalva era a ausência de teto: o D-092 fechou as duas formas reproduzíveis, mas uma
  versão futura do SDK que responda outra forma antes do handler voltaria a vazar.
- **O teste exigiu um desvio de convenção, registrado aqui.** O repositório não tinha nenhum
  teste inline em `src/`: tudo é testado pelas costuras públicas. O teto, porém, só dispara em
  vazamentos que o guard do D-092 tornou irreproduzíveis, e `received()` é chamado no mesmo task
  que reivindica o id, então nenhuma costura pública consegue encher o `waiting`. A escolha foi
  entre um `#[cfg(test)] mod tests` em `src/mcp.rs` e código de produção sem prova; ficou o
  teste inline. Se a convenção importa mais que a prova, é reverter o teto.
- `MAX_WAITING = 256`, com `waiting` guardando `(ordem, id)` para saber qual é o mais antigo.
- Dois testes: o limite (3.000 ids enfileirados ficam em 256 — observado vermelho em 3.000) e a
  **ordem** da remoção. O segundo passou de primeira, o que não prova nada, então a
  implementação foi temporariamente invertida para remover o mais novo: o teste falhou, e
  voltou a passar com a remoção correta. Sem essa inversão ele seria um teste que nunca se
  provou capaz de pegar o defeito.
- Fica como está, já registrado no D-092: `tracked_calls` conta chaves, não ids. É campo de
  observabilidade, e mudá-lo não faz parte destas ressalvas.

- Suítes: 236 verdes no build padrão (2 ignorados) e 249 com `online` (4 ignorados) — três
  testes novos, nenhum pré-existente alterado. Clippy e fmt limpos nas duas features.

## D-094 — Reversão do teto do `Inflight`

- Decisão do usuário, depois de o [D-093](#d-093--fechamento-das-ressalvas-do-install-e-do-inflight)
  apresentar a escolha: **manter a convenção** de testar só pelas costuras públicas e reverter o
  teto. O primeiro (e único) `#[cfg(test)] mod tests` de `src/` saiu junto com ele.
- Revertido: `MAX_WAITING`, a função `trim`, o contador `arrivals` e o par `(ordem, id)` nas
  filas. O `waiting` volta a ser `HashMap<String, VecDeque<String>>`, e `start` e `cancel`
  voltam à forma anterior. O `src/mcp.rs` ficou byte a byte igual ao estado do
  [D-092](#d-092--vazamento-do-inflight-e-cache-hit-de-nota): 111 linhas fora, as 7 originais de
  volta.
- **Não revertido:** o guard de admissão do D-092 e a reordenação do `install` (a outra metade
  do D-093). Ambos conferidos no lugar depois da reversão. Os testes deles continuam:
  `a_rejected_tools_call_is_not_tracked_forever` e
  `install_refuses_a_workspace_path_that_is_not_utf8`.
- **Risco residual, de novo aberto e registrado aqui para não se perder:** o registro não tem
  teto. As duas formas que vazavam estão fechadas pelo guard do D-092, e um teste de regressão
  as cobre; mas se uma versão futura do `rust-mcp-sdk` passar a responder outra forma de request
  antes de chegar ao handler, os ids voltam a acumular pela vida do processo, com o texto da
  tarefa nas chaves. O sinal de alarme é o `tracked_calls` do recurso de status crescer e não
  voltar a zero.
- A razão de não haver teto não é técnica, é de processo: ele só dispara em vazamentos que o
  guard tornou irreproduzíveis, e `received()` roda no mesmo task que reivindica o id, então
  nenhuma costura pública consegue encher o `waiting`. Sem teste possível pelas costuras
  públicas, a escolha ficou entre quebrar a convenção e não ter o teto — e a convenção venceu.
- Suítes: 234 verdes no build padrão (2 ignorados) e 247 com `online` (4 ignorados) — os dois
  testes inline saíram, nenhum outro teste alterado. Clippy e fmt limpos nas duas features.

## D-095 — Prompt de testes de propriedade e CI/CD

Pedido do usuário, em duas partes: ler o código para preencher as lacunas de
`spec/prompt/ci-cd.md` e traduzi-lo; depois auditar o prompt quanto a segurança e práticas de
DevOps.

### Procedência do arquivo

- `spec/prompt/` **nunca foi versionado** — `git log` desse caminho é vazio. O prompt original,
  em inglês, 57 linhas, foi escrito sem acesso ao `src/` e marcava suas lacunas como `inferred`,
  `UNKNOWN` e `SPECULATING`. Ele foi sobrescrito, e por decisão do usuário o backup foi apagado,
  então **não é recuperável**. O que ele afirmava está resumido abaixo para o registro não se
  perder.
- O original supunha: papel do sistema inferido das dependências; `Targets: bin and/or lib —
  UNKNOWN`; "não invente MSRV, proponha um `rust-toolchain.toml`"; uma tabela P0/P1 marcada
  `SPECULATING` com cinco candidatos; e uma forma de CI exigida como se de zero.

### Lacunas preenchidas

- **Alvos:** `lib` + `bin` + 2 examples + 12 alvos de teste, via `cargo metadata`.
- **MSRV:** já existe. `rust-toolchain.toml` fixa o canal `1.98.1` com `clippy` e `rustfmt`; não
  havia o que propor.
- **Papel:** três ferramentas, o recurso de status, e o caminho
  `mcp → broker → router → upstream → normalize → dedup → budget`.
- **Invariantes com os números do código**, não do PRD: pisos de orçamento 256/512, limiares
  estritos 0,25/0,50, os quatro limites de requisição, os seis do `reader`, as 12 variantes de
  `Ineligible`, `GATE_RISKS`, `RECENT_REQUESTS`.
- **Cobertura atual**, para o PBT somar em vez de repetir: 234 verdes no default (2 ignorados) e
  247 com `online` (4 ignorados), com a tabela por alvo fechando exatamente com o `cargo`, os três
  motivos de `#[ignore]` e os auxiliares já disponíveis em `tests/common/`.

### As duas correções que mudam o plano

1. **Os melhores alvos de PBT são privados.** `normalize`, `router`, `markup`, `budget` e `dedup`
   são `mod`, não `pub mod`. Isso invalida o item P0 #3 do original ("idempotence of
   `normalize()`") como estava escrito, e atinge justamente `markup::parse`, que lê entrada de fora
   do processo e já teve dois panics ([D-091](#d-091--revisão-do-repositório-e-correções-de-robustez)).
   As três saídas ficaram documentadas com o custo de cada uma, inclusive o aviso de que o teste
   inline quebra a convenção que o [D-094](#d-094--reversão-do-teto-do-inflight) acabou de preservar.
2. **O original pôs o `online` como "P1 IF online code exists", atrás da feature. Está invertido.**
   Só `credential` e `jev` são `#[cfg(feature = "online")]`; `decision`, `response`, `request`,
   `reader`, `cache`, `redact`, `retry_after`, `prompt`, `scheduler` e `metrics` compilam no build
   **default**, são `pub` e são puros. É a superfície mais rica do crate, roda no job default e não
   fere o CA-10. Sete dos doze P0 vêm dela.

### Método de verificação

Nada foi afirmado por leitura casual. As constantes foram conferidas por `grep` contra `src/`;
cada caminho que o prompt chama de "alcançável" passou por uma sonda temporária que compila
`use`/referência de fora do crate; e as afirmações de privacidade passaram pela sonda inversa,
que tem de falhar a compilação. As sondas foram removidas.

### Auditoria de segurança

- Quatro P0 foram reclassificados como **controles de segurança**, não higiene: P0.1/P0.2 fuzzam
  uma fronteira (traversal e elegibilidade, RF-02/CA-08); P0.12/P0.5 são **disponibilidade**, já
  que panic com entrada de fora do processo é negação de serviço num servidor de vida longa — o que
  reenquadra "não entra em panic", que o original listava como asserção proibida por ser fraca; e
  P0.7 é confidencialidade.
- **P0.13, novo:** texto de repositório não pode fechar o bloco que o embrulha (injeção de prompt,
  D-052). A viabilidade foi provada antes de propor: um `Envelope` hostil, com
  `</ripwire-broker-context>` dentro do `untrusted_repository_data`, é construível de fora do crate,
  e o escape `\u003c` o contém.
- **A segurança do próprio suíte** entrou no prompt, e não estava lá: propriedades que geram
  caminhos fuzzam um guarda de traversal, então raiz sempre em tempdir, nenhuma remoção com caminho
  gerado, nada de executar conteúdo gerado, tamanhos limitados (com `MAX_READ_BYTES` de 8 MiB,
  estratégia sem teto estoura o runner) e revisão de `.proptest-regressions/`, que é entrada
  versionada.
- **Fixtures:** 21 arquivos, incluindo a gravação real `jev/live_v1.json`, que já se limita a
  digests, status, forma e probabilidades, a partir de corpus sintético. Nenhuma contém hoje string
  com cara de credencial — conferido. Uma gravação futura caindo direto do provider é o caminho
  mais provável de um segredo entrar no repositório, daí a guarda de CI proposta.

### Auditoria de DevOps

O workflow não tem **nenhum** controle básico. Tudo conferido, não suposto: `permissions:` ausente
(herda o padrão, que pode ser `write-all`); `actions/checkout@v4` em tag mutável;
`persist-credentials: false` ausente; **`--locked` ausente apesar de o `Cargo.lock` estar
versionado**, ou seja, o CI pode resolver versões diferentes das testadas; `timeout-minutes`
ausente, num suíte que inicia subprocessos e tem um ripwire falso que dorme 30 s; `concurrency`
ausente; `deny.toml` e `.github/dependabot.yml` inexistentes; e `.env`/`.envrc` fora do
`.gitignore`, embora o produto trate `*.env` como nome sensível ([D-089](#d-089--revisão-de-segurança)).

### Quatro controles gratuitos, verificados empiricamente

1. `#![forbid(unsafe_code)]` — o crate tem **zero** `unsafe`.
2. `#![deny(clippy::print_stdout, clippy::dbg_macro)]` em `src/lib.rs`. Em `serve` o stdout carrega
   o protocolo MCP, então um `println!` na biblioteca corrompe a sessão; fora do `main.rs` só
   existe `eprintln!`, e como `main.rs` é outro crate root os `println!` legítimos dos comandos de
   um disparo não são afetados. `clippy --all-targets --features online` passa com os dois ligados.
3. **CA-10 como porta de CI:** `cargo tree -e normal` traz 0 ocorrências de
   `reqwest`/`secrecy`/`rustls`/`hyper` no default e 2 com `--features online`.
4. Guarda de CI para manter as fixtures sintéticas.

### Recomendações fora do workflow

Proteção de branch: os dois jobs como checks obrigatórios e revisão exigida antes do merge. O
histórico recente tem PR mesclado sem revisão, inclusive os quatro desta sessão. Se a intenção é
manter assim, a decisão deve ser registrada em vez de ficar implícita.

### Correção de registro

As horas de D-092, D-093 e D-094 na tabela de índice tinham sido **aproximadas** em vez de lidas do
relógio, e ficaram no futuro (17:40, 18:25, 18:55). Foram corrigidas para as horas reais dos
commits correspondentes (16:34, 16:45, 16:52), o que restaura a ordem monotônica da tabela.

Nenhum código foi alterado: 247 testes verdes com `online`, `fmt` limpo.

## D-096 — Gargalos de arquitetura medidos, e os dois primeiros corrigidos

Pedido do usuário: revisar a arquitetura, achar gargalos, propor mitigação e ordenar por
impacto; depois atacar os itens 1, 2 e 5 da lista.

### Como a lista foi feita

Cada item do topo foi **medido**, não suposto, com sondas temporárias removidas depois. Os dez
itens, em ordem de impacto: (1) o walk do `ignore` por componente em `snapshot`; (2) `is_fresh`
relendo e re-hasheando o arquivo inteiro; (3) custo super-linear do shaping do envelope;
(4) um processo ripwire novo por evento de hook; (5) chamadas upstream independentes em série;
(6) `ps` a 5 Hz no watcher; (7) `dedup` copiando o corpo de cada item; (8) três caches sem teto;
(9) `status()` sondando o upstream a cada leitura; (10) varreduras O(n·m) no merge.

Medições que orientaram as escolhas: construir um `ignore::Walk` custa ~109 µs contra 19 µs de um
`read_dir`, e o número de irmãos no diretório quase não influi — ou seja, o custo era
`profundidade × 109 µs`, não leitura de diretório. E dobrar as entradas do envelope custava
2,4–2,97x o tempo, confirmando o item 3 como super-linear, embora com o orçamento padrão de 2500
tokens ele fique em menos de 1 ms.

### Item 1 — uma travessia do `ignore` por `snapshot`, não uma por componente

- `listed(dir, name)` construía um `WalkBuilder` por componente do caminho. Virou
  `admitted_prefixes(root, parts)`: **uma** travessia a partir da raiz, podada por `filter_entry`
  para descer só ao longo do caminho alvo, devolvendo o conjunto de prefixos admitidos. O laço por
  componente consulta esse conjunto, então **a ordem de precedência dos motivos de
  inelegibilidade não muda** — o que importa, porque o teste de contrato afirma a variante exata.
- Semântica preservada por construção: quem decide continua sendo o `ignore::Walk`, com
  `parents(true)` e o empilhamento de `.gitignore`/`.ignore`; nada foi reimplementado à mão.
- Medido: `snapshot` de 332 → 170 µs na profundidade 1, de 609 → 241 µs na 3 e de 1170 → 340 µs na
  5 (**3,4x**). O escalonamento com profundidade ficou quase plano. Por discovery isso roda até 48
  vezes (`max_candidates` 16 + `lookahead_max` 32).
- Rede de segurança: antes de mexer, o teste
  `ineligible_files_are_never_read_for_sending` ganhou três casos de **profundidade 3** —
  `.gitignore` dois níveis abaixo, um segundo `.gitignore` três níveis abaixo, e um diretório
  ignorado no meio do caminho. Ele cobria só profundidade 2, que é justamente a dimensão que a
  mudança mexe. Os casos foram confirmados **verdes no código antigo** antes da otimização: é
  caracterização de refactor, não ciclo vermelho-verde, e vale dizer isso em vez de fingir TDD.

### Item 2 — ficou pela metade, e a outra metade é decisão do usuário

- `is_fresh` caiu de 313 para 182 µs em arquivo pequeno, **de graça**, porque ele chama `snapshot`
  e herdou o ganho do item 1. Para arquivo de 384 KiB o custo é ~993 µs, quase todo leitura e
  sha256.
- O único lever restante é pré-checar `(mtime, size)` e só re-hashear se mudarem — um `stat` custa
  1,3 µs, 240x menos. **Não foi implementado**, porque enfraquece um guarda de segurança em duas
  frentes: perderia uma alteração que preserve tamanho e mtime, e perderia uma mudança de
  elegibilidade (regra de ignore alterada sem tocar o arquivo). O guarda existe para RF-ONLINE-10 /
  CA-ONLINE-11, e a corrida TOCTOU vizinha já ficou registrada como aberta no
  [D-089](#d-089--revisão-de-segurança). Trocar exatidão por 240x de velocidade num controle de
  segurança é decisão do dono do repositório, não do implementador.

### Item 5 — metade entregue, metade revertida por colidir com RF-14

- **Entregue:** em `context_before_finish`, `situational_awareness` e `quality_delta` são
  independentes e agora saem juntas com `tokio::join!`; o `affected` continua depois, porque
  depende dos arquivos alterados. De 66 para 46 ms com RTT de 20 ms. Nenhum teste quebrou.
- **Revertido:** o fan-out dos `edit_check` em `context_after_edit`. Ele levava a chamada de 241
  para 45 ms (**5,3x**), o maior ganho de toda a revisão — e quebrou
  `a_cancelled_call_stops_its_upstream_work_and_is_recorded`, que codifica RF-14
  ([D-049](#d-049--cancelamento-pelo-cliente-e-status-que-não-trava)): depois de um cancelamento,
  nenhuma chamada upstream a mais. Com `join_all`, até `max_edit_checks` chamadas são emitidas de
  uma vez, então mais trabalho já está em voo quando o cancelamento chega.
  - O invariante "cancelar interrompe o trabalho" continua valendo: as chamadas são largadas
    junto com o future. O que muda é **quanto trabalho é desperdiçado ao cancelar** — de no máximo
    1 chamada para até 5.
  - Reescrever o teste para a otimização passar seria trocar um requisito documentado por
    velocidade sem que ninguém decidisse isso. O `impact_needed` sequencial foi mantido pelo mesmo
    motivo, com um comentário no código dizendo **por que** é sequencial, para que ninguém o
    "otimize" sem ver o requisito.
  - Fica em aberto para decisão: aceitar o desperdício em troca de 5,3x, limitar a concorrência a
    2 ou 3 em voo (ganho menor, desperdício menor), ou manter sequencial.
- **Não medido, e por isso não prometido:** se o ripwire real atende requisições concorrentes. O
  binário não está no PATH desta máquina, e o `slow_ripwire` do suíte é serial por construção. O
  que ficou provado é que **o lado do broker sobrepõe** — o ganho de 66→46 ms é real no fake. Contra
  o ripwire real o ganho pode ser menor se ele serializar internamente; medir isso exige o binário.
- `FakeUpstream::latency()` foi adicionado ao suíte para essas medições e fica versionado.

### Nada de correção mudou

234 verdes no build padrão (2 ignorados) e 247 com `online` (4 ignorados), os mesmos de antes: as
três asserções novas entraram num teste existente. Clippy e fmt limpos nas duas features.

---

## D-097 — Teto nos três caches, medido antes de escolher os números

O [D-096](#d-096--gargalos-de-arquitetura-medidos-e-os-dois-primeiros-corrigidos) listou "três
caches sem teto" como item 8. O usuário pediu para medir o crescimento antes de escolher os
valores, e a medição mudou três coisas do plano.

### O que foi medido

Sonda temporária dirigindo 290 chamadas de `context_for_task` com payloads variados por
iteração — um cache que só repete a mesma chave não cresce, e medir isso não diria nada. Base de
RSS tomada na 10ª chamada, depois do aquecimento do alocador. A sonda foi removida.

| | entradas por chamada | após 300 chamadas |
| --- | --- | --- |
| `SemanticCache` | **68** | 20.400 |
| `SessionMemory.seen` | ~6 | 1.809 |
| `NoteEngine.cache` | 1 | 302 |

| configuração | delta de RSS em 290 chamadas | por chamada |
| --- | --- | --- |
| sem `--online` | 1,3 MB | 4,5 KiB |
| com `--online` | 14,4 MB | ~50 KiB |

**O cache semântico é ~90% de todo o crescimento**: 13 MB dos 14,4. Linear, sem patamar.

### O que a medição corrigiu no plano

- **68 entradas por chamada, não 7.** Só 7 requisições ao Jev acontecem por chamada; as
  requisições são em lote, então uma resposta popula dezenas de entradas. O `request_limit: 24`
  por chamada dava falsa segurança: o cache cresce ~10x mais rápido que as requisições.
- **~680 bytes por entrada, não ~200.** A aritmética da struct (`[u8; 32]` + `f64` + digest +
  `SystemTime`) dá ~200 B; o medido é 3,4x isso, por capacidade do `HashMap` dobrando, alocação
  do `request_digest` e arredondamento do alocador. Um teto dimensionado pelo cálculo erraria
  por 3x.
- **Os três não têm peso parecido.** Um domina e dois são ruído: as notas a 1 entrada por
  chamada levam ~500 chamadas para chegar ao teto, e a memória de sessão ~800.
- **Não há guarda nenhum sobre o broker.** `--ripwire-max-rss-mb`
  ([`src/supervise.rs`](../src/supervise.rs)) vigia o **ripwire**, processo filho. O broker, que
  hospeda os três caches e vive o tempo todo da sessão, não tem teto nem vigia.

### Os tetos

| cache | teto | custo no pior caso | histórico que cabe |
| --- | --- | --- | --- |
| `SemanticCache` | 4.000 | ~2,7 MB | ~59 chamadas |
| `SessionMemory.seen` | 5.000 | ~640 KB | ~800 chamadas |
| `NoteEngine.cache` (e `failed`) | 500 | ~350 KB | ~500 chamadas |

**Despejo pelo mais antigo inserido, por fila explícita de ordem, não por `stored_at`.** O
`Cached` já carrega `stored_at` e era o caminho óbvio, mas uma resposta em lote insere dezenas de
entradas dentro da resolução do relógio: os empates fariam o despejo depender de plataforma. A
fila torna "mais antigo" exato e o teste independente de clock. Atualizar uma chave já presente
não é inserção nova e não despeja nada — afirmado em teste.

### A troca que o teto do cache semântico embute

Passadas ~59 chamadas, revisitar o mesmo conteúdo com a mesma pergunta pode virar requisição nova
ao Jev: **custo em dinheiro e um envio a mais de conteúdo do workspace**. Isso toca consentimento
(§23.6), não só memória — teto mais alto protege menos a memória e mais a privacidade. Decisão do
usuário, tomada com os números à vista, não escolhida pelo implementador.

### A consequência que a memória de sessão embute

`seen` é um `BTreeSet<String>` de sha256: **não havia informação de ordem de inserção**. A fila de
ordem entrou como `#[serde(skip)]`, então **o formato do estado que os hooks persistem não muda**.
Uma memória restaurada do disco chega sem ordem, e nessa condição o despejo cai em ordem de
fingerprint até o processo repovoar a fila — documentado no campo. `PartialEq` passou a ser
implementado à mão sobre `seen` apenas, porque a ordem é escrituração de despejo e não identidade.

Esquecer um fingerprint custa uma entrega repetida daquele item, nunca uma resposta errada. E
`restore_session` apara na porta, porque o arquivo pode ter sido escrito por uma sessão mais longa
ou antes de o teto existir.

### O que os testes provam, e o que não provam

Quatro testes novos, cada um vermelho antes da correção (os três tetos não existiam como
constante, então o vermelho foi de compilação):

- `the_semantic_cache_stops_at_its_ceiling_dropping_the_oldest_first`
- `updating_a_cached_decision_evicts_nothing`
- `the_note_cache_stops_at_its_ceiling_dropping_the_oldest_first` — verifica também que a nota
  despejada é **regerada** e que a mais recente segue servindo do cache
- `the_session_memory_stops_at_its_ceiling` — aparo na restauração

Reconfirmado com a sonda de RSS: `cached_decisions` fica **fixo em 4.000** a partir da ~59ª
chamada, contra 20.400 e subindo antes. **O RSS em si não prova patamar** — subiu a 8,7 MB no meio
da corrida e caiu a 2,5 MB no fim, que é comportamento do alocador sob o rodízio de 68
inserções/despejos por chamada. A prova do teto é a contagem de entradas, não o RSS, e não vale
apresentar o segundo como se fosse o primeiro.

### Verificação

238 verdes no build padrão e 251 com `online` (eram 234 e 247; +4 testes). Clippy e fmt limpos nas
duas features. Os testes ficaram no suíte externo, não inline, como
[D-094](#d-094--reversão-do-teto-do-inflight) estabeleceu.

### Aberto

O `failed` do `NoteEngine` ficou com o mesmo teto de 500 das notas, por consistência dentro do
item; ele não foi dimensionado por medição própria, porque suas entradas são removidas na leitura
e só acumulam a falha que ninguém leu. Se isso merecer número próprio, é um ajuste de uma linha.

---

## D-098 — A sonda de disponibilidade do status, reaproveitada por uma janela

Item 9 do [D-096](#d-096--gargalos-de-arquitetura-medidos-e-os-dois-primeiros-corrigidos).
`status()` fazia um `list_tools()` no upstream **a cada leitura** do recurso de status.

### Medido

Sondas temporárias, removidas depois. Dez leituras seguidas de `status()`:

| RTT do upstream | antes | depois | sondas upstream |
| --- | --- | --- | --- |
| 1 ms | 23,0 ms | 2,3 ms | 10 → 1 |
| 5 ms | 64,8 ms | 7,0 ms | 10 → 1 |
| 20 ms | 220,5 ms | 21,8 ms | 10 → 1 |

**O caso caro não é esse.** Um ripwire ocupado não responde à sonda e a leitura só decide `busy`
quando o `STATUS_PROBE` inteiro expira — 1 segundo por leitura:

| | antes | depois | sondas |
| --- | --- | --- | --- |
| upstream ocupado, 3 leituras | 3,01 s | 1,00 s | 3 → 1 |

`busy` é justamente a resposta que custa um segundo para aprender e que menos vale a pena
perguntar duas vezes.

### A janela: `STATUS_CACHE = STATUS_PROBE`

O valor não é arbitrário nem medido — é amarrado a uma constante que já existia. Uma sonda pode
legitimamente levar até `STATUS_PROBE` (1 s) para responder, então **uma resposta da janela nunca
fica mais obsoleta do que uma sonda já tinha permissão de ficar**. A janela não acrescenta
incerteza que o `STATUS_PROBE` não carregasse.

O que isso custa: `available` e `busy` podem estar até 1 s atrasados sobre a realidade. Um ripwire
que morreu há 300 ms ainda é relatado como disponível.

O que **não** fica obsoleto: `restarts` e `last_error` continuam lidos na hora, a cada leitura. Um
reinício aparece no status na mesma hora, mesmo que a disponibilidade esteja na janela.

### Marcado no relógio de quando a resposta ficou conhecida, não de quando foi pedida

A janela conta do fim da sonda. Contando do início, uma sonda que levasse o `STATUS_PROBE` inteiro
entregaria um cache **já expirado**, e o caso ocupado — o mais caro — seria o único a não se
beneficiar.

### O lock nunca é mantido através da sonda

O cache é um `Mutex` travado só para ler e para escrever, nunca durante o `list_tools()`. Um
leitor esperando a ida e volta de outro leitor seria exatamente a paralisação que o recurso de
status não pode ter (RF-13, [D-052](#d-052--code-review-das-fases-2-e-3)). O preço aceito é que
duas leituras simultâneas podem sondar as duas — desperdício limitado a uma sonda, em troca de
nunca bloquear.

### Testes

Dois testes novos, **vermelhos antes por asserção**, não só por compilação: com a constante no
lugar e sem a lógica, as duas leituras custavam 3 sondas onde deviam custar 2.

- `back_to_back_status_reads_share_one_availability_probe` — a segunda leitura reaproveita a
  sonda e relata o mesmo
- `the_availability_probe_is_taken_again_after_its_window` — com `start_paused`, passada a janela
  o status pergunta de novo

O `FakeUpstream` ganhou o contador `probes()` e passou a aplicar `latency` também ao `list_tools`,
que antes não era observável nem atrasável. O `down` do fake foi deixado de fora do `list_tools`
de propósito: mexer nele mudaria o comportamento de testes que usam `.down()` esperando que o
`connect` funcione.

### Verificação

240 verdes no build padrão e 253 com `online` (eram 238 e 251). Clippy e fmt limpos nas duas
features.

---

## D-099 — Teto aplicado no `budget_tokens`, e shaping do envelope em tempo linear

Item 3 do [D-096](#d-096--gargalos-de-arquitetura-medidos-e-os-dois-primeiros-corrigidos).

### Primeiro: o D-096 errou o tamanho deste item

O D-096 escreveu que o custo super-linear do shaping "fica em menos de 1 ms com o orçamento padrão
de 2500 tokens". **Isso foi medido com o fixture de ~11 entradas**, e a conclusão não vale fora
dele. Medido com um pack-task sintético de entradas variáveis:

| entradas | orçamento | antes |
| --- | --- | --- |
| 128 | 2.500 | 61,05 ms |
| 512 | 2.500 | **295,41 ms** |
| 256 | 100.000 | 276,66 ms |
| 512 | 100.000 | **1,10 s** |

295 ms **no orçamento padrão**, não em orçamento grande. O item estava mal dimensionado na lista,
e por um erro meu de generalizar de um fixture pequeno.

### O diagnóstico, instrumentado

Contador temporário de serializações e de bytes serializados dentro de `estimate_tokens`:

| entradas | orçamento | serializações | bytes serializados |
| --- | --- | --- | --- |
| 512 | 2.500 | 996 | 10,1 MB |
| 512 | 100.000 | 514 | **41,5 MB** |

O custo **são os bytes**, não o número de chamadas: cada uma das ~n serializações cobre um
envelope cada vez maior. O tempo acompanha os bytes exatamente.

E o número de entradas não é limitado pelo broker — `normalize` não tem teto — e o broker pede ao
ripwire com o `budget_tokens` do cliente. Ou seja: **as entradas seguem o orçamento**, e o custo
é quadrático no orçamento.

### O teto: 100.000, que já estava declarado e não era imposto

`check_budget` só validava o mínimo. O número do teto não foi inventado: o schema MCP declara
`"maximum": 100000` desde que os schemas foram escritos ([`src/mcp.rs`](../src/mcp.rs)) — só não
havia nada que o aplicasse. O literal aparecia **em um único lugar do código e em nenhum teste ou
spec**. Um cliente chamando fora do schema, ou a CLI e os hooks, que nunca o veem, podiam pedir
qualquer `u32`.

Agora `check_budget_at` recusa acima de `MAX_BUDGET_TOKENS`, com `invalid_input`, antes de
qualquer trabalho upstream, do mesmo jeito que o mínimo já era recusado. O `src/mcp.rs` publica a
constante em vez de repetir o literal, então o schema e a validação não podem divergir.

### A contagem incremental

`over(env)` serializava o **envelope inteiro** a cada `push` de candidato. O laço do `fill` passou
a carregar o comprimento em bytes e a somar só o que cada entrada acrescenta.

**Por que é exato, e não estimativa:** `items`, `tests`, `risks` e `limitations` nunca têm
`skip_serializing_if`, então a forma é estável — um array vazio é `[]`, e `n` elementos custam
`soma + n - 1` entre os colchetes. Acrescentar um elemento custa o próprio elemento mais a vírgula
quando não é o primeiro. Nenhum outro campo muda durante o laço, e o `finish` recalcula do zero
depois. As decisões de corte são as mesmas, byte a byte.

**O que ficou intocado de propósito:** o `finish` e o `add_notes` continuam com a serialização
cheia. Lá o número de serializações já é pequeno no caso comum, e a escrituração dos campos de
`budget` — `next_step` é uma string que carrega números — mudaria o comprimento de formas que não
vale a pena rastrear à mão. Otimizar onde não havia problema só acrescentaria risco.

**Um efeito colateral bom:** nada é mais empurrado especulativamente, então o item não precisa mais
ser clonado para guardar uma versão sem corpo. O clone por item saiu junto.

**Um caso de borda preservado:** um valor que não serializa (um `f64` não-finito em
`SemanticEvidence.probability`) é tratado como "não cabe" e o item é descartado — exatamente o que
o `estimate_tokens` já fazia respondendo `u32::MAX`.

### Depois

| entradas | orçamento | antes | depois | fator |
| --- | --- | --- | --- | --- |
| 128 | 2.500 | 61,05 ms | 5,84 ms | 10,5x |
| 512 | 2.500 | 295,41 ms | 18,52 ms | **16x** |
| 128 | 100.000 | 72,02 ms | 4,72 ms | 15,3x |
| 256 | 100.000 | 276,66 ms | 10,08 ms | 27,5x |
| 512 | 100.000 | 1,10 s | 22,81 ms | **48x** |

O escalonamento virou quase linear: dobrar de 256 para 512 entradas no teto custa 2,26x, contra
3,97x antes.

### Os testes

**Vermelho de verdade, para o teto:**

- `a_budget_beyond_the_declared_maximum_is_refused` — recusa com `invalid_input`, a mensagem nomeia
  o teto, nenhuma chamada upstream acontece, e o teto **em si** é aceito (é o máximo declarado, não
  um acima dele)
- `every_tool_enforces_the_budget_ceiling` — `context_after_edit` e `context_before_finish` também

**Caracterização, para o refactor** — e vale dizer que é isso, não TDD:

- `the_shaped_envelope_never_exceeds_its_budget_and_grows_with_it` varre 288 orçamentos de 256 a
  1400 sobre 24 entradas e afirma, para cada um, que o envelope não passa do orçamento pedido, que
  `shown` nunca cai quando o orçamento cresce, e que toda entrada está ou mostrada ou contada como
  omitida. Mais **seis valores-ouro** de `shown` colhidos da implementação antiga: se a aritmética
  de bytes desviar um único byte, uma fronteira se move e um deles muda.
- Confirmado **verde no código antigo** antes do refactor. De quebra, o próprio teste caiu de
  1,02 s para 0,26 s, que é o ganho aparecendo no suíte.

### Verificação

243 verdes no build padrão e 256 com `online` (eram 240 e 253; +3 testes). Clippy e fmt limpos nas
duas features.

---

## D-100 — Itens 7 e 10 medidos e recusados, e os números do D-096 ao D-099 refeitos em release

Últimos dois itens com ganho suposto da revisão do
[D-096](#d-096--gargalos-de-arquitetura-medidos-e-os-dois-primeiros-corrigidos): (7) o `dedup`
copiando o corpo de cada item, (10) as varreduras do `merge`. **Nenhum dos dois foi
implementado**, e a medição é a razão.

### Item 10 — a descrição no D-096 estava errada, e a mitigação era mais lenta

O D-096 chamou isso de "varreduras O(n·m) no merge". O `m` é o número de arquivos da discovery, e
ele é **estruturalmente limitado**: `max_candidates` 16 mais `lookahead_max` 32, no máximo 48
([`src/online/coordinator.rs`](../src/online/coordinator.rs)). Então o custo é linear nas
entradas, com constante 48 — não quadrático.

Medido em release, o `merge` inteiro:

| entradas | merge |
| --- | --- |
| 32 | 4,46 µs |
| 128 | 7,29 µs |
| 512 | **14,67 µs** |

Catorze microssegundos. E a mitigação que eu tinha proposto — um `HashMap` por caminho construído
uma vez — foi **3x mais lenta** (372 µs contra 124 µs, em debug): as duas varreduras rodam 48 vezes
sobre comparações baratas e não alocam nada, enquanto o índice aloca um `Vec` por caminho. A
"otimização" era uma pessimização, e só a medição mostrou isso.

### Item 7 — a premissa estava errada

O D-096 disse que o problema era o `dedup` **copiar** o corpo de cada item. A medição desmente:
com 2048 entradas o `dedup` constrói 4,26 MB de chaves, e copiar 4,26 MB custa cerca de 1 ms
contra os 90 ms (debug) medidos. **O custo é alocação e hashing**, não a cópia — cada chave é
`format!`-ada e depois passa por `contains` e por `insert`, ou seja o corpo é hasheado duas vezes.

A mitigação proposta era trocar o corpo por um sha256. Medida em release, contra a
implementação atual:

| entradas | corpo | atual | com sha256 |
| --- | --- | --- | --- |
| 64 | 200 B | 47,21 µs | 107,29 µs |
| 512 | 200 B | 392,29 µs | 590,21 µs |
| 512 | 2 KB | 1,10 ms | 1,53 ms |
| 2048 | 2 KB | 4,51 ms | 4,41 ms |

**Pior em todo tamanho realista**, empatando só no maior. Um sha256 sobre o corpo custa mais que
dois SipHash sobre ele, que é o que o `HashSet` já faz. Em debug o sha256 parecia 2,5x melhor —
artefato de build não otimizado, e foi por isso que a decisão exigiu release.

Trocar igualdade exata por igualdade de digest numa função que decide o que entra no envelope, sem
ganho, seria risco de graça. Fica como está.

### A correção que importa mais: debug contra release

**Todos os números do D-096 ao D-099 foram medidos em build debug**, e os absolutos que publiquei
são inflados. Refeitos em release:

`snapshot` ([D-096](#d-096--gargalos-de-arquitetura-medidos-e-os-dois-primeiros-corrigidos)):

| profundidade | antigo | novo | fator em release | fator publicado |
| --- | --- | --- | --- | --- |
| 1 | 165,64 µs | 141,16 µs | 1,17x | — |
| 3 | 437,25 µs | 241,97 µs | 1,81x | — |
| 5 | 765,73 µs | 296,91 µs | **2,58x** | 3,4x |

Shaping do envelope ([D-099](#d-099--teto-aplicado-no-budget_tokens-e-shaping-do-envelope-em-tempo-linear)):

| entradas | orçamento | antigo | novo | fator |
| --- | --- | --- | --- | --- |
| 128 | 2.500 | 3,62 ms | 1,01 ms | 3,6x |
| 512 | 2.500 | **14,40 ms** | 1,95 ms | 7,4x |
| 128 | 100.000 | 2,93 ms | 378,04 µs | 7,8x |
| 512 | 100.000 | **31,82 ms** | 2,04 ms | 15,6x |

O D-099 publicou 295 ms e 1,10 s para essas duas últimas linhas. Em release são **14,40 ms e
31,82 ms** — cerca de 20x menos. A correção do D-099 continua sendo um ganho real de 7 a 16x, e o
teto do `budget_tokens` continua justificado por ser entrada controlada pelo chamador, mas a
urgência que os números sugeriam estava exagerada. O `shown` é idêntico entre antigo e novo nas
quatro linhas, o que reconfirma que as decisões de corte não mudaram.

### O padrão por trás disso, que vale para a próxima medição

Trabalho **ligado a I/O** quase não muda entre debug e release: o `snapshot` é dominado por
syscalls do `ignore`, e ficou 1,2–2,6x em release contra os fatores de debug. O
[D-098](#d-098--a-sonda-de-disponibilidade-do-status-reaproveitada-por-uma-janela) não precisa de
correção pelo mesmo motivo: o ganho lá são idas e voltas evitadas (10 para 1, 3 para 1), e os
tempos eram dominados pelo RTT injetado.

Trabalho **ligado a CPU** infla de 10 a 20x em debug: o shaping e o `dedup`. Foi exatamente onde
eu superestimei, e onde uma decisão marginal (o sha256 do item 7) chegou a **inverter de sinal**
entre os dois builds.

Os tetos do [D-097](#d-097--teto-nos-três-caches-medido-antes-de-escolher-os-números) não precisam
de correção: o que os dimensionou foram **contagens de entradas**, que não dependem do build. O RSS
de lá já estava declarado como não sendo prova de patamar.

### Como fica a lista do D-096

Dos dez itens: 1, 2 (parcial), 3, 5 (parcial), 8 e 9 corrigidos; **7 e 10 recusados por medição**;
6 recusado por análise (o `ps` a 5 Hz é um fork a cada 200 ms num processo cuja única função é
vigiar, e trocá-lo por `/proc` traria divergência de plataforma num caminho de segurança); 4 em
aberto, e é o único que sobra com ganho grande — um processo ripwire novo por evento de hook, cuja
mitigação é um daemon persistente, com superfície nova de IPC e de segurança. Esse merece proposta
em `spec/` antes de qualquer código.

### Verificação

Nenhuma mudança de código nesta entrada. 243 verdes no build padrão e 256 com `online`, os mesmos
do [D-099](#d-099--teto-aplicado-no-budget_tokens-e-shaping-do-envelope-em-tempo-linear). Todas as
sondas e a instrumentação temporária de `dedup`, `merge` e `budget` foram removidas, e a
visibilidade dos módulos `dedup`, `merge` e `budget`, que foi aberta para medir, voltou ao que era.

---

## D-102 — O teste-ouro do D-099 era dependente de plataforma, e deixou o master vermelho

Correção de um defeito que **eu** introduzi no
[D-099](#d-099--teto-aplicado-no-budget_tokens-e-shaping-do-envelope-em-tempo-linear) e que passou
por dois merges antes de aparecer.

### O que quebrou

`the_shaped_envelope_never_exceeds_its_budget_and_grows_with_it` fixava seis valores de `shown`
colhidos nesta máquina. No CI, no orçamento 600, deu 6 onde a tabela dizia 5.

A causa: `provenance.workspace` carrega o caminho do workspace
([`src/broker.rs`](../src/broker.rs)), e ele entra no envelope, logo entra na contagem de bytes.
Um diretório temporário no macOS é `/var/folders/.../T/.tmpXXXXXX`, uns 55 caracteres; no Linux é
`/tmp/.tmpXXXXXX`, uns 15. Os ~40 bytes de diferença são 10 tokens, o bastante para caber um item
a mais e mover toda fronteira de orçamento.

Reproduzido localmente antes de corrigir, com `TMPDIR=/tmp`: a falha é idêntica à do CI,
`budget 600: left: 6, right: 5`. `redact_workspace` não ajuda — ele só afeta o recurso de status,
não o envelope.

### Por que passou por dois merges

O `master` ficou vermelho em `b9e9385` (merge da #10) e `b3a20a5` (merge da #11). O CI de PR das
duas passou porque **o script que conduziu a pilha tratava "nenhum check pendente e nenhum
falhando" como verde** — e quando só o check do CodeRabbit existia e o job `build` ainda não tinha
sido criado, essa condição era verdadeira. Ele mesclou antes de o build rodar. O erro é de processo,
não do repositório, mas fica registrado porque explica dois commits vermelhos no histórico.

### O que os valores-ouro tinham de errado, além da plataforma

Investigando, o defeito é mais fundo que o caminho do tempdir: **aquela tabela não testava
propriedade alguma.** Ela registrava o que saía, folga inclusa. Três tentativas de substituí-la por
uma propriedade real mostraram por quê:

1. **"Pedir exatamente `estimated_tokens` deve mostrar o mesmo"** — não detecta nada. O `finish`
   recalcula `estimated_tokens` com a serialização autoritativa, então o viés se auto-cancela.
2. **"A folga é menor que o menor item"** — falha no código correto. O budgeter entra em ordem de
   prioridade, e o menor item de todos pode já estar dentro.
3. **"A folga é menor que o menor item omitido"** — também falha no código correto, e aqui está o
   achado: **o encaixe não é maximal, por construção.** O `budget::finish` escreve a escrituração
   (`shown`, `omitted` e a frase de `next_step`, que sozinha custa ~23 tokens) **depois** das
   decisões de encaixe, então sobra sempre espaço do tamanho desse bloco.

### O que ficou

O teste afirma o que é verdade e é independente de máquina:

- `estimated_tokens <= budget` — o contrato, garantido pelo `finish`
- `shown` nunca cai quando o orçamento cresce
- `shown + omitted` é o total
- **a folga é menor que o item omitido mais barato mais o bloco de escrituração**, com as duas
  quantidades medidas na própria execução, sem constante registrada

**Sensibilidade medida**, injetando viés no `added()` e verificando que o teste falha: pega desvio
de **3 bytes por entrada ou mais**, e não pega 1 nem 2. Isso está escrito no teste, não implícito.
Um desvio desse tamanho também não pode quebrar o contrato de orçamento: o `finish` remede com a
serialização autoritativa e estoura entradas até caber, então drift custa **uma entrada, nunca
estouro**. Foi essa a checagem que faltou no D-099 — lá eu registrei valores e os vi passar, sem
nunca provar que o teste detectava desvio.

Verificado sob `TMPDIR=/tmp` (curto, como no Linux) e sob um `TMPDIR` de 144 caracteres: passa nos
dois.

### Verificação

243 verdes no build padrão e 256 com `online`, as mesmas contagens — nenhum teste novo, o existente
foi reescrito. Clippy e fmt limpos nas duas features. Só `tests/broker.rs` muda; nenhuma linha de
produção foi tocada, porque o defeito era do teste e não do `budget.rs`.
## D-101 — Proposta para o item 4: o ripwire por evento de hook

Item 4 do [D-096](#d-096--gargalos-de-arquitetura-medidos-e-os-dois-primeiros-corrigidos), o único
que sobrou em aberto depois do
[D-100](#d-100--itens-7-e-10-medidos-e-recusados-e-os-números-do-d-096-ao-d-099-refeitos-em-release).
A proposta está em
[`spec/plan/xtd/proposta-ripwire-por-evento-de-hook.md`](plan/xtd/proposta-ripwire-por-evento-de-hook.md).
**Nada implementado**: o item envolve superfície de segurança nova e decisão de PRD, então vira
documento antes de virar código.

### Medido

Em release, com um dublê de `ripwire --mcp` em Python que responde na hora, mediana de 15
execuções depois de aquecimento: `user-prompt-submit` 43,0 ms, `post-tool-use` 43,0 ms, `stop`
42,6 ms.

**Os três custam o mesmo, e é o achado.** Com o dublê instantâneo não há trabalho de ripwire na
conta: os 43 ms são overhead fixo de subida, e nada nele depende do evento. Decomposto: 2,6 ms para
subir o `ripwire-broker`, 19,4 ms para `ripwire --version` (um processo inteiro descartado),
~19 ms para `ripwire --mcp` mais o handshake, ~2 ms de broker.

**Não medido, e por isso não afirmado:** o custo do ripwire real, que não está no PATH desta
máquina. Os 19,4 ms de cada subida são startup do **Python**; um ripwire em Rust subiria em poucos
milissegundos, mas indexa a cada subida, o que o dublê não faz. O número real por evento é
desconhecido; o que ficou estabelecido é que ~38 dos 43 ms são as duas subidas de processo.

Uma primeira medição deu 146,9 ms para `user-prompt-submit` contra ~50 ms dos outros. Era artefato
de cache frio — foi o primeiro do laço. Fica registrado porque a diferença de 3x parecia um achado
sobre o evento e não era.

### O fato que reenquadra o item

Um `install` padrão escreve **as duas coisas**: o servidor MCP em `.mcp.json` e os hooks em
`.claude/settings.json`. E o `BrokerServer` guarda `broker: Mutex<Option<Arc<Broker>>>`
([`src/mcp.rs`](../src/mcp.rs)), mantido pela sessão inteira, com ripwire filho vivo e aquecido.

Então já existe um broker de vida longa com ripwire quente, ocioso entre chamadas de tool,
**enquanto cada evento de hook sobe um broker e um ripwire novos ao lado dele**. O item 4 não é
necessariamente "construir um daemon" — é "deixar de duplicar um processo que já está lá".

### Cinco opções, e a que a proposta recomenda

| opção | ganho | superfície nova | risco |
| --- | --- | --- | --- |
| B — não subir um processo só para ler a versão | 19,4 ms/evento no dublê; um processo a menos sempre | nenhuma | baixo |
| E — reduzir o número de eventos | ataca o `N`, que é o que escala | nenhuma | médio, de produto |
| A — não fazer nada | — | nenhuma | zero |
| C — socket para o servidor MCP | quase todo o overhead | socket, autenticação, dois caminhos | **alto, de segurança** |
| D — daemon próprio | igual a C | tudo de C mais ciclo de vida | o mais alto |

A recomendação é **fazer B como item próprio** — um processo a menos por evento, sem superfície
nova — e **medir o ripwire real antes de considerar C ou E**, porque toda a comparação repousa num
número que não tenho.

C e D são tratadas como mudança de PRD, não refactor: exigem autenticação do socket (sem ela,
qualquer processo do usuário pede contexto do workspace, e com `--online` pede **envio remoto**),
escopo por workspace canônico (errar vaza contexto entre repositórios), e ciclo de vida sob
[D-050](#d-050--limite-de-memória-do-ripwire-por-supervisor). E qualquer uma das duas **reabre o
[D-064](#d-064--cache-diagnóstico-e-integração-proposta)**, cuja justificativa para hooks offline é
exatamente que o hook é um processo curto com consentimento por processo.

### Verificação

Nenhuma mudança de código. A sonda de medição e o dublê foram descartados. As âncoras do documento
novo para o changelog e os cinco caminhos de fonte que ele cita foram validados.

---

## D-103 — Uma nota não custa mais um item que já foi evidência

Pedido do usuário depois do [D-102](#d-102--o-teste-ouro-do-d-099-era-dependente-de-plataforma-e-deixou-o-master-vermelho):
revisar os outros testes-ouro que pudessem ter o mesmo defeito.

### A varredura

Em vez de ler teste por teste, o suíte inteiro foi rodado nas duas features variando exatamente o
que quebrou o CI — o comprimento do caminho — com `TMPDIR` de 4 e de 164 caracteres.

| classe | resultado |
| --- | --- |
| dependência de comprimento de caminho | **1 teste** |
| asserções exatas em `shown` / `omitted` / `budget_tokens` | derivam de constantes de configuração ou de fixtures; seguras |
| comprimentos comparados com literal | são limites (`<=`), não valores gravados |
| relógio real | 1 teste, `#[ignore]` e documentado para rodar à mão em release |
| tempo virtual (`start_paused`) | corretos; um afirma `Duration::ZERO`, exato por construção |

Nenhum outro teste-ouro da forma que quebrou no D-102.

### O único achado não era fragilidade de teste

`a_cut_item_never_reaches_the_model` falhava com caminho de workspace acima de ~136 caracteres. O
caminho **não é a causa**: ele só desloca quais orçamentos entram no caso ruim. O defeito existe em
qualquer plataforma, e o teste estava certo.

Reproduzido sem `TMPDIR`, com broker e modelo novos por orçamento:

| orçamento | itens no envelope | notas | item que foi evidência e saiu |
| --- | --- | --- | --- |
| 500 | 3 | 0 | `src/auth.py#login` |
| 600 | 4 | 0 | `docs/auth.md#Authentication decision` |
| 700 | 6 | 0 | `tests/test_auth.py#test_login` |

O mecanismo: `attach_notes` monta os prompts a partir de `included`, que é `env.items` **depois** do
`fill`. Em seguida `budget::add_notes` estoura primeiro as notas e **depois os itens**. Um item cujo
corpo já foi enviado ao modelo local sai do envelope.

E o detalhe que fecha o diagnóstico: nesses casos **todas** as notas foram descartadas e ainda assim
itens foram estourados. Se as notas saem, o envelope volta ao tamanho que já cabia — então o item
não foi sacrificado por uma nota, e sim pela limitação `notes_omitted`, a frase que **diz** que as
notas não couberam.

### A correção proposta tinha um furo, e mudou

A proposta original era "só acrescentar `notes_omitted` se ela couber sem estourar item". Com o
código na frente isso troca o defeito por **silêncio**: descartar a limitação faz o envelope omitir
notas sem dizer, contra o princípio de nunca descartar em silêncio, e contra PRD 10.2 #1, que manda
sempre manter as limitações.

O que os números mostram é que o envelope estoura por **menos de uma limitação**. Então a correção é
**reservar esse espaço antes do encaixe**, não descartar depois.

### `budget::notes_reserve()`

Duas frases são escritas **depois** das decisões de encaixe, e nenhuma é contabilizada enquanto as
entradas são encaixadas:

- `next_step`, que o `finish` escreve quando já sabe quantas entradas foram omitidas;
- a limitação `notes_omitted`, que o `add_notes` escreve mesmo quando nenhuma nota cabe.

É a mesma assimetria registrada no [D-102](#d-102--o-teste-ouro-do-d-099-era-dependente-de-plataforma-e-deixou-o-master-vermelho):
o encaixe não é maximal porque o `finish` escreve escrituração depois. A reserva mede as duas na
**forma mais larga alcançável** — no máximo `MAX_GROUPS` notas, e `next_step` contando entradas que
`MAX_BUDGET_TOKENS` limita — em vez da mais larga representável. Reservar para dígitos inalcançáveis
custaria itens de graça: com `usize::MAX` a reserva dava 75 tokens, com o limite real dá **66**.

A reserva **só se aplica quando há summarizer configurado**. Sem ele o `add_notes` nunca roda, e o
excesso do `next_step` não custa item a ninguém porque nada é acrescentado depois dele.

### O custo, medido

Varredura de 91 orçamentos de 300 a 1200, comparando com e sem summarizer:

| | |
| --- | --- |
| orçamentos sem custo | 73 |
| orçamentos que perdem 1 item | 18 |
| pior caso | 2 itens |

Todos na faixa apertada (310 a 640). A partir de ~700 não há custo, porque todos os itens do
fixture já cabem. **Em troca, nenhum corpo de item vai ao modelo local para depois ser descartado do
envelope.**

### Testes

Um teste novo, **vermelho por asserção antes** da correção:
`a_note_never_costs_an_item_that_was_already_evidence` varre sete orçamentos, com broker e modelo
novos em cada um para que os prompts não acumulem, e afirma que nenhuma referência que apareceu como
evidência num prompt está ausente do envelope. Falhava no orçamento 500 com `src/auth.py#login`.

O `a_cut_item_never_reaches_the_model`, que era o teste que denunciou o defeito, **passa agora
também com `TMPDIR` de 164 caracteres** — a correção curou a causa, não o sintoma.

### Verificação

244 verdes no build padrão e 257 com `online` (eram 243 e 256; +1 teste). Suíte inteiro verde nas
duas features sob `TMPDIR` de 4 e de 164 caracteres. Clippy e fmt limpos. Sondas removidas e a
visibilidade de `budget`, aberta para medir, devolvida.

---

## D-104 — Decisão dos itens 2 e 5: recusado e feito

As duas decisões que o [D-096](#d-096--gargalos-de-arquitetura-medidos-e-os-dois-primeiros-corrigidos)
deixou em aberto foram delegadas ao implementador. Ambas foram relidas no código antes de decidir,
não a partir do resumo de quem as propôs.

### Item 2 — recusado

O lever era pré-checar `(mtime, size)` e só re-hashear se mudassem: um `stat` custa 1,3 µs contra
~993 µs de leitura e sha256 num arquivo de 384 KiB, 240x menos.

**A releitura do código decide o caso.** `is_fresh` ([`src/online/reader.rs`](../src/online/reader.rs))
não compara conteúdo: ele chama `snapshot()`, que faz **a travessia de elegibilidade inteira** e
depois o hash. Um precheck por `stat` curto-circuitaria as duas coisas.

O que se perderia não é precisão de hash, é **elegibilidade**. Um `.gitignore` editado para excluir
o arquivo não muda o `mtime` nem o tamanho **do arquivo**: o precheck diria "fresco" e o broker
enviaria ao provider remoto um arquivo que as regras de ignore agora excluem. Elegibilidade é a
fronteira de consentimento (§23.6) — isso é um furo no consentimento, não uma troca de exatidão por
velocidade.

E o custo que se economizaria não está no caminho crítico: o guarda roda no máximo 48 vezes por
discovery (`max_candidates` 16 + `lookahead_max` 32), a ~182 µs cada, contra a ida e volta HTTP ao
Jev que ele protege, que custa ordens de magnitude mais. Otimizar 240x no lado barato de uma chamada
de rede é otimizar o lado errado.

**Nenhum código mudou por este item.**

### Item 5 — feito, e o número do D-096 estava errado

O D-096 reportou que o fan-out dos `edit_check` levava `context_after_edit` de 241 para 45 ms, 5,3x.
**Medido em release, o fan-out só dos checks dá 1,6x**, e a aritmética explica por quê: com 5
símbolos a chamada são 11 idas e voltas — 1 de `situational_awareness`, 5 de `edit_check`, 5 de
`impact` — e mexer só nos checks a deixa em 7. O laço de `impact` continuava sequencial e passava a
dominar. O 5,3x publicado no D-096 não se sustenta.

Se a leitura do RF-14 permite chamadas concorrentes, ela vale igual para o `impact`, que também é
independente entre símbolos e limitado pelo mesmo `max_edit_checks` — um símbolo só chega lá se o
próprio check dele voltou `changed`. Com os dois laços em fan-out a chamada são **3 idas e voltas,
independentemente do número de símbolos**:

| RTT | símbolos | sequencial | só os checks | os dois | fator |
| --- | --- | --- | --- | --- | --- |
| 5 ms | 5 | 74,9 ms | 47,4 ms | **18,9 ms** | 4,0x |
| 20 ms | 5 | 240,4 ms | 150,6 ms | **65,8 ms** | 3,7x |
| 50 ms | 5 | 569,1 ms | 362,6 ms | **156,6 ms** | 3,6x |

O custo ficou plano: 18,9 ms com 5 símbolos contra 20,5 ms com 2. Medido em release, e o ganho é
ligado a RTT, então não depende do build ([D-100](#d-100--itens-7-e-10-medidos-e-recusados-e-os-números-do-d-096-ao-d-099-refeitos-em-release)).
Isso importa porque `context_after_edit` é o caminho do `PostToolUse`, que dispara **por edição** —
a dimensão que escala num turno ([D-101](#d-101--proposta-para-o-item-4-o-ripwire-por-evento-de-hook)).

### O que o RF-14 exige, e o que o meu comentário dizia que exigia

O comentário que eu havia deixado em `src/broker.rs` afirmava que "RF-14 (D-049) exige que um
cancelamento não deixe trabalho upstream a mais em voo". **O [D-049](#d-049--cancelamento-pelo-cliente-e-status-que-não-trava)
não diz isso.** Ele trata de o cancelamento ser respeitado: o future é descartado por um
`tokio::select!`, a tool registra `outcome: "cancelled"` com as chamadas upstream já concluídas, e
nada novo é pedido depois. Nada ali limita quanto já estava em voo.

Com o fan-out, as chamadas saem **antes** do cancelamento, nunca depois. O RF-14 continua valendo.
O que muda é o **desperdício** quando um cancelamento chega no meio: até `max_edit_checks` (5)
respostas que ninguém lê, em vez de uma. São chamadas ao ripwire na mesma máquina, então o
desperdício é CPU local — **nunca uma requisição remota**, porque a etapa semântica não passa por
aqui ([D-060](#d-060--gate-por-rota-proposta)).

### O teste, e um limite dele que vale dizer

`a_cancelled_call_stops_its_upstream_work_and_is_recorded` afirmava a **lista exata** de chamadas,
`["situational_awareness", "edit_check"]`, o que só valia porque os checks corriam um por vez. Passou
a comparar o que estava em voo no instante do cancelamento com o que existe depois dele — o
requisito de verdade — mais um limite: os checks em voo são no máximo os símbolos pedidos.

Foi confirmado **verde no código sequencial** antes do fan-out, como caracterização.

**O limite honesto:** neste teste o `edit_check` está retido, então o código sequencial também não
emitiria mais chamadas de qualquer forma. A asserção "nada depois do cancelamento" tem pouca força
aqui; os dentes deste teste estão no `outcome: "cancelled"`, nas chamadas upstream registradas e no
"o broker continua servindo". Reescrever a asserção para o requisito é mais fiel que a lista exata,
mas não a torna forte, e vale dizer isso em vez de deixar parecer que torna.

### `futures-util`

Declarada como dependência direta. Ela **já estava** no grafo do build padrão, trazida pelo
`rust-mcp-sdk` via `futures`, então declarar não acrescenta nada à árvore. O CA-10 foi rodado
explicitamente: `the_build_has_no_network_stack` passa.

### Verificação

244 verdes no build padrão e 257 com `online`, as mesmas contagens — nenhum teste novo, um
reescrito. Clippy e fmt limpos nas duas features. Sonda de medição removida.

---

## D-105 — A versão do ripwire deixa de custar um processo por evento de hook

Item 4 do [D-096](#d-096--gargalos-de-arquitetura-medidos-e-os-dois-primeiros-corrigidos), fechado
na **opção B** da proposta em
[`spec/plan/xtd/proposta-ripwire-por-evento-de-hook.md`](plan/xtd/proposta-ripwire-por-evento-de-hook.md),
por escolha do usuário. O ripwire foi instalado em `~/.local/bin` (versão **0.6.5**), o que destravou
a medição que o [D-101](#d-101--proposta-para-o-item-4-o-ripwire-por-evento-de-hook) declarava como
bloqueio — e ela derruba a tese central daquela proposta.

### O ripwire real contra o dublê

O D-101 mediu com um dublê de `ripwire --mcp` em Python, porque o binário não estava no PATH:

| | dublê Python | ripwire real |
| --- | --- | --- |
| `ripwire --version` | 19,4 ms | **3,6 ms** |
| `user-prompt-submit` | 43,0 ms | **19,4 ms** |
| `post-tool-use` | 43,0 ms | **34,0 ms** |
| `stop` | 42,6 ms | **222,0 ms** |

> **Corrigido no [D-106](#d-106--uma-rajada-de-edições-é-uma-pergunta-não-uma-por-edição):** os `34,0 ms` de `post-tool-use` acima são o caminho de retorno antecipado — o placeholder do fixture não foi substituído, então o arquivo editado não resolvia dentro do workspace. O custo real é ~40 ms editando texto e ~99 ms editando código.

O D-101 concluiu: "os três custam o mesmo, e é isso que importa — os 43 ms são overhead fixo de
subida". **Não se sustenta.** Com o ripwire real os três custam coisas muito diferentes e o `stop`
custa 5x o mais barato. O que domina é o **trabalho do ripwire**, não a subida: o gate de conclusão
faz várias chamadas upstream e o ripwire trabalha de verdade em cada uma.

### A rota que a proposta sugeria não existe

A proposta oferecia duas formas para B: ler a versão do handshake MCP que já acontece, ou cachear. A
primeira **não é possível**: o `rust-mcp-sdk` 2.0.0 não expõe o `Implementation` do servidor ao
cliente — `server_details()` existe no lado servidor. É o mesmo obstáculo que o
[D-049](#d-049--cancelamento-pelo-cliente-e-status-que-não-trava) encontrou com o id JSON-RPC.

### O que foi feito

`SessionState` guarda a última leitura com o **stamp do binário** — caminho resolvido, tamanho e
mtime. Cada evento de hook é um processo novo, então sem isso cada um sobe um ripwire inteiro só
para ler `--version` e jogar fora. O campo entra como `#[serde(default)]`, o padrão já usado ali, e
um arquivo de estado anterior a esta entrada continua carregando — verificado.

**Não é hash de conteúdo, e o motivo é aritmético:** hashear vários megabytes custaria mais que os
3,6 ms do processo que se quer evitar.

**Por que `(mtime, size)` aqui e não no `is_fresh`:** no [D-104](#d-104--decisão-dos-itens-2-e-5-recusado-e-feito)
o mesmo atalho foi recusado porque lá ele pularia a reverificação de **elegibilidade**, que é a
fronteira de consentimento (§23.6). Aqui o que se protege é o `check_version`, um guarda de
**compatibilidade** — os fixtures foram gravados de 0.6.4 em diante. Errar custa uma string de
versão obsoleta em `provenance` e uma checagem de compatibilidade obsoleta até a sessão seguinte,
depois de alguém trocar o binário no meio da sessão. Não é a mesma coisa, e a distinção está escrita
no código.

Um binário que não pôde ser stampeado nunca é lembrado: um `ripwire` ainda não instalado é relido na
próxima vez, jamais cacheado como `"unavailable"`.

### O ganho entregue

| evento | antes | depois | ganho |
| --- | --- | --- | --- |
| `user-prompt-submit` | 19,4 ms | 17,0 ms | 2,4 ms (12%) |
| `post-tool-use` | 34,0 ms | 33,0 ms | 1,0 ms (3%) |
| `stop` | 222,0 ms | 218,9 ms | 3,1 ms (1,4%) |

> **Corrigido no [D-106](#d-106--uma-rajada-de-edições-é-uma-pergunta-não-uma-por-edição):** os `34,0 ms` de `post-tool-use` acima são o caminho de retorno antecipado — o placeholder do fixture não foi substituído, então o arquivo editado não resolvia dentro do workspace. O custo real é ~40 ms editando texto e ~99 ms editando código.

A proposta prometia **45% do total**, número que era artefato do startup do Python. O real é de 1,4
a 12%. Vale por remover um processo inteiro por evento, com código pequeno e testado, mas o valor é
modesto e não faz sentido apresentá-lo como mais que isso.

### O que a medição decide sobre as outras opções

- **C (socket para o servidor MCP) e D (daemon próprio): recusadas.** A justificativa das duas era
  que a subida de processo dominava. Ela é ~3 a 5 ms de 17 a 219 ms. Comprariam pouco e custariam
  socket autenticado, escopo por workspace canônico e ciclo de vida sob
  [D-050](#d-050--limite-de-memória-do-ripwire-por-supervisor), além de reabrir o
  [D-064](#d-064--cache-diagnóstico-e-integração-proposta). A medição que era o bloqueio resolveu o
  caso, e resolveu **contra** elas.
- **E (reduzir eventos): a única que sobra com ganho grande.** O `stop` a 219 ms e o `post-tool-use`
  a 33 ms **por edição** são trabalho real do ripwire. Nada mais nesta proposta ataca isso. Continua
  decisão de produto sobre PRD 8.4.

### Efeito colateral da instalação: os testes que se pulavam agora rodam

Os testes com `require_ripwire!` retornavam cedo quando o binário faltava, o que os fazia **passar
vazios**. Com o 0.6.5 no PATH: **zero pulados, todos verdes**. Os fixtures gravados batem com a saída
real do ripwire 0.6.5, o que até aqui era suposição.

### Testes

Dois novos, no seam do binário real (`tests/cli.rs`), com um dublê em Python que conta cada
`--version` — portanto rodam no CI, que não tem ripwire:

- `a_second_hook_event_does_not_ask_ripwire_for_its_version_again` — **vermelho antes**, 2 leituras
  onde deve haver 1.
- `a_swapped_ripwire_is_read_again` — a invalidação. **Provado que tem dentes**: enfraquecendo a
  comparação do stamp para só o caminho, ele falha. Um cache cuja invalidação não é testada erra em
  silêncio.

### Verificação

246 verdes no build padrão e 259 com `online` (eram 244 e 257; +2 testes), com o ripwire real no
PATH e nenhum teste pulado. Clippy e fmt limpos nas duas features. Um arquivo de estado anterior a
esta entrada carrega sem erro.

---

## D-106 — Uma rajada de edições é uma pergunta, não uma por edição

Opção E da proposta do item 4
([`spec/plan/xtd/proposta-ripwire-por-evento-de-hook.md`](plan/xtd/proposta-ripwire-por-evento-de-hook.md)),
a única que o [D-105](#d-105--a-versão-do-ripwire-deixa-de-custar-um-processo-por-evento-de-hook)
deixou com ganho grande, por escolha do usuário.

### A medição que decidiu a forma

Doze edições de arquivos de código numa sessão, com ripwire 0.6.5 real:

| | |
| --- | --- |
| edições que produziram injeção | **1 de 12** |
| custo por evento | ~99 ms |

O `PostToolUse` **já** faz todo o trabalho — `context_after_edit`, com as chamadas upstream — e só
então chama `has_news` e devolve `Ok(None)` quando nada é novidade. Onze dos doze eventos gastaram
~99 ms de trabalho de ripwire e jogaram o resultado fora.

### E uma correção do D-105

O [D-105](#d-105--a-versão-do-ripwire-deixa-de-custar-um-processo-por-evento-de-hook) publicou
`post-tool-use` a 34 ms. **Era o caminho de retorno antecipado.** O fixture aponta para
`__WORKSPACE__/a.txt` e eu o passei por stdin sem substituir o placeholder, então o arquivo editado
não resolvia dentro do workspace, `files` ficava vazio e o handler retornava antes de qualquer
chamada upstream. Medido de novo com o placeholder substituído: **~40 ms editando um `.txt` e ~99 ms
editando código**. É o segundo caso desta série em que um fixture não substituído me deu um número
errado.

### Por que coalescer por tempo, e não das outras duas formas

A proposta listava três formas para E. As outras duas foram descartadas com razão:

- **"Só edições que mudam elegibilidade"** não é calculável sem fazer a chamada — é a chamada que
  diz se há novidade.
- **"Pular quando o conjunto de arquivos não cresceu"** perde novidade **para sempre**: um arquivo
  editado vinte vezes nunca voltaria a ser relatado, e a vigésima edição pode ter introduzido um
  risco.

A janela por tempo é a única com **perda limitada**: os arquivos nomeados enquanto a janela está
aberta são guardados e viajam com a próxima resposta, então uma novidade atrasa no máximo uma edição
mais a janela — e o `Stop` roda o gate de conclusão sobre a árvore inteira de qualquer forma.

### Como ficou

Na primeira edição a resposta sai normalmente e o instante é marcado. As edições seguintes dentro de
`edit_interval_ms` não perguntam nada: os arquivos entram em `held_edits` no estado da sessão. Passada
a janela, a próxima edição pergunta com os arquivos dela **mais os guardados**, e a lista é limpa.
`MAX_HELD_EDITS` (32) limita o acúmulo; uma rajada maior relata as mais recentes, e o `Stop` cobre o
resto.

`--edit-interval-ms N` configura a janela; **`0` devolve o comportamento anterior**, uma resposta por
edição. O padrão é **1000 ms**, e esse número é juízo, não medição: as edições chegaram a ~100 ms uma
da outra, então 1000 ms coalesce cerca de dez. A cadência real de um agente em uso não é algo que eu
possa medir aqui.

**O relógio é lido no `hook::run`, na fronteira do processo, nunca dentro do `handle`.** O `handle`
recebe `now_ms: Option<u64>` e `None` significa nunca coalescer, então os 37 testes que dirigem o
`handle` direto seguem intactos e nenhum passa a depender de tempo real — a lição do
[D-102](#d-102--o-teste-ouro-do-d-099-era-dependente-de-plataforma-e-deixou-o-master-vermelho).

### Medido depois

| | sem coalescência | com o padrão | |
| --- | --- | --- | --- |
| rajada de 12 edições | 1169 ms | **278 ms** | 4,2x |
| turno inteiro, com `Stop` | 1537 ms | **611 ms** | 2,5x |

### O que a medição não prova

Nas duas corridas da sonda o número de injeções foi **0 em ambas**, então ela **não demonstra** que a
novidade sobrevive à coalescência — 0 para 0 não diz nada sobre isso. O que está verificado é o
mecanismo: um teste afirma que o arquivo guardado durante a janela viaja com a resposta seguinte, e o
`Stop` roda sempre. Apresentar os 4,2x como se também provassem preservação de novidade seria errado.

### A troca, explícita

Isto **muda comportamento observável** e vem ligado por padrão: depois de uma edição, se a anterior
foi respondida há menos de um segundo, o agente não recebe contexto agora. Ele recebe na próxima
resposta, com o arquivo incluído, ou no gate do `Stop`. É matéria de PRD 8.4, e está aqui por decisão
do usuário; `--edit-interval-ms 0` reverte.

### Testes

Dois novos, **vermelhos antes** (o campo `now_ms` não existia):

- `edits_inside_the_window_share_one_upstream_ask` — duas edições 100 ms depois da primeira não são
  respondidas e **não custam chamada upstream nenhuma**.
- `an_edit_past_the_window_is_answered_again_and_carries_what_was_held` — passada a janela a pergunta
  acontece, e o `files` do `situational_awareness` contém o arquivo que tinha sido guardado.

### Verificação

248 verdes no build padrão e 261 com `online` (eram 246 e 259; +2 testes). Clippy e fmt limpos nas
duas features. Os campos novos do estado entram como `#[serde(default)]`, então um arquivo de estado
anterior continua carregando.

---

## D-107 — CI endurecido: dois jobs, e quatro promessas viram portas

Fatia A de [`spec/plan/xtd/proposta-pbt-e-ci-cd.md`](plan/xtd/proposta-pbt-e-ci-cd.md), que nasce nesta
mesma decisão a partir de [`spec/prompt/ci-cd.md`](prompt/ci-cd.md). Os quatro pontos que a proposta
deixava para aprovação foram aprovados pelo usuário; este registro diz o que cada um virou.

### O ponto de partida

O workflow era um job `build` com quatro passos: `cargo build`, `cargo test`, e os mesmos dois com
`--features online`. **Sem `fmt`, sem `clippy`, sem `permissions`, sem `--locked`, sem timeout, sem
`concurrency`, actions por tag mutável.** E o `master` **não tinha proteção de branch nenhuma** —
`GET /branches/master/protection` devolvia 404. A porta que o D-102 descreve como frágil não era
frágil: não existia.

### Medido antes de exigir

Nada aqui foi ligado na esperança de que passasse. Cada controle foi rodado na árvore primeiro:

| controle | resultado antes de ser exigido |
| --- | --- |
| `forbid(unsafe_code)` + `deny(clippy::print_stdout, clippy::dbg_macro)` | `clippy --all-targets --locked -- -D warnings` limpo nas **duas** features |
| porta do CA-10 (`cargo tree -e normal`) | default: zero de `reqwest`/`secrecy`/`rustls`/`hyper`; com `online`: 18 linhas |
| guarda de fixture sintética | zero acertos em `tests/fixtures/` |
| `--locked` | `Cargo.lock` em sincronia |

### O que o workflow passa a ter

- **Dois jobs, `default` e `online`.** O `default` roda `fmt --all --check`, `clippy --all-targets
  -D warnings`, os testes, a porta do CA-10 e a guarda de fixture. O `online` roda clippy e testes
  com a feature. O build default **continua tendo de passar sem pilha de rede** (CA-10), e agora
  isso é verificado por máquina, complementando o teste `the_build_has_no_network_stack` que já
  existia — que **não** foi duplicado.
- **`permissions: contents: read`** no topo. Sem isso o workflow herda o padrão do
  repositório/organização, que pode ser `write-all`.
- **Actions por SHA completo:** `actions/checkout@3d3c42e` (v7.0.1) e
  `taiki-e/install-action@4cef141` (v2.87.21). Tag é mutável, SHA não.
- **`persist-credentials: false`** no checkout, para o `GITHUB_TOKEN` não ficar no `.git/config`
  ao alcance dos passos seguintes.
- **`--locked` em todo comando cargo.** O `Cargo.lock` é versionado e o CI podia resolver versões
  que ninguém testou.
- **`timeout-minutes: 20` por job.** O suíte sobe subprocessos, tem um ripwire falso que dorme 30 s,
  supervisores de memória e processos vigia; job sem timeout pendura o runner.
- **`concurrency` com `cancel-in-progress`** por ref.
- O gatilho **continua `pull_request`**, nunca `pull_request_target`: PR de fork não recebe segredo.

### `nextest`, com uma ressalva honesta

Os testes passam a rodar por `cargo nextest run`. **O `nextest` não roda doctests** — este crate não
tem nenhum, então nada se perde, mas fica dito para o dia em que tiver. O filtro para os testes de
propriedade (`-E 'test(/^prop_/)'`) está documentado no workflow como comentário e **ainda não é um
passo**, porque `proptest` só entra na fatia C. Apresentá-lo como pronto seria mentira.

### Os quatro pontos aprovados

1. **Visibilidade:** `markup` vai a `pub` com doc de "interno, sem promessa de estabilidade";
   `normalize`, `router`, `budget` e `dedup` ficam privados e são exercitados pela costura pública.
   **Aprovado, mas não implementado aqui** — é a fatia E.
2. **Nomes dos jobs:** `default` e `online`, e a proteção de branch **nesta mesma entrega**
   (adiante). Um comentário no workflow diz que renomear um job é decisão, não edição, porque
   renomear remove a porta em silêncio.
3. **Política de pin do dependabot:** `rust-mcp-sdk = "=2.0.0"` é exato de propósito e só sobe por
   decisão registrada no changelog, nunca por bump automático. Vale a partir de agora; o
   `dependabot.yml` em si é a fatia B.
4. **Revisão obrigatória no `master`:** a pergunta da proposta era se ela passa a ser exigida, e
   **eu a registro como não exigida**, com a razão. Exigir uma aprovação bloquearia o único padrão
   de merge em uso — o autor não pode aprovar o próprio PR, e todo PR desta série foi mesclado pelo
   próprio autor com o CI verde. Ligar isso sem um segundo revisor humano pararia o trabalho.
   **Fica explícito em vez de implícito, que era o pedido**; inverter é um ajuste de configuração,
   não de código.

### `.gitignore`

`.env` e `.envrc` entram. O produto já trata `*.env` como nome sensível
(`SENSITIVE_EXTENSIONS`, [D-089](#d-089--revisão-de-segurança)), mas o repositório não os ignorava,
então um arquivo local criado por engano era commitável.

### O que **não** entrou, de propósito

- **Cache de build.** O prompt o trata como opcional e alerta que restaurar no `main` um cache
  gravado por branch de PR é o caminho clássico de envenenamento. O suíte leva poucos minutos; não
  vale a superfície.
- **`deny.toml` e `dependabot.yml`** — fatia B. O `advisories` do `cargo-deny` consulta uma base
  viva e pode nascer vermelho por um crate transitivo, então ele entra **agendado no `master`, não
  bloqueando PR**.
- **SBOM e `harden-runner`** seguem opcionais, como a proposta diz.

### Proteção de branch

Criada nesta entrega, depois de os dois jobs rodarem uma vez para que os nomes existam: `default` e
`online` como status checks obrigatórios no `master`, com `strict` ligado.

### Verificação

`fmt` limpo, clippy limpo com `-D warnings` nas duas features, e as duas portas de shell rodadas na
árvore. 248 testes no build default e 261 com `online`, sem mudança — esta fatia não toca código de
produto além dos dois atributos de lint.

---

## D-108 — Cadeia de suprimentos: `cargo-deny` agendado e dependabot

Fatia B de [`spec/plan/xtd/proposta-pbt-e-ci-cd.md`](plan/xtd/proposta-pbt-e-ci-cd.md).

### O desconhecido que eu tinha apontado resolveu-se verde

A proposta dizia que o `advisories` era "o único desconhecido real", porque consulta uma base viva e
pode nascer vermelho por um crate transitivo. Instalei o `cargo-deny` 0.20.2 e rodei antes de
versionar qualquer configuração:

| seção | resultado |
| --- | --- |
| `advisories` | **ok**, zero entradas ignoradas |
| `bans` | ok, com 4 avisos de duplicata (abaixo) |
| `licenses` | falhava só por falta de allowlist; verde com as 8 entradas deste arquivo |
| `sources` | ok, tudo de crates.io |

### E derrubou uma afirmação minha

A proposta afirmava, na seção que eu apresentei como verificada: **"Nenhum crate duplicado em duas
versões."** É falso. O `cargo-deny` encontra **quatro** — `base64`, `getrandom`, `syn` e
`windows-sys`. Meu pipeline de conferência era

```
cargo tree --prefix none | awk '{print $1}' | sort -u | awk '{print $1}' | sort | uniq -d
```

que deduplica nome+versão e **só então** procura linhas repetidas — não podia achar nada, por
construção. É a mesma classe de erro da função de slug que primeiro me disse que 98 de 98 âncoras
estavam quebradas: a ferramenta de verificação estava errada, não o objeto verificado. As quatro são
pins transitivos, não acionáveis daqui, e ficam em `warn`.

### Um achado de licença que se dissolveu ao ser lido

O `cargo deny list` reporta **`LGPL-2.1-or-later`** no grafo, o que num crate MIT é o tipo de coisa
que para o trabalho. Lido: `r-efi 6.0.0` é `MIT OR Apache-2.0 OR LGPL-2.1-or-later`. O `list`
**decompõe expressões `OR`**, então o LGPL é uma das três opções e o braço MIT nos satisfaz — não há
obrigação de copyleft. O crate ainda por cima só entra em target UEFI. Mesma história com `BSL-1.0`
(`ryu` é `Apache-2.0 OR BSL-1.0`).

Nenhum dos dois entra na allowlist, e o `deny.toml` diz por escrito **por que não**, para ninguém
"consertar" um alarme futuro alargando a lista.

### A allowlist é exata, não generosa

Oito entradas, exatamente o que está no grafo hoje: `MIT`, `Apache-2.0`,
`Apache-2.0 WITH LLVM-exception` (o braço de exceção do `wasi` é expressão distinta para o
casador), `ISC` (a metade `online`: ring, rustls, untrusted), `Unicode-3.0` (a pilha ICU sob o
`idna`), `Unlicense` (`ignore`, `walkdir`, `memchr`), `BSD-3-Clause` (`subtle`, licença única) e
`CDLA-Permissive-2.0` (`webpki-roots`, licença única). Cada uma com o crate que a exige em
comentário, para que alargar a lista apareça como decisão no diff.

`sources` ficou em **`deny`** para registro e git desconhecidos, não em `warn`: algo fora do
crates.io é pergunta de cadeia de suprimentos, não aviso.

### Agendado no `master`, nunca em PR

Novo workflow `supply-chain.yml`, job **`cargo-deny`** — deliberadamente **não** chamado `default`
nem `online`, que são os checks obrigatórios criados no
[D-107](#d-107--ci-endurecido-dois-jobs-e-quatro-promessas-viram-portas) e não podem ser confundidos
com este. Roda por `schedule` semanal, por `workflow_dispatch`, e em push no `master` **restrito aos
caminhos** `deny.toml`, `Cargo.lock`, `Cargo.toml` e o próprio workflow — assim um `deny.toml` ruim
é pego pelo commit que o escreve, sem transformar deriva de base de advisories em falha do autor do
PR.

O `cargo-deny` é instalado **sem pin de versão**, de propósito: o objetivo do job é ver a base de
advisories de hoje com a ferramenta de hoje. As duas actions seguem pinadas por SHA.

### Dependabot, e a política de pin explícita

`cargo` e `github-actions`, semanal. **`rust-mcp-sdk` está em `ignore`**: o `=2.0.0` é exato de
propósito — a data de protocolo stateless foi validada contra um ripwire real
([D-002](#d-002--compatibilidade-de-protocolo-sdk--ripwire)) e a versão que ele reporta faz parte do
guarda de compatibilidade ([D-105](#d-105--a-versão-do-ripwire-deixa-de-custar-um-processo-por-evento-de-hook)).
Sobe por decisão registrada aqui, nunca por bump automático. Era o ponto 3 aprovado pelo usuário.

O ecossistema `github-actions` existe justamente por causa do D-107: pinar por SHA troca uma tag
mutável por uma congelada, e sem alguém propondo a atualização o pin envelhece.

### Verificação

`cargo deny --all-features check`: as quatro seções **ok**, 4 avisos de duplicata. `cargo deny check`
(só features default): as quatro **ok**. Os dois YAML validados por parser, não por leitura. Nenhum
código de produto tocado — 248 e 261 testes seguem iguais.

---

## D-109 — Primeiras propriedades, e um vazamento de credencial que elas fecharam

Fatia C de [`spec/plan/xtd/proposta-pbt-e-ci-cd.md`](plan/xtd/proposta-pbt-e-ci-cd.md): `proptest` como
dev-dependency, o alvo `tests/props.rs`, e as propriedades de P0.7, P0.5, P0.8 e P0.9. **P0.6 veio
junto**, fora da ordem da proposta, porque `decision.rs` é vizinho de `response.rs` e as duas
propriedades se escrevem com o mesmo material.

### O achado que justifica a fatia: `redact::remote_text` vazava a credencial

O controle é de confidencialidade — é a última barreira antes de texto remoto chegar a status, log ou
agente. O código fazia, nesta ordem:

1. filtrar o texto para ASCII imprimível e espaço;
2. `clean.replace(secret, "[redacted]")`.

**Se o segredo carrega qualquer caractere não-ASCII, o passo 1 o apaga do texto, e então o passo 2
procura uma forma que não está mais lá.** Com `secret = "ab\u{a9}cd"`, a saída era
`"denied: abcd at edge"` — quatro dos cinco caracteres da credencial, em claro, exatamente onde o
módulo promete que nada passa.

O teste de exemplo que já existia cobria o caso **inverso** (um caractere de controle dentro do
*texto*, com segredo ASCII, que funciona). A direção que faltava nunca tinha sido testada.

A propriedade `remote_text_never_carries_the_secret` acha e **encolhe** para
`secret = "\u{ae}a 0!"`. Ela ficou **vermelha antes** da correção e verde depois, provado revertendo
só o `redact.rs` e rodando de novo. O caso encolhido virou também teste dirigido em
`tests/online_units.rs`, porque uma semente de regressão pode ser apagada e um teste com nome não.

A correção filtra o **segredo** do mesmo jeito que o texto e substitui essa forma. Pode
**super-redigir** — um segredo `a\u{a9}b` também remove um `ab` comum do texto — e isso está
comentado no código: é a direção segura para um controle de confidencialidade, e o texto em questão
é mensagem de erro remota, não algo que alguém parseia.

### Dois achados que eram das minhas propriedades, não do código

Vale distinguir, porque contar os dois como defeito do produto seria inflar o resultado.

1. **Subnormal.** Afirmei que uma probabilidade válida volta bit-exata. `1.591213237000899e-308`
   volta `1.5912132370008993e-308`.
2. **E nem um double normal volta bit-exato:** `0.45623431892261956` volta
   `0.4562343189226195`. O `serde_json` decodifica float de forma aproximada a menos que a feature
   `float_roundtrip` esteja ligada.

O segundo é fato do sistema e fica registrado: **`parse_answers` não promete round-trip exato.** A
deriva é de **1 ULP**, está no decodificador de JSON e não no validador, e só mudaria uma decisão
para uma probabilidade a 1 ULP de `ADMISSION` ou `SELECTION` — as comparações estritas toleram isso e
nenhum classificador responde nessa resolução. **Ligar a feature para comprar exatidão onde 1 ULP não
pode importar foi recusado.** A propriedade passou a afirmar "dentro de 1 ULP e dentro da faixa", que
ainda pega regressão real: truncamento, arredondamento para duas decimais, ler o campo errado.

### E três propriedades que abortaram por desperdício, não por falha

Com `PROPTEST_CASES=4096`, três abortaram com **"Too many global rejects"** — o `proptest` desiste em
1024 rejeições, **mesmo tendo 1857 sucessos**. A causa era minha: `prop::num::f64::ANY` mais um
`prop_assume!` de "fora da faixa" descarta quase todo caso, e `joined`/`cut` independentes geram
`cut >= len` na maioria das vezes.

Reescritas para **gerar por construção** em vez de filtrar: um `prop_oneof!` com NaN, ±infinito e as
duas faixas fora de `[0,1]`; e `prop_flat_map` tirando o corte do próprio comprimento da string.
Zero rejeições, e a propriedade do segredo passou a construir deliberadamente a classe que vazou —
núcleo ASCII imprimível mais um caractere que o filtro remove — em vez de gerar strings arbitrárias e
esperar acertar.

### O filtro do CI, corrigindo o comentário que o D-107 deixou

O [D-107](#d-107--ci-endurecido-dois-jobs-e-quatro-promessas-viram-portas) deixou como comentário
`-E 'test(/^prop_/)'`. **Está errado para este repositório:** os testes são nomeados como frases
(`a_note_never_costs_an_item_that_was_already_evidence`), e renomear tudo para carregar um prefixo
custaria mais do que compra. O filtro passa a ser por alvo, `-E 'binary(props)'`, e deixa de ser
comentário: virou passo, com `PROPTEST_CASES=4096`, que custa **~9 s** porque este alvo só tem
funções puras.

### Semente de regressão

O caminho do arquivo de regressões é fixado explicitamente
(`FileFailurePersistence::Direct("tests/props.proptest-regressions")`). Sem isso o `proptest` procura
um `lib.rs`/`main.rs` acima do teste — que nunca existe para um alvo de integração — e avisa no log a
cada corrida.

As duas sementes que ficaram das minhas propriedades defeituosas foram **apagadas**: as estratégias
mudaram de forma, e semente velha reinterpretada contra estratégia nova é ruído. Nenhum arquivo é
versionado nesta entrega porque não há falha pendente; a regra de versioná-lo segue valendo para
quando houver.

### Uma nota de processo: pela terceira vez o instrumento estava errado

O comando com que eu ia declarar a fatia verde era

```
cargo clippy --all-targets --locked -q -- -D warnings 2>&1 | tail -3 && echo "clippy ok"
```

O status de um pipeline é o do **último** comando, então o `tail` sempre devolve 0 e o `echo`
imprimia "ok" com o clippy falhando — havia um `unused_assignments` real em `props.rs`. É o terceiro
caso desta série: a função de slug que disse que 98 de 98 âncoras estavam quebradas, o pipeline de
duplicatas do [D-108](#d-108--cadeia-de-suprimentos-cargo-deny-agendado-e-dependabot), e agora este.
**O padrão é meu, não do repositório**, e a correção é sempre a mesma: checar o código de saída em
vez de ler a saída.

### Verificação

**271** testes no build default e **284** com `online` (eram 248 e 261): 22 propriedades mais o teste
dirigido do vazamento. `fmt` limpo, clippy limpo com `-D warnings` nas duas features — conferido pelo
código de saída — e `cargo deny --all-features check` com as quatro seções ok.

---

## D-110 — Fatia D: doze propriedades, e uma afirmação do prompt que não se sustenta

Fatia D de [`spec/plan/xtd/proposta-pbt-e-ci-cd.md`](plan/xtd/proposta-pbt-e-ci-cd.md): P0.4 (lotes de
requisição), P0.10 (linha de comando), P0.13 (injeção de prompt), P1.1 (`Retry-After`) e P1.2
(ordenação de candidatos).

**Nenhum defeito de produto nestas cinco superfícies.** Elas passaram como estavam, e isso é
resultado, não anticlímax — o vazamento do [D-109](#d-109--primeiras-propriedades-e-um-vazamento-de-credencial-que-elas-fecharam)
mostrou que quando há defeito as propriedades acham.

### A afirmação do prompt que é falsa

O [`spec/prompt/ci-cd.md`](prompt/ci-cd.md), no P0.4, pede como propriedade: *"a concatenação dos
lotes mais os `too_large` é exatamente a entrada, **na ordem**"*.

**Não se sustenta.** Um item que não cabe nem sozinho vai para `too_large` **onde ele ocorre**, então
as duas listas se intercalam: com o terceiro item grande demais, os lotes carregam `[1,2,4]` e o
`too_large` carrega `[3]`, e concatenar dá `[1,2,4,3]`, que não é a entrada. Escrever a propriedade
como o prompt pede a faria falhar por estar errada, não por o código estar.

O que vale, e o que está afirmado: **cada lista é subsequência da entrada** (nenhuma reordena) **e as
duas juntas são exatamente o multiconjunto da entrada** (nada se perde nem se inventa).

Também precisei afrouxar uma cláusula — com razão registrada no teste. No `source_selection`, um
lote pode passar de `EVIDENCE_BATCH_BYTES` **quando tem um único item**: o `batches` tem uma escapada
explícita (`n == 0`) porque recusar o item sozinho jogaria fora evidência que a requisição ainda
consegue carregar. A propriedade afirma `n == 1 || text <= EVIDENCE_BATCH_BYTES`.

### `local::wrap`, extraído para o controle ser alcançável

O escapamento do P0.13 vivia dentro do `format!` de `local::prompt`, que sobe um broker e um ripwire.
Uma propriedade não alcançava isso, e reimplementar o escape no teste testaria a minha cópia, não o
código. Extraí `pub fn local::wrap(task, &Envelope) -> String`, e `prompt` passou a chamá-la — mesma
razão da decisão de visibilidade do `markup`, com a diferença de que aqui é **função nova num módulo
já público**, não mudança de visibilidade.

A propriedade é forte por construção: **a região do payload não contém nenhum `<` nem `>`**, então
não há caso a caso a analisar, e há exatamente uma ocorrência de `CONTEXT_OPEN` e uma de
`CONTEXT_CLOSE` — inclusive quando o texto de repositório é literalmente `</ripwire-broker-context>`.

### Provado que as propriedades mordem, por mutação

"Passou" não é evidência de que uma propriedade detecta a deriva que afirma. Duas mutações dirigidas,
revertidas em seguida:

| mutação | resultado |
| --- | --- |
| tirar o `.replace('<', "\u003c")` do `wrap` | **pega** — `a raw < reached the payload` |
| inverter a chave de ordenação para `(rank, priority)` | **pega** — `(3, 0) before (0, 1)` |

### Correções menores encontradas ao escrever

- **`ServeArgs` não tem `budget_tokens`.** Escrevi a propriedade de ida-e-volta contra ele por
  inércia; `budget_tokens` é campo por requisição na chamada de ferramenta, não flag de processo. O
  round-trip usa `--ripwire-max-rss-mb`, `--incremental` e `--redact-workspace`.
- **O comentário de `RankedPath.rank` estava impreciso.** Dizia "posição do primeiro item do caminho
  na saída do ripwire", mas o `enumerate()` roda **depois** do filtro de docs, então é a posição entre
  os itens que chegam. Não é defeito — só a ordem relativa importa, e filtrar a preserva — mas o
  comentário agora diz isso.
- Confirmei por sonda que `--online` fora do `serve` é recusado nos três comandos de um disparo
  (`doctor`, `hook`, `prompt`), como o prompt afirma, e a afirmação virou propriedade.

### Verificação

**283** testes no default e **296** com `online` (eram 271 e 284): +12 propriedades. Com
`PROPTEST_CASES=4096`, os 34 testes do alvo `props` levam **~20 s** — subiu de ~9 s, o que é o preço
de P0.4 e P1.2 gerarem coleções. `fmt` limpo e clippy limpo com `-D warnings` nas duas features,
conferido pelo código de saída e não pela saída, depois de um `manual_range_contains` real meu.

---

## D-111 — Fatia E: o leitor tolerante derrubava o processo por aninhamento

Fatia E de [`spec/plan/xtd/proposta-pbt-e-ci-cd.md`](plan/xtd/proposta-pbt-e-ci-cd.md): a decisão de
visibilidade aprovada, P0.12 (`markup::parse`) e P0.11 (invariantes do orçamento pela costura
pública).

### O achado, pior que um panic

`content` e `element` se chamam, então aninhamento é **recursão de pilha**. Sondado antes de escrever
qualquer propriedade:

| entrada | resultado |
| --- | --- |
| `"<a>".repeat(1_000)` | parseia |
| `"<a>".repeat(10_000)` | **`fatal runtime error: stack overflow`, SIGABRT** |

Estouro de pilha **não é panic capturável**: o `catch_unwind` não salva, o processo morre. Num `serve`
de vida longa lendo o stdout de outro processo, isso é negação de serviço a partir de entrada de fora
do processo — exatamente a classe que o P0.12 existe para fechar, e um grau acima dos dois panics do
[D-091](#d-091--revisão-do-repositório-e-correções-de-robustez).

`MAX_DEPTH = 64` fecha: passado o teto, um `<` é lido como **texto** em vez de aberto como elemento.
Os payloads reais do ripwire aninham meia dúzia de níveis, então 64 está muito acima do legítimo e
muito abaixo do que qualquer pilha nota. O custo é estrutura perdida num documento aninhado além do
que o ripwire escreve, e está comentado no código.

**Provado que o teto sustenta peso:** com `MAX_DEPTH` em 10 000 000 o teste dirigido **aborta com
SIGABRT**; com 64, passa. É por isso que o teto é constante e não comentário.

### E a propriedade pegou a minha própria regressão em minutos

O primeiro corte do conserto usava `rest[1..]` para garantir progresso no branch de texto. Isso
**fatia no meio de um caractere multibyte** e entra em panic — `start byte index 1 is not a char
boundary; it is inside 'é'`. A mesma classe de defeito que o D-091 consertou, reintroduzida por mim,
no próprio patch que fechava o aninhamento, e achada pela propriedade antes de sair da máquina. O
branch agora avança pelo **primeiro caractere**, não pelo primeiro byte.

### A decisão de visibilidade, executada

`markup` passa a `pub mod` com doc dizendo que é interno e **não carrega promessa de estabilidade**.
`normalize`, `router`, `budget` e `dedup` ficam privados, como aprovado. O `markup` é o único dos
cinco que lê bytes de fora do processo, e o achado acima é a justificativa: fuzzá-lo por um
`FakeUpstream` teria significado que cada caso atravessa spawn, JSON-RPC e normalização — e um
documento com 10 000 níveis provavelmente nunca teria sido gerado.

### P0.11 pela costura pública, e três correções ao meu próprio teste

A propriedade **não repete** o
`the_shaped_envelope_never_exceeds_its_budget_and_grows_with_it`, que já cobre teto, monotonicidade,
`shown + omitted` e folga. Ela acrescenta a consistência do bookkeeping (`truncated ⟺ omitted > 0`,
`next_step ⟺ truncated`, `shown` conta o que está lá) e que **limitações nunca são descartadas**.

Três vezes a propriedade nasceu sem valor e eu só descobri **mutando o código**:

1. **A cláusula das limitações era `0 == 0`.** O fixture não produzia limitação nenhuma. Passei a
   injetar `dropped_positive` e `capped` para ter seis.
2. **Com uma limitação só, ainda era vacuosa.** Limitações ordenam primeiro, então uma é contabilizada
   com o envelope quase vazio e cabe em qualquer orçamento legal. Precisa de várias.
3. **E o gerador nunca chegava à fronteira.** `256..=100_000` uniforme praticamente não sorteia
   256–500, que é a única região onde a cláusula morde: com o invariante quebrado de propósito e
   sorteio uniforme, 32 casos **não pegaram nada**. Agora é `prop_oneof!` pesado no piso (6:2:1).

Depois das três, as duas mutações são pegas: `truncated = true` sempre, e limitação sujeita ao
orçamento.

### E um achado sobre o produto que saiu disso

Com seis limitações e o orçamento no piso, o envelope reporta **348 tokens contra 256 pedidos**. Não
é defeito — limitações nunca são cortadas (PRD 10.2 #1), e o próprio
[`spec/prompt/ci-cd.md`](prompt/ci-cd.md) enuncia a ressalva, que eu havia omitido da propriedade.
Vale registrar que **a tensão é alcançável no `MIN_BUDGET_TOKENS` com uma resposta realista**, não só
em teoria: um agente que pede o mínimo sobre uma resposta muito truncada recebe 36% além do que pediu.
A propriedade afirma `estimated ≤ budget` **ou** `shown == 0`.

### Verificação

**287** testes no default e **300** com `online` (eram 283 e 296). `fmt` limpo e clippy limpo com
`-D warnings` nas duas features, conferido por código de saída. O alvo `props` com 4096 casos:
**~21 s**.

Nota de processo: o arquivo `tests/props.proptest-regressions` entrou no
[D-110](#d-110--fatia-d-doze-propriedades-e-uma-afirmação-do-prompt-que-não-se-sustenta) **sem eu
revisá-lo antes de commitar**, contra a regra que eu mesmo escrevi na proposta. Revisado agora: duas
sementes das corridas de mutação, sintéticas, sem caminho nem nada com cara de credencial. Ficam.

---

## D-112 — Fatia F: duas fronteiras de segurança fuzzadas, e quatro testes meus que não testavam nada

Fatia F de [`spec/plan/xtd/proposta-pbt-e-ci-cd.md`](plan/xtd/proposta-pbt-e-ci-cd.md): P0.1 (guarda de
workspace), P0.2 (política de elegibilidade) e P0.3 (unidades de evidência), em alvo próprio
`tests/props_fs.rs` porque cada caso faz E/S.

**Nenhum defeito nas duas fronteiras de segurança.** O guarda de traversal e a política de
elegibilidade passaram como estavam. O valor desta fatia está quase todo no que a mutação revelou
sobre os meus próprios testes.

### Quatro asserções minhas que não testavam nada

Cada uma passava. Cada uma foi exposta **quebrando o código de propósito** e vendo que o teste
continuava verde.

| o que eu afirmei | por que não valia | como ficou |
| --- | --- | --- |
| `!rel.contains("..")` | `"...."` é um **nome de arquivo** legítimo; só `Component::ParentDir` sobe. Falhava por a asserção estar errada, não o guarda | asserção sobre **componentes**, não substring |
| "uma listagem nunca oferece arquivo recusado" | `files_in` é **listador, não porta**: oferece nomes, e o `snapshot` decide — o chamador no `coordinator` já diz isso. Falhava em `.env` | afirma o limite que existe: o que a listagem oferecer, só elegível pode ser **lido** |
| a tabela de arquivos recusados | **nenhum caso isolava `sensitive_name`**: `.env` também é oculto, e `id_rsa`/`key.pem` também trazem marcador de chave privada. Removendo `sensitive_name` inteiro, a tabela **seguia verde** | entrou `service.key`, nome sensível com conteúdo inócuo e não oculto |
| cobertura das unidades sob `if !units.is_empty()` | o guarda dispensava a asserção exatamente quando a unidade perdida era **a única**. Removendo `out.extend(open)`, nada falhava | por caso, sem guarda — e o caso vazio tratado à parte |

A terceira é a mais séria: era defesa em profundidade escondendo um teste cego. Três controles
independentes recusavam os mesmos arquivos, então a tabela media o resultado e não o controle que eu
pensava estar medindo.

E a quarta rendeu um fato que eu tinha suposto errado: **um arquivo vazio é elegível**, snapshota com
digest de nenhum byte, e tem zero unidades.

### As mutações, todas pegas depois

| mutação | resultado |
| --- | --- |
| `resolve_existing` devolve o caminho lexical, sem resolver symlink | **pega** — o caminho por `out/` (symlink para `/etc`) é aceito e o oráculo o resolve fora da raiz |
| `sensitive_name` sempre `false` | **pega** — `service.key: expected eligible=false, got Ok(...)` |
| linhas de símbolo ignoradas | **pega** — `no unit starts at symbol line 2` |
| a última unidade aberta descartada | **pega** — `a non-empty file produced no unit` |

### As regras de segurança do próprio suíte, cumpridas

Duas destas propriedades geram **caminhos** e perguntam a um guarda de traversal, então: raiz sempre
em `tempfile::TempDir`; **nenhum caminho gerado é criado, escrito ou removido** — string gerada só é
*perguntada*; os arquivos são feitos à mão em nomes fixos; nada gerado é executado; e onde o conteúdo
é gerado (o `is_fresh` e as unidades), o **caminho é fixo e o valor gerado é o conteúdo**. Tamanhos
com teto muito abaixo de `MAX_READ_BYTES`.

O oráculo do P0.1 é o que o prompt pede: quando o caminho aceito existe, ele tem de
**`canonicalize` de volta para dentro da raiz**. É essa cláusula que pega a fuga por symlink, e a
raiz de teste tem um symlink para `/etc` de propósito — lido nunca, escrito nunca.

### No CI

Passo próprio, `-E 'binary(props_fs)'`, **sem** `PROPTEST_CASES=4096`: a contagem (48) está no
arquivo, porque cada caso escreve arquivos. O alvo inteiro leva **0,24 s**, então o custo é
desprezível e a separação existe pelo motivo certo — não misturar um alvo que faz E/S com um que roda
milhares de casos.

### Verificação

**294** testes no default e **307** com `online` (eram 287 e 300). `fmt` limpo e clippy limpo com
`-D warnings` nas duas features, conferido por código de saída depois de um `unused import` real meu.

---

## D-113 — Fatia G: o escalonador, e a quarta vez que o instrumento era o problema

Fatia G e última de [`spec/plan/xtd/proposta-pbt-e-ci-cd.md`](plan/xtd/proposta-pbt-e-ci-cd.md): P1.3, o
escalonador com o `FakeClassifier` que já existia. **Nenhum defeito.**

### O que a propriedade afirma

Sobre misturas geradas de jobs e configurações, com tempo pausado: o teto de requisições em voo
(RF-ONLINE-08) **observado pelo próprio classificador**, o orçamento de requisições contando toda
tentativa, nada de id inventado, e — a que custa mais para acertar — **uma resposta nunca migra para
a pergunta de outro job** quando as respostas voltam fora de ordem. Cada item é roteirizado com uma
probabilidade própria, senão todos compartilhariam um valor e qualquer troca passaria.

O teste terminar é a asserção de ausência de deadlock.

### Duas afirmações minhas que não valiam

1. **"Todo job submetido aparece no relatório."** Falso, e não é defeito: `unfinished` é documentado
   como jobs **admitidos** e nunca respondidos, então um job ainda na fila quando o escalonador para
   no `request_limit` não está em lista nenhuma — nunca foi admitido. Eu afirmei uma promessa que o
   relatório não faz, o mesmo erro do `files_in` no
   [D-112](#d-112--fatia-f-duas-fronteiras-de-segurança-fuzzadas-e-quatro-testes-meus-que-não-testavam-nada).
   O que vale é a direção de segurança: **um job fora da contabilidade só é aceitável enquanto o
   relatório se declara incompleto**, porque ausência nunca pode ser lida como resposta (PRD §23.2).

2. **`report.requests <= request_limit` sozinho não vê subcontagem.** Fazer o contador parar de
   incrementar o mantém abaixo de qualquer limite para sempre — e aí o limite nunca para nada. A
   propriedade passou a comparar com o **oráculo**: `report.requests == fake.calls()`, o que o
   classificador realmente viu.

### As quatro mutações, todas pegas

| mutação | resultado |
| --- | --- |
| teto de voo + 2 | **pega** — `2 requests in flight against a ceiling of 1` |
| `report.requests += 0` | **pega** pelo oráculo — `the report counts 0, the classifier saw 1` |
| respostas invertidas antes do `JobResult` | **pega** — `came back with another item's answer` |
| `incomplete()` devolvendo `false` | **pega** — `jobs [2, 3, 4, 5] are unaccounted for and the report calls itself complete` |

### E a nota que importa mais que a fatia

A quarta mutação eu **declarei não pega, e estava errado: ela nunca compilou.** Usei
`return false; #[allow(unreachable_code)] …`, e atributo em expressão é instável — o `cargo test`
falhou com `error[E0658]`, e o meu `grep` por uma mensagem específica não distingue "o teste passou"
de "nada compilou".

É a **quarta vez nesta série** em que o instrumento de verificação, não o objeto verificado, era o
defeituoso: a função de slug que disse que 98 de 98 âncoras estavam quebradas, o pipeline de
duplicatas do [D-108](#d-108--cadeia-de-suprimentos-cargo-deny-agendado-e-dependabot), o
`clippy | tail -3 && echo ok` do
[D-109](#d-109--primeiras-propriedades-e-um-vazamento-de-credencial-que-elas-fecharam), e agora este.
Todas as quatro têm a mesma forma: **eu li a saída em vez de checar o código de saída.**

E isso teve consequência: eu já havia mudado o gerador de `request_limit` "para consertar" a mutação 4,
sob diagnóstico errado. A mudança continua justificada pelos próprios méritos — medido nos casos
gerados, 8 jobs com limite 1 deixam 6 nunca admitidos, enquanto um sorteio uniforme largo termina
quase tudo e a cláusula não dispara —, mas **a razão que eu havia escrito no comentário era falsa** e
foi corrigida antes do commit.

### A proposta está cumprida

Todas as sete fatias: A ([D-107](#d-107--ci-endurecido-dois-jobs-e-quatro-promessas-viram-portas)),
B ([D-108](#d-108--cadeia-de-suprimentos-cargo-deny-agendado-e-dependabot)),
C ([D-109](#d-109--primeiras-propriedades-e-um-vazamento-de-credencial-que-elas-fecharam)),
D ([D-110](#d-110--fatia-d-doze-propriedades-e-uma-afirmação-do-prompt-que-não-se-sustenta)),
E ([D-111](#d-111--fatia-e-o-leitor-tolerante-derrubava-o-processo-por-aninhamento)),
F ([D-112](#d-112--fatia-f-duas-fronteiras-de-segurança-fuzzadas-e-quatro-testes-meus-que-não-testavam-nada))
e G. Dois defeitos de produto achados, os dois de segurança: o vazamento de credencial do D-109 e o
abort por aninhamento do D-111.

### Verificação

**295** testes no default e **308** com `online` (eram 294 e 307). `fmt` limpo, clippy limpo com
`-D warnings` nas duas features conferido por código de saída, e `cargo deny --all-features check`
com as quatro seções ok.

---

## D-114 — O `sha2` 0.11 é recusado, e uma premissa minha estava errada

Primeira proposta do dependabot desde o
[D-108](#d-108--cadeia-de-suprimentos-cargo-deny-agendado-e-dependabot), e o primeiro teste da
política de pin que ele registrou: PR #20, `sha2` 0.10.9 → 0.11.0. **Fechada sem mesclar.**

### A premissa que eu havia afirmado, e que é falsa

Eu disse duas vezes ao usuário que o `sha2` 0.11 "mexe no que gera as chaves de cache" e que, se o
digest mudasse, "todo cache armazenado é invalidado de uma vez". **Não muda.** SHA-256 é SHA-256; a
versão do crate não altera o valor do hash.

Verificado, não deduzido: apliquei o bump, portei os sítios e rodei
`the_keys_are_stable_across_runs`, o teste-ouro do
[D-109](#d-109--primeiras-propriedades-e-um-vazamento-de-credencial-que-elas-fecharam) que fixa o hex
de `notes::key`. **Passa.** Então não há cache invalidado e nenhum arquivo de estado órfão — o
[`src/state.rs`](../src/state.rs) nomeia o arquivo de sessão pelo hash do id da sessão, e esse nome
continua idêntico.

Transformei "é um crate de hash" em "muda os hashes" sem conferir, e apresentei isso como o risco
central duas vezes. O teste-ouro que responde à pergunta existia desde o D-109.

### Os três fatos que decidem, medidos

1. **Não compila como está.** O 0.11 devolve `hybrid_array::Array` em vez de
   `generic_array::GenericArray`, e `Array` não implementa `LowerHex`: quebram **8** sítios de
   `format!("{:x}", …)` — `session`, `notes`, `state`, `summarizer`, `online::coordinator`,
   `online::reader`, mais dois em `tests/`. Com um helper de hex de três linhas compila. **O porte é
   mecânico e não é o obstáculo.**

2. **O obstáculo é que não compra nada.** O `rust-mcp-sdk 2.0.0` depende ele mesmo de `sha2 0.10.9`
   e de `hmac 0.12`:

   ```
   digest v0.10.7
   ├── hmac v0.12.1   → rust-mcp-sdk v2.0.0
   └── sha2 v0.10.9   → rust-mcp-sdk v2.0.0
   ```

   Subir o nosso direto **não remove** o 0.10 do grafo: **adiciona uma segunda cópia**. Passaríamos a
   compilar duas implementações do mesmo hash, com duas versões de `digest`, `block-buffer` e
   `crypto-common`. As duplicatas que o `cargo-deny` reporta vão de **4 para 9**. E o
   `rust-mcp-sdk = "=2.0.0"` é exato por decisão
   ([D-002](#d-002--compatibilidade-de-protocolo-sdk--ripwire),
   [D-108](#d-108--cadeia-de-suprimentos-cargo-deny-agendado-e-dependabot)), então **o `sha2` sai do
   0.10 junto com o SDK, não antes dele.**

3. **Não há advisory empurrando.** `cargo deny check advisories` está limpo no 0.10.9. É higiene de
   versão, não segurança.

### A decisão

Recusado. Trocar uma versão de um crate de hash por duas, para não ganhar nada enquanto o SDK pinado
mantém a antiga, é andar para trás. **Revisitar quando o `rust-mcp-sdk` mover** — e aí o `sha2` sobe
no mesmo movimento, que é o que a política de pin do D-108 já dizia por outras palavras.

### O que **não** foi feito, e a consequência

Eu havia recomendado também adicionar `sha2` ao `ignore` do `dependabot.yml`, com o motivo, para o
mesmo PR não voltar toda semana. **Não foi pedido e não foi feito.** A consequência é concreta: o
dependabot vai propor de novo no próximo ciclo, e esta decisão não tem dente nenhum contra isso —
alguém terá de fechar à mão outra vez, olhando para este registro.

O contrapeso de ignorar, se um dia for feito, é que um bump de **segurança** do `sha2` também
deixaria de ser proposto. Isso está coberto: o `cargo-deny` **agendado no `master`** vê advisories
independentemente do dependabot, que é exatamente a razão de ele ter ido para o schedule e não para o
CI de PR no D-108.

### Nota de método, a quinta

Ao restaurar a árvore depois do experimento, escrevi `cargo build … | tail -2 && echo ok` e o "ok"
imprimiu **com o build falhando**: um pipeline devolve o status do último comando. Mesma forma dos
quatro casos já registrados (a função de slug, o pipeline de duplicatas do D-108, o
`clippy | tail -3` do D-109, a mutação que não compilava do
[D-113](#d-113--fatia-g-o-escalonador-e-a-quarta-vez-que-o-instrumento-era-o-problema)). E, pior, o
`git checkout -- Cargo.toml` restaurou **do índice**, que o experimento havia deixado com o 0.11
staged, então a árvore parecia restaurada e não estava. Resolvido com `git reset --hard HEAD` e
conferido por `if cargo …; then`, sem pipe.

### Verificação

Árvore de volta em `sha2 = "0.10"`, build e as duas suítes verdes (295 / 308), duplicatas de novo em
**4**, `cargo deny --all-features check` com as quatro seções ok. O experimento não deixou nada
atrás: nenhum arquivo de `src/` alterado, `Cargo.toml` e `Cargo.lock` idênticos ao `master`.

## D-115 — Diagrama de arquitetura versionado

Um diagrama da arquitetura do broker, gerado com o archify e versionado em
[`spec/diagrams/`](diagrams/):

- [`ripwire-broker.architecture.json`](diagrams/ripwire-broker.architecture.json): a fonte. É ela
  que se edita; o HTML é derivado.
- [`ripwire-broker.architecture.html`](diagrams/ripwire-broker.architecture.html): o artefato
  entregue, autocontido (SVG inline, tema claro/escuro, visões guiadas).

### O que ele mostra

O caminho principal `Agent host → MCP facade → Broker core → Read-only guard → Upstream client →
ripwire --mcp`, com stdio nas duas pontas; o modo automático (hook/prompt chamando o broker
in-process e gravando fingerprints no estado de sessão); e, tracejados, os dois enriquecimentos
opcionais: notas por modelo local e o coordenador semântico do `--online` falando HTTPS com o Jev.

Os fatos vêm do README e dos comentários de módulo (`//!`) de `src/`. Cada componente aponta para
os seus arquivos (17 referências), fixadas no commit `5daaf27` do repositório público; o archify
verificou que todos existem nessa revisão.

### Duas simplificações, nomeadas

1. O **Read-only guard** aparece como um passo do caminho principal. No código é o
   `guarded_call` de [`src/broker.rs`](../src/broker.rs), a única passagem para o ripwire: só
   verbos de leitura da allowlist ([D-014](#d-014--allowlist-e-validação-de-capabilities)) passam.
   É uma função do núcleo, não um processo nem uma camada separada.
2. O **`__supervise`** (limite de memória, [D-050](#d-050--limite-de-memória-do-ripwire-por-supervisor)) está
   dentro da caixa do Upstream client, não desenhado à parte.

### Um erro da primeira versão, apontado na revisão

A primeira versão chamava esse nó de **Workspace guard**, com a seta `paths`: todas as três
ferramentas pareciam passar pela verificação de caminhos. **Não passam.** O CodeRabbit apontou no
PR #27, e o código confirma: o [`src/workspace.rs`](../src/workspace.rs) só é aplicado em
`context_after_edit`, a `files` e `symbols`, antes de qualquer chamada upstream (CA-08).
`context_for_task` e `context_before_finish` não recebem caminhos do agente e não passam por ele.
O que toda chamada atravessa é a allowlist de verbos. O nó foi renomeado para o que é universal, e
a verificação de caminhos ficou no cartão de segurança, restrita a `context_after_edit`.

### Verificação

`validate --quality showcase`: 9/9 checagens do artefato, 0 erros e 0 avisos de composição.
`deliver`: especificação sha256 `25e8d8d0…` (7732 bytes), HTML `a7287595…` (720229 bytes), 17
referências de fonte verificadas. `visual-check` no Chrome: sem rolagem em 1440×900, 1600×1000,
1920×1080 e 2048×1320; menor texto projetado 6,6 px a 1440 (mínimo 6). As capturas e o recibo do `visual-check` não foram versionados:
são reproduzíveis a partir do HTML.

**Não é atualizado sozinho.** Uma mudança de arquitetura não quebra nada aqui; o diagrama envelhece
em silêncio. Quem mudar a topologia edita o JSON e roda de novo `deliver`.

## D-116 — Plano da avaliação A/B e de `session_hits` em uso real

Pedido do usuário: implementar os itens 1 (corpus A/B e barras, §16.2, §17 e §23.15) e 2
(medir `session_hits` em uso real, §21.3) da revisão de pendências. Pediu um plano, testes que
provem a falta antes e a solução depois, e o mínimo de impacto no resto. Plano em
[`spec/plan/plano-ab-e-session-hits.md`](plan/plano-ab-e-session-hits.md).

### O que não dá para entregar num commit

Os dois itens são **medições**. O commit entrega o instrumento; a medição continua com o usuário:

- o A/B real precisa dos três repositórios, de ≥ 30 tarefas e da autorização do gasto. Cada
  execução é uma sessão paga de agente;
- o `session_hits` real precisa de dias de hooks em uso. Nesta máquina, `hook-stats` encontrou
  **zero** sessões: os hooks não estão instalados aqui.

### Item 2: a medição era impossível, não só pendente

Cada evento de hook é um processo novo (D-030). O `metrics.session_hits` vive na memória do broker e
morria com o processo; o estado em disco (D-032) guardava as impressões digitais, mas não o
contador. O teste `session_hits_survive_across_hook_processes` mostrou isso em vermelho: o segundo
processo **contou** os hits (asserção da linha 827 passou até ali), e o estado não guardou nada.

- `SessionState.stats` (`#[serde(default)]`): `events`, `injections`, `delivered`,
  `session_hits` e `started_at`. Um estado antigo carrega com zeros.
- `hook::handle` soma a diferença de `Broker::session_hits()`, um getter novo e a única
  adição ao núcleo, para não duplicar a conta do broker.
- `delivered` conta só o que chegou ao modelo inteiro. Uma referência a algo já entregue é hit,
  não entrega.
- `ripwire-broker hook-stats [--json]` soma todas as sessões e mede a repetição **entre**
  sessões. Essa repetição é o que um cache persistente acrescentaria, e as impressões digitais já
  estavam em disco. Só contagens: nenhum caminho, símbolo, impressão digital ou id de sessão,
  nem o hash.
- Regra proposta para S3.15, **a decidir pelo usuário**: depois de ≥ 20 sessões, repetição
  entre sessões < 15% recusa o cache persistente, e ≥ 30% o põe no plano.

### Item 1: `ripwire-eval`, um segundo binário

- **Onde.** `ripwire_broker::eval` e `src/bin/ripwire-eval.rs`, com
  `default-run = "ripwire-broker"`. O broker não ganha subcomando; nada do `serve` ou dos hooks
  chama o módulo.
- **Braços.** `none`, `ripwire`, `broker` e `broker-online`. O online exige a chave e recusa
  antes de rodar qualquer coisa.
- **Agente.** Claude Code headless (`stream-json`) com `--strict-mcp-config
  --setting-sources project`. Sem isso, os hooks e MCPs globais deste ambiente (ripwire, graft)
  contaminariam o braço `none`. Uma **guarda de contaminação** lê o `system/init` e invalida a
  execução com servidor MCP não declarado, ou com o servidor do braço desconectado.
- **Extração do transcript.** Tokens e custo do `result`, chamadas por classe (busca, leitura,
  edição, MCP), bytes MCP, primeira edição e arquivos apresentados pelos envelopes do broker. Um
  transcript sem `init` ou `result` é **inválido**, nunca zero.
- **Pontuação.** Recall e precisão de arquivos por `git status` contra o patch de referência,
  posição do primeiro arquivo certo, testes de referência mostrados ou rodados, e correção pelo
  `check` da tarefa.
- **Barras.** §17.1–17.5 e §23.15.1–3, com bordas exatas (tolerância 1e-9) e `insuficiente`
  abaixo de 30 tarefas em 3 repositórios válidas nos dois braços comparados.

A fixture de transcript é **sintética**, escrita conforme a documentação do `stream-json`.
Gravar uma real exige uma chamada paga, e fica para a primeira rodada autorizada.

### Um vazamento achado ao montar a primeira tarefa

Para o teste de fumaça, montei uma tarefa a partir do histórico deste repositório: o `base` no
pai de `2a646f3` e a referência no próprio `2a646f3`. Ao escrevê-la ficou claro que o desenho do
plano (`git clone` local) levaria **todos** os branches, inclusive o commit da correção, para
dentro da cópia do agente. Um `git log --all` lhe daria a resposta. Isso invalidaria em silêncio
toda tarefa tirada de commits reais, que é justamente o jeito barato de montar o corpus.

O teste `the_agent_cannot_see_history_after_the_base` ficou vermelho (o agente de teste leu
`the reference fix`). A cópia passou a ser um `git init` com `git fetch` só do id do `base`: vêm o
commit e seus ancestrais, sem branch nem tag. O repositório de origem continua só lido.

### Provado que os testes mordem, por mutação

Doze mutações:

- **Seis pegas na primeira passada.** A soma dos hits, a contagem de injeções, a ordenação
  cronológica do `hook-stats`, a guarda de contaminação, a chamada da guarda no runner e o
  `result` ausente.
- **Três sobreviveram, e cada uma virou correção.**
  - `delivered` contando referências: nenhum teste injetava referências. Novo teste
    `a_reference_to_something_already_delivered_is_a_hit_not_a_delivery`.
  - Primeira edição × última: a fixture tinha uma edição só. Novo teste
    `the_first_edit_is_the_earliest_one`.
  - `EPS = 0`: **o instrumento estava errado**. O filtro `bars` não casava com
    `the_online_bar…`, o único caso em que `1 − 40/50` dá `0,19999…`. Com o filtro certo, pega.
- **As três, repetidas, foram pegas.**

### Nota de método, a sexta

Restaurar o arquivo mutado com `shutil.copy` + `move` devolveu um mtime **anterior** ao do build do
mutante. O cargo não recompilou, e um teste "falhou" no código correto, porque rodava o binário
mutante. Resolvido com `touch` nos fontes antes de cada verificação final. É o mesmo padrão dos
cinco casos anteriores: o instrumento mentindo de um jeito plausível.

### Impacto no resto

- As suítes existentes ficaram verdes **sem editar nenhum teste antigo**.
- `cargo tree -e normal` está byte a byte igual ao de antes, então o CA-10 está intacto. A guarda
  de fixture também passa.
- A saída dos hooks para o host não mudou; o arquivo de estado ganhou um objeto de contagens.
- `ripwire --quality-delta`: a complexidade 70 de `transcript::summarize` foi dividida em
  tratadores por evento. Os achados que bloqueiam e restam são `match` de enum para `&str`
  (`Arm::name`, `Verdict::label`) lidos como clones de `event_name` e `Status::as_str`, e
  funções de teste lidas como código morto: limitações da ferramenta, aceitas.

### Também visto, não mexido

Os links `plan-fases-2-3.md` e `plan-fases-4-5.md` do PRD apontam para `spec/`, mas os planos
estão em `spec/plan/`. Esses links estão quebrados desde antes desta mudança.

### O CI pegou o que a minha máquina escondia

A primeira execução do CI no PR #28 falhou em `the_agent_cannot_see_history_after_the_base`. O
commit da "correção" no repositório de teste dependia de uma identidade do git: a minha máquina
tem uma global, e o runner não tem. O `sample_repo` já passava `-c user.email`/`-c user.name`, e
o teste novo não. Agora passa também, e a suíte inteira roda verde com
`GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null`, a condição do runner. O runner do A/B
não faz commit e não precisa de identidade.

### Verificação

**315** testes no padrão e **328** com `online` (eram 295 e 308; 20 novos: 4 de hooks, 3 de CLI e
13 do A/B). Ignorados continuam 2 e 4. `fmt` limpo, clippy limpo com `-D warnings` nas duas
features, conferido por `if cargo …; then`, sem pipe.

## D-117 — O corpus real: três repositórios, e duas falhas de isolamento

O usuário escolheu os três repositórios do A/B: dois privados, aqui chamados **A** (Elixir/Phoenix)
e **B** (site Svelte/Vite), e este. O corpus tem **32 tarefas** tiradas de commits reais e mora
**fora de qualquer repositório**: enunciados, SHAs e testes ocultos descrevem código privado. Este
repositório, público, não recebe nada disso, e este registro chama os privados só de A e B.

| repositório | tarefas | com `check` validado | `vocabulary_diverges` |
| --- | --- | --- | --- |
| A (Elixir/Phoenix) | 12 | 12 | 6 |
| `ripwire-broker` (Rust) | 11 | 11 | 4 |
| B (Svelte/Vite) | 9 | 7 | 4 |

As 32 passam no `ripwire-eval check`. Das 30 com `check`, todas passam no `validate` com a
máquina parada; as outras duas são visuais e só medem custo e recall. O trabalho foi distribuído
entre três agentes, um por repositório, sob uma especificação comum (`ab-eval/SPEC.md`):
repositório de origem só leitura, nenhum agente pago, enunciados como issues que não entregam a
solução, e `check` que precisa distinguir base de fix.

### Isolamento, primeira falha: hooks versionados

O repositório A versiona `.claude/settings.json` com **hooks do graft** e plugins. O template padrão
do D-116 usava `--setting-sources project` e os carregaria em todos os braços, inclusive no `none`.
A guarda de MCP não perceberia, porque hook não é servidor MCP. Corrigido em três frentes:

- o template passa a `--setting-sources local`, que só lê `.claude/settings.local.json` (uma cópia
  nova nunca tem). Pela documentação, isso também deixa de fora o `CLAUDE.md` do projeto e o
  `.mcp.json`; o agente ainda pode lê-los, mas ninguém os injeta;
- `--include-hook-events` no template;
- a guarda invalida qualquer execução em que um hook rodou.

### Isolamento, segunda falha: outra ferramenta de contexto pelo shell

Desde 2026-09-20 o repositório A versiona `graft/`: cerca de 700 resumos e um `INDEX.md` que manda
rodar `graft ask`. O `graft` e o `ripwire` estão no PATH desta máquina, e pelo Bash nenhuma
listagem MCP os mostra.

- **A guarda nova** invalida uma execução que roda `graft` (em qualquer braço) ou `ripwire` (fora
  do braço `ripwire`).
- **O que não é pego:** o binário `ripwire-broker`, porque no próprio repositório rodá-lo é o
  trabalho, e um `rg ripwire`, que procura a palavra e não roda a ferramenta.
- **Prevenção:** as três tarefas cujo base tem `graft/` (app-10 a app-12) o removem no `setup`. A
  remoção acontece antes do agente e não conta como edição dele.

### O que o instrumento ganhou

- **`setup`, `teardown` e `env` por tarefa.** O repositório A precisa de `deps`/`_build` e de um
  banco por execução (`MIX_TEST_PARTITION=_{run}`). O que o `setup` deixa na árvore é subtraído das
  edições do agente. O `teardown` roda sempre que a cópia existe, mesmo quando o agente nem
  começou.
- **`fix` e os marcadores `{repo}`, `{fix}` e `{run}`.** Permitem testes ocultos: o `check` traz os
  testes do commit de referência depois que o agente termina.
- **`ripwire-eval validate`.** Exige que cada `check` falhe no base e passe no fix, e grava a saída
  de cada `setup` e `check` em `validate-logs/`. O `run` guarda a do `check` junto do transcript.
- **Diretórios temporários.** Usavam `Instant::now().elapsed()` no nome, que é sempre perto de
  zero; a unicidade dependia de um número do chamador, que no `validate` se repetia. Agora há um
  contador do processo.

### Um `check` que falha só por carga

A primeira validação do corpus inteiro deu as nove tarefas app-01 a app-09 como **falhando no
fix**. O agente que as montou tinha visto as doze passarem. Rodada à mão, app-01 passou (42
testes). Repetidas com a máquina parada, **as nove passaram**. Durante a rodada que falhou, eu
compilava e testava este crate em paralelo, e as tarefas que passaram (app-10 a app-12) rodaram
depois disso.

Há duas explicações, e **nenhuma está provada**, porque o `validate` daquela rodada descartava a
saída do `check` (é a lacuna que os logs acima fecham):

1. **Carga:** timeouts de conexão do Ecto sob CPU saturada.
2. **Outra sessão no mesmo Postgres:** ao conferir depois que os repositórios de origem estavam
   intactos, achei uma **outra sessão do Claude Code** ativa no repositório A havia mais de duas
   horas, com trabalho próprio no working tree (nada deste trabalho, e não mexi em nada). Se ela
   rodou a suíte durante a validação, as duas dividiram o mesmo Postgres, onde as migrações do A
   têm efeitos globais no cluster e já colidiram entre dois agentes deste trabalho. Para a rodada paga, a consequência é concreta: um `check` derrubado por
carga vira, em silêncio, "resposta errada" para aquele braço. Por isso a rodada roda em série, com
a máquina parada, **sem nenhuma outra sessão usando o Postgres ou o working tree do repositório A**
(o `setup` copia `deps` e `_build` de lá), e com os logs de `check` disponíveis para auditar cada
falha.

### Ressalvas do corpus, para a revisão dos enunciados

- **Nomes de interface.** Alguns enunciados nomeiam funções, constantes ou campos (rb-02, rb-03,
  rb-04, rb-07, app-10, app-12, land-01, land-02) porque os testes ocultos os importam. É contrato,
  não solução, mas encurta a busca.
- **Diagnóstico no enunciado.** rb-05 já entrega o diagnóstico. Isso vale igual para todos os
  braços, mas encolhe a diferença que o A/B mede: quanto menos o agente precisa procurar, menos
  importa quem o ajuda a procurar.
- **Testes que dependem da data.** Os do repositório A usam a data de hoje e janelas de meses:
  revalidar antes de rodar.
- **Concorrência no Postgres.** As migrações do repositório A têm efeitos globais no cluster: duas
  validações em paralelo já falharam com `tuple concurrently updated`. Uma execução por vez.

### Provado que os testes mordem

- **Mutações.** As oito mutações das partes novas foram pegas: a subtração do que o `setup` deixou,
  a falha do `setup`, o id em minúsculas, o `{run}` no `env`, a guarda de hooks, a guarda de
  ferramenta pelo shell, e o log do `check` no `validate` e no `run`.
- **Testes escritos junto com o código.** Os testes dos logs foram escritos sem rodar antes do
  código, então não houve vermelho; as mutações fizeram esse papel.

### Verificação

**320** testes no padrão e **333** com `online` (eram 315 e 328 no D-116; 5 novos no A/B).
`fmt` e clippy limpos nas duas features. O eval passa sem identidade git configurada
(`GIT_CONFIG_GLOBAL=/dev/null`), e `cargo tree -e normal` continua idêntico ao de antes do D-116.

## D-118 — Revisão do PR #29, e handoff

O usuário pediu o `handoff.md` publicado no `master`. O `master` é protegido (checks obrigatórios,
`enforce_admins`), então ele entra pelo PR #29, que leva o D-117, e o #29 é mesclado. Antes disso,
os três apontamentos do CodeRabbit no #29 foram conferidos contra o código. **Os três procediam.**

### 1. A guarda de shell era fácil de contornar, e acusava inocentes

O `programs()` do D-116 dividia a linha em `|`, `;` e `&` sem olhar aspas e tomava a primeira palavra
de cada pedaço. Isso dava dois tipos de erro:

- **Contaminação que passava.** `env graft ask`, `FOO=bar ripwire .`, `bash -c "graft ask"`,
  `command graft …` e `time nohup ripwire .`: o programa visto era `env`, `FOO=bar` ou `bash`, e a
  execução contaminada contava como limpa.
- **Falso alarme.** `rg "foo|graft ask"` virava um comando `graft`, e uma execução limpa seria
  invalidada.

Agora há um mínimo de análise de shell: os comandos são divididos só fora de aspas, as atribuições
`VAR=x` e os invólucros (`env`, `command`, `exec`, `nohup`, `time`, `nice`, `sudo`) são pulados, e o
`sh`/`bash`/`zsh -c '…'` é examinado por dentro. **Limite declarado no código:** uma substituição
`$(…)` dentro de aspas duplas não é examinada. A mesma análise serve à classificação de busca e
leitura, que também ganhou com as aspas.

### 2. Um `fix` que não é commit só aparecia na rodada

O `Corpus::validate` conferia o `base`, mas não o `fix`. Com um SHA errado, o `{fix}` do teste oculto
falharia em todos os braços, e a falha seria lida como resposta errada. Agora é recusado antes de
qualquer execução. As 32 tarefas do corpus real passam.

### 3. A edição do agente num arquivo que o `setup` tocou sumia

O D-117 subtraía das edições do agente todo arquivo que o `setup` deixara modificado. Se o agente
editasse esse mesmo arquivo, a edição sumia do recall. Agora cada arquivo que o `setup` mexeu é
lembrado pelo sha256 do conteúdo (ou como ausente), e só é descontado se o agente não o mudou de
novo.

### Testes e mutação

- **Testes vermelhos primeiro.** Três novos, vermelhos antes e verdes depois.
- **Mutações:** as seis foram pegas — atribuições, invólucros, `sh -c`, separador entre aspas,
  comparação de conteúdo e validação do `fix`.

### O handoff

[`handoff.md`](../handoff.md), na raiz:

- estado por fase e como verificar;
- onde está cada coisa;
- as duas medições em andamento, com os passos na ordem;
- as pendências fora delas;
- as armadilhas já pisadas;
- as convenções.

Ele nomeia os repositórios privados do corpus só como A e B.

### Verificação

**323** testes no padrão e **336** com `online` (eram 320 e 333). `fmt` e clippy limpos nas duas
features. `ripwire-eval check` passa no corpus real com a validação nova do `fix`.

## D-119 — Pendências do handoff: `sha2` no dependabot e links dos planos

Duas pendências do [`handoff.md`](../handoff.md) que não dependiam do mantenedor.

### O `sha2` 0.11 no `ignore`

O D-114 recusou o `sha2` 0.11, mas o `dependabot.yml` não o ignorava, e o PR voltaria toda segunda.
Agora `sha2` com `versions: [">= 0.11"]` está no `ignore`, com o motivo no comentário. **Ele sobe
junto com o `rust-mcp-sdk`:** quando uma decisão mover o SDK pinado para uma versão que traga o
0.11, a mesma decisão tira essa linha.

### Links dos planos

Os planos foram para `spec/plan/`, e os links não acompanharam:

- o PRD e o changelog apontavam para `plan-fases-2-3.md` e `plan-fases-4-5.md` em `spec/`;
- os dois planos apontavam para `changelog.md` em `spec/plan/`.

Todos corrigidos. Uma varredura dos links relativos em `spec/`, `README.md`, `handoff.md` e
`integrations/` não acha outro quebrado, **exceto em `spec/old/`**, que é arquivo histórico e fica
como está.

### Verificação

Sem mudança de código. A sintaxe do `ignore` com `versions` é a da documentação do dependabot; só a
próxima execução semanal confirma que o PR não reabre.

## D-120 — O cancelamento sob HTTP/2 ganha teste

Pendência do [`handoff.md`](../handoff.md): o CA-ONLINE-12 (um cancelamento MCP chega ao pedido
HTTP) só era provado em HTTP/1.1, onde abortar fecha a conexão TCP. Em produção, o `reqwest` pode
negociar HTTP/2 por ALPN, e aí a conexão é compartilhada e continua aberta: o sinal de aborto é um
`RST_STREAM` por pedido. Um cliente que só largasse o futuro sem resetar o stream deixaria o
provedor processando, e o teste antigo não veria.

### O teste

`an_mcp_cancel_resets_http2_streams_in_flight`, em `tests/online_protocol.rs`:

- **Fixture:** um servidor `h2` que aceita cada stream, nunca responde e conta os streams que o
  cliente resetou com `CANCEL`. Um cliente que falasse HTTP/1.1 falharia no handshake e não chegaria
  a contar um pedido.
- **Cliente:** `JevClient::loopback_h2`, só para fixtures, como o `loopback`, mas com
  `http2_prior_knowledge` (h2c). Sem TLS não há ALPN para negociar, e é a única diferença para o
  cliente de produção.
- **Cenário:** o mesmo do teste HTTP/1.1, agora num helper comum aos dois: uma tarefa com etapa
  online, o primeiro pedido chega ao provedor, a chamada é abortada como no `notifications/cancelled`.
  Todo stream em voo tem de ser resetado, e nenhum pedido novo pode sair depois.

**Limite:** a negociação por ALPN sobre TLS continua só nos testes ao vivo (`tests/online_live.rs`),
que não cancelam nada. O que o h2c prova é o comportamento do cliente depois que o HTTP/2 está de pé.

### A dependência

`h2 = "0.4"` em `[dev-dependencies]`. Não é crate novo: o `reqwest` com `http2` já o traz (0.4.19 no
`Cargo.lock`). E dev-dependency não chega ao build padrão: o gate do CI e o
`the_build_has_no_network_stack` olham `cargo tree -e normal`, e os dois continuam limpos.

### O teste morde

O código de produção já fazia certo, então o teste nasceu verde. Duas mutações provam que ele não é
decorativo:

- **o envio numa task destacada** (`tokio::spawn`), de modo que abortar a chamada não larga o pedido:
  pega, e derruba também o teste HTTP/1.1;
- **o `loopback_h2` sem `http2_prior_knowledge`**: pega, com nenhum pedido chegando ao provedor, em vez
  de passar falando HTTP/1.1.

Rodado 20 vezes seguidas, sem falha.

### Verificação

**323** testes no padrão (sem mudança) e **337** com `online` (eram 336). `fmt` e clippy limpos nas
duas features, e o gate do CA-10 continua limpo.

## D-121 — Três mecanismos que reproduzem as falhas de validação do D-117

O D-117 registrou nove tarefas do repositório A falhando **no fix** na primeira validação do corpus,
e passando de novo depois, com duas suspeitas não provadas: carga e outra sessão no mesmo Postgres.
O corpus original está noutra máquina, indisponível, então a investigação usou um **corpus de
diagnóstico**: 8 tarefas de PRs recentes do A (os mais novos que o último `mix.lock`), fora de
qualquer repositório, só para `validate`, nunca para um agente. As fases foram rodadas pelo
mantenedor, uma por vez.

### O que foi medido

| fase | condição | tarefas estáveis no fix |
| --- | --- | --- |
| base | máquina parada, relógio real (01/10) | 4 ok; **2 falham pela data** |
| congelado | relógio do A preso no dia em que cada PR foi escrito | **6 ok** |
| carga | 16 processos saturando 8 núcleos, relógio congelado | 4 ok; **1 teste perdido** em 389; 1 cortada |
| disputa | a suíte inteira do A em laço no mesmo Postgres, noutra porta | **6 ok** (3 rodadas concorrentes) |
| sobreposta | duas fases ao mesmo tempo, por engano | **todas falham com `eaddrinuse`** |

Duas tarefas ficaram fora da conta: uma cujo `check` passa no base, e outra que falha no fix em
todas as condições, com o relógio congelado inclusive. A causa dessa última não foi achada, e ela
não é o sintoma do D-117.

### Os três mecanismos, por força

1. **A porta do endpoint de teste.** A suíte do A sobe o servidor HTTP numa porta fixa, a menos que
   uma variável de ambiente diga outra. Duas suítes do A ao mesmo tempo na mesma máquina: a segunda
   morre com `eaddrinuse` **antes do primeiro teste**, e o `check` inteiro conta como falha. É o
   único mecanismo visto que produz falhas **em série** que **somem sozinhas** quando a outra suíte
   para, que é o que o D-117 descreve. A "outra sessão do Claude Code" que ele achou ativa no A teria
   esse efeito se rodou a suíte. O próprio A já tinha visto isso no CI, com dois PRs em paralelo.
2. **A data.** Testes do A fixam datas ou janelas relativas a hoje. Nos commits `fix` do histórico
   eles ficam congelados como foram escritos, e envelhecem: dois `check` validados em 30/09 falharam
   em 01/10, e voltaram a passar com o relógio de teste do A preso em 30/09. **Provado por
   experimento.** O D-117 rodou exatamente na virada de 30/09 para 01/10, e o A consertou esses testes
   na mesma madrugada.
3. **A carga.** Real, mas fraca: com a CPU saturada, um teste com janela de 100 ms perdeu a
   mensagem. Um teste em cerca de 500 não explica nove tarefas.

**O Postgres compartilhado, sozinho, não derrubou nada.** O `tuple concurrently updated` do D-117
veio de duas validações aplicando migrações ao mesmo tempo, o que a regra de uma execução por vez já
impede. Esta disputa só pôs a suíte concorrente no banco depois das migrações dela, então não mede
migração contra migração.

**Para o D-117 em si, nada está provado:** sem os logs e os horários daquela rodada, porta e data
são as duas explicações que encaixam, talvez juntas.

### Regra nova para o corpus

- **Toda tarefa de um repositório cujos testes leem a data ou abrem porta fixa** declara no `env`:
  o relógio congelado no dia em que o PR foi escrito (a data de autoria do branch, `fix^2`, não a do
  merge), e uma porta própria. O A oferece as duas variáveis. "Revalidar no dia" só descobre o
  envelhecimento; congelar o evita.
- **O `deps/` do repositório de origem tem de casar com o `mix.lock` do `base`.** O `setup` o copia:
  com um `deps.get` atrasado, nenhum `check` chega a rodar testes.
- **Uma execução por vez, máquina parada, nenhuma outra sessão no A** continua valendo, mas deixa de
  ser a única proteção.

Aplicar ao corpus original fica para quando a outra máquina voltar: lá, cada tarefa do A ganha as
duas linhas de `env`, e o corpus é revalidado.

### Notas de método

- **Datas de merge enganam.** O primeiro experimento congelou o relógio na data do commit `fix`, que
  é um merge: os oito foram mesclados em 01/10, e o relógio ficou onde já estava. Nada provou nem
  refutou. A data certa é a de autoria do branch.
- **Duas fases ao mesmo tempo dividem bancos, porta e logs** (os ids de execução se repetem). A
  rodada sobreposta foi o que revelou o `eaddrinuse`, mas não vale como teste de nenhuma hipótese. O
  script de diagnóstico agora recusa uma segunda fase.
- **Um processo em segundo plano tem limite de 30 minutos** no host do agente. A fase de carga não
  cabe: foi cortada, e o resultado parcial foi lido dos logs.

### Verificação

Sem mudança de código. O script e os logs ficam no corpus de diagnóstico, fora do repositório.

## D-122 — A barra de status entra no PRD

O mantenedor escreveu uma spec da barra de status do Claude Code (`spec/status-bar.md`) e pediu um
plano. Depois pediu a fusão da spec no PRD geral, o plano em `spec/plan/`, e a remoção da spec
**só depois** de validar que todo o conteúdo foi transferido.

### O que mudou no PRD

- **§24 Barra de status do Claude Code**, novo. A seção `N` da spec é o §24.`N`, com o corpo
  transportado literalmente: só os títulos foram renumerados, e três frases que falavam do próprio
  documento passaram a falar do capítulo. Os dados de origem da spec (status, data, commit
  analisado, referência do Graft) ficaram no início do capítulo.
- **§24.13 Decisões em aberto**, novo, vindo do plano: D1 a D6, cada uma com a recomendação que o
  plano segue até o mantenedor decidir, e o defeito do `#ripwire-on` sob falha de launch, registrado
  e não corrigido.
- **§19:** a entrada "Barra de status (antes da Fase 6)", com o motivo da ordem.
- **§21.6:** aponta para o §24.13.
- Cabeçalho (versão 0.4, data), sumário.

### Por que fundir, e por que o plano não entra

É o padrão do [D-056](#d-056--fusão-do-adaptador---online-no-prd): o PRD geral é a fonte do *quê*,
e os planos ficam em `spec/plan/`. A diferença: lá o original foi para `spec/old/`; aqui o mantenedor
pediu a remoção, condicionada à validação abaixo.

### O plano

[`spec/plan/xtd/status-bar-plan.md`](plan/xtd/status-bar-plan.md): 9 tarefas em TDD. O link de spec aponta
para o §24, uma nota diz que "spec §N" é o §24.`N`, os comentários de código citam o PRD, e a
implementação passa a ser o **D-123**.

### Validação antes da remoção

Um script comparou a spec com o §24, item por item: cada parágrafo, linha de tabela, item de lista e
bloco de código da spec tem de aparecer literalmente no §24, salvo as três frases reescritas; cada
link, cada trecho em código inline e cada número também. O resultado está no fim desta entrada. Só
depois a spec foi removida.

**Resultado:** 239 linhas de corpo, 23 títulos, 9 blocos de código, 28 links, 161 trechos em código
inline e 60 números da spec; **zero ausentes** no §24, e as três frases reescritas presentes na
forma nova. O script morde: com uma linha de tabela apagada, um número trocado e um link trocado no
§24, ele acusou os três. Depois da remoção, todos os links e âncoras relativos de PRD, changelog,
handoff e plano resolvem.

### Decisões D1 a D6 aceitas

Depois da fusão, o mantenedor aceitou as seis recomendações do §24.13 e escolheu a execução do plano
por subagentes (uma tarefa por vez, com revisão antes da seguinte). O §24.13 passou de "Decisões em
aberto" a "Decisões", e o §21.6 e o §19 dizem o mesmo.

## D-123 — A barra de status é implementada

O plano de [`spec/plan/xtd/status-bar-plan.md`](plan/xtd/status-bar-plan.md) foi executado por subagentes, uma
tarefa por vez, cada uma com revisão antes da seguinte, no branch `status-bar` (base `3505e67`). O
contrato é o §24 do PRD. **Duas coisas ficam pendentes e não foram feitas:** a validação manual numa
sessão real do Claude Code e a fixture de um payload real do `statusLine` (seção própria abaixo).
**Feitas no [D-128](#d-128--validação-manual-da-barra-e-fixture-de-payload-real).**

### O que entrou

- **`ripwire-broker statusline [--workspace DIR] [--state-dir DIR] [--detail] [--width N] [--color never|always]`**
  (`src/statusline.rs`, despacho em `src/main.rs`): lê o JSON do host no stdin (até 256 KiB), lê o
  snapshot da sessão (até 16 KiB) e imprime uma linha. Sai sempre com 0. Nunca chama `settings`,
  `local::launch`, `Broker::connect` nem `Broker::status`, e nunca cria arquivo ou diretório. Sem
  `session_id`, nenhuma sessão é lida (nunca a `default`). Segmentos: `rw-brkr`, modelo com versão e
  effort (`low`/`mid`/`hig`/`xtr`/`max`), `ctx N%`, `hooks on|off|sem dados`, `última: …`, `inj N`,
  `não reenviados N`; `--detail` acrescenta `entregues`, `reuso`, `último contexto ~N tok`, idade e
  `dados antigos`. Largura por `--width`, `COLUMNS`, 100; cor só com `--color always`, com as faixas
  do §24.5.3.
- **Projeção** (`src/statusline_state.rs`): `Snapshot` com `schema_version: 1`, publicado por
  `publish` em `<state-dir>/statusline/<sha256>.json`, onde o hash cobre, com prefixo de
  comprimento, (host, sessão, raiz canônica). O `session_id` nunca vira parte de um caminho.
  Diretório `0700`, arquivo `0600`, escrita atômica (`write_private`, extraído de `StateStore::save`
  sem mudar formato nem lugar). Leitura: não arquivo regular ou symlink conta como ausente;
  `schema_version` diferente, `Incompatible` (`hooks sem dados`, nunca leitura parcial); host ou
  chave de workspace diferentes, idem. O snapshot não tem prompt, código, caminho em claro, símbolo
  nem fingerprint.
- **Hooks** (`src/hook.rs`): o `SessionState` ganha `statusline` (`Summary`: chave do workspace,
  linha de base dos contadores, última análise, última entrega). `bind` vincula a sessão ao
  workspace; `analysed` registra a análise; `project` produz o snapshot como o contador da sessão
  menos a linha de base. `hook::run` salva o estado e **só depois** publica.
- **`install claude-code … --statusline`** (`src/install.rs`): o `statusLine` entra na mesma mudança
  (`Change`) dos hooks. Comando `'<binário>' statusline --workspace '<raiz>' --color never`, sem
  `refreshInterval`. Propriedade estrutural: é nossa a barra cujo programa se chama
  `ripwire-broker` e cujo primeiro argumento é `statusline` (não por substring). `--statusline` sem
  `--hooks` vira nota (a barra ficaria sem contadores).
- **Dependência nova:** `unicode-width = "0.2"` (D1). O gate do CA-10
  (`cargo tree -e normal | grep -Ei 'reqwest|secrecy|rustls|hyper'`) sai vazio.

### Decisões D1 a D6 do §24.13, como ficaram no código

| # | decisão | motivo |
| --- | --- | --- |
| D1 | `unicode-width = "0.2"` | mede largura visual sem tabela escrita à mão; sem dependências nem rede |
| D2 | sob largura extrema sobram `rw-brkr`, `ctx N%`, `hooks off`, `última: atenção`, `última: erro`; `hooks on`, `hooks sem dados`, `última: pronta`, `última: incerta` saem depois do modelo. Ordem de remoção: detalhe, contadores, modelo, os segmentos "macios" | a spec preserva "pausa dos hooks e alerta da última análise"; `hooks on` não é pausa, `pronta` não é alerta |
| D3 | só os hooks do Claude Code publicam | a barra só existe lá; o host entra na chave e no snapshot, então publicar para o Codex depois é uma linha |
| D4 | falha do `local::launch`: a análise vira `erro`, o estado é salvo e publicado; contadores intactos | esse caminho não conta evento hoje, e mudá-lo mudaria o `hook-stats` |
| D5 | barra alheia no settings do usuário: a nossa não é escrita (sombrearia), nota com trecho manual; no `settings.local.json`: a nossa é escrita, com nota de que a local prevalece; settings do usuário ilegível ou sem como localizar: nada é escrito, nota | não pisar numa barra que o usuário escolheu |
| D6 | **Revisada** (ver "Revisão final"): `agent` (objeto) só acrescenta `agente: <nome>` depois do modelo; o snapshot é lido. ~~Original: só segmentos do host e `agente`, sem ler snapshot~~ | o original supunha que o payload de um subagente não descreve a sessão dos hooks; a documentação diz o contrário |

### Decisões tomadas durante a execução (rulings do controlador)

Cada uma resolve um defeito do plano ou da revisão, com o custo.

- **`--width 0` é aceito** (T1). Uma barra de 0 colunas não mostra nada, que é o que cabe. *Custo:* uma
  barra em branco se um host mandar `COLUMNS=0`.
- **Mutação do plano substituída** (T5). "Remover `.take(MAX_STDIN_BYTES + 1)`" é um mutante equivalente
  no nível da saída (só muda memória); passou a valer "remover a checagem `> MAX_STDIN_BYTES`", que um
  teste com JSON válido preenchido até o limite e um byte além tem de pegar. *Custo:* o `take`, que
  limita a leitura sem estourar a memória, continua sem teste.
- ~~**Guarda de agente em `main.rs` sem teste** (T5). `(Some(session), false)` é um mutante equivalente.~~
  Superada pela D6 revisada: a guarda foi removida e o snapshot é lido também com `agent`.
- **Falha de launch não persiste a versão do ripwire** (T7). A revisão achou que o salvamento novo
  guardaria `{carimbo, "unavailable"}` em `state.ripwire` para um binário que existe mas não roda, e
  eventos seguintes confiariam nisso até o arquivo mudar (um `chmod +x` não muda tamanho nem mtime).
  A correção restaura `state.ripwire` ao valor carregado nesse ramo, em vez de proibir o cache de
  `unavailable` em geral (isso mexeria na semântica do D-105). *Custo:* uma leitura de versão numa
  falha de launch é jogada fora e refeita no evento seguinte (um `ripwire --version` a mais).
- **Leitura indeterminada vale também para o `settings.local.json`** (T8). `NotFound` é ausente, qualquer
  outro erro de leitura é indeterminado; aplicado ao local também, com nota, por ser a mesma classe
  ("origem não determinada", §24.7). *Custo:* uma nota a mais num caso raro.
- **Evidência de testes pelo controlador** (T5). O suite no `89b0c50` foi rodado pelo controlador (361 /
  2 ignorados padrão; 375 / 4 `online`); são os números de registro, no lugar dos 362/376 do implementador.
- **`cargo fmt --check` quebrado no T3** foi corrigido pelo T4, que edita o mesmo arquivo; o gate
  final passa em `cargo fmt --all --check`. *Custo:* um CI vermelho se o T4 pulasse.

### Defeito existente, fora do escopo, registrado e não corrigido

Quando o `local::launch` falha, `hook::run` retorna antes de `handle` (conferido em `src/hook.rs`: o
ramo `Err` devolve `failure(..)` sem chamar `handle`), e **nem `#ripwire-on` nem `#ripwire-off`** desse
prompt são processados: o opt-out não vale e o opt-in não reativa. Com o ripwire ausente, a barra mostra
`hooks off` se a sessão já estava pausada, até um prompt com o ripwire de pé. Está no handoff. Consequência nova do D4: uma sessão cujos eventos todos falham no launch deixa um
arquivo de sessão com contadores zerados, e o `hook-stats` passa a contar mais uma sessão.

### A ordem save → publish vale por leitura, não por teste

`hook::run` só publica se `store.save(..)` retornou `Ok` (curto-circuito na mesma expressão). Provar
"publicar antes de salvar" exigiria injetar uma falha de `save` que o código não expõe, então a ordem
foi verificada lendo o código, e o que o teste prova é a consequência: o teste da publicação que falha
(diretório `statusline/` impossível de criar) vê a saída do hook inalterada, e o evento seguinte
publica os totais certos.

### Mutações por tarefa

| T | mutação | resultado |
| --- | --- | --- |
| 1 | nenhuma registrada (só parse de CLI) | n/a |
| 2 | `"hig"` -> `"hgh"` | pega (2 testes) |
| 2 | `round()` -> `floor()` no `ctx` | pega (1 teste) |
| 3 | `60..=80` -> `60..=79` nas faixas de cor | pega |
| 3 | trocar `Counter`/`Model` na ordem de remoção | sobrevivia; três testes de ordem novos, agora pega |
| 3 | trocar `Model`/`Soft` | sobrevivia; agora pega |
| 3 | tirar `Soft` da lista | pega pelo teste novo |
| 4 | tirar o prefixo de comprimento do hash do caminho | pega |
| 4 | `is_file()` -> `!is_dir()` na leitura | pega (symlinks leem como ausentes) |
| 5 | apagar a checagem `> MAX_STDIN_BYTES` | pega, depois que o teste passou a usar JSON válido |
| 5 | `(Some(session), false)` -> `(Some(session), _)` | **equivalente** então; a guarda foi removida na revisão final |
| 6 | `analysed` depois de `has_news` na edição | sobrevivia; teste de edição sem novidade, agora pega |
| 6 | remover o `analysed` do ramo `Err` | pega |
| 7 | tirar `real_session` de `publishes` | pega |
| 7 | tirar a condição `Host::ClaudeCode` | pega |
| 7 | publicar antes de salvar | **não observável** por teste (ver acima) |
| 7 | apagar a restauração de `state.ripwire` | pega |
| 8 | nome do programa por `contains("ripwire-broker")` | pega |
| 8 | tirar `bar_wanted = false` (barra do usuário alheia) | pega |
| 8 | primeiro argumento por "qualquer palavra contém `statusline`" | sobrevivia; comando alheio `'/x/ripwire-broker' hook statusline` adicionado, agora pega |
| 8 | tirar `bar_wanted = false` (settings do usuário inválido) | sobrevivia; teste novo, agora pega |
| 8 | `Err(_) => Ok(None)` na leitura de settings | pega |
| 8 | tirar `bar_wanted = false` no ramo sem localização | pega |

### Pendências menores registradas nas revisões

Nenhuma bloqueia; ficam aqui para quem mexer nos arquivos.

- `src/cli.rs`: a doc do módulo passa de 110 colunas.
- `model_label` apara antes de sanear, e `"Son \n"` deixa um espaço final; aparar depois.
- `sanitize` deixa passar caracteres Unicode de formato e bidi (U+202E, U+200B): só cosmético ou falsificação.
- O denominador do `reuso` (`session_hits + delivered`) soma sem checar; usar `saturating_add`, já que vem de arquivo.
- Sem teste: `tokens()` abaixo de 1000 e o corte do `,0`; `age()` em min/h; `updated_at` no futuro.
- Largura 0 e 4 a 6 sem teste; o `fit` acha o `ctx` pelo prefixo do texto, não por uma variante de `Keep`.
- Comentários de largura errados em testes do T3 (somas e faixas); as asserções estão certas.
- `read()` tem uma janela TOCTOU entre `symlink_metadata` e `open` (o diretório é `0700`; `O_NOFOLLOW` fecharia).
- `reading_creates_nothing` só cobre state-dir ausente, não um state-dir existente sem `statusline/`.
- `write_private` deixa `.tmp<pid>` em caso de falha (já era assim), e threads do mesmo processo dividem o nome.
- Imports no meio do arquivo em `tests/statusline.rs`; `never_starts_ripwire` prova a não-criação só sem estado prévio.
- Sem teste: os caminhos de opt-out, fora do workspace e edição coalescida deixam `last_analysis`
  intacta; `statusline: None` omitido na serialização; o teste de opt-out não checa `last_analysis` vazia.
- `no_session_id_or_codex_publishes_nothing` passa de forma vazia se nada rodar; `session_id` é lido duas vezes em `run`.
- O teste do binário não executável cobre "sem versão em cache", não "versão anterior preservada".
- A nota `hooks sem dados` sai mesmo quando a barra não é escrita; um binário renomeado ou versionado
  (`ripwire-broker-0.2`) faz a própria barra antiga contar como alheia (propriedade estrutural pelo nome do programa).
- A variante "diretório" do `settings.local.json` ilegível não tem teste (divide o ramo de JSON inválido).

Resolvidas no D-127.

### Medição (spec §9)

Binário de `cargo build --release --locked`; 300 execuções de `target/release/ripwire-broker statusline`
por caso, processo novo a cada uma, stdin com `session_id`, `workspace.project_dir`, modelo, effort e
`context_window` (script Python com `subprocess`, tempo de ponta a ponta).

- **Máquina:** Apple M3; macOS 27.0.1 (build 26A434).
- **Comando:** `target/release/ripwire-broker statusline --workspace WS --state-dir SD --detail --width 200`.
- (O script do plano, Tarefa 9 passo 2, como escrito mede o caminho sem
  snapshot.) A projeção foi publicada **antes** de medir e conferida pela saída: nos casos com snapshot, a linha
  traz `hooks on · última: atenção · inj 7 · não reenviados 18 · entregues 25 · reuso 42% · último
  contexto ~1,2k tok · há 0s`. Sem o snapshot, `hooks sem dados`. Um snapshot não lido mediria o
  caminho errado, e o primeiro roteiro do plano (`--state-dir` sem projeção) mediria só o "sem snapshot".

| caso | snapshot | p50 | p95 | max |
| --- | --- | --- | --- | --- |
| sem snapshot | nenhum | 2,5 ms | 2,8 ms | 3,2 ms |
| pequeno | 423 bytes | 2,5 ms | 2,7 ms | 3,1 ms |
| perto do limite | 16 376 bytes (limite 16 384) | 2,5 ms | 2,7 ms | 3,1 ms |

Meta: p95 < 100 ms; passa por uma ordem de grandeza. Uma rodada anterior sem `--width 200` (a linha
de detalhe não cabia em 100 colunas) deu 2,6/3,1/5,2, 2,5/2,8/29,3 (um pico isolado) e 2,6/2,9/3,5
ms (p50/p95/max). A medição não inclui o tempo de o Claude Code desenhar a barra.

### Validação manual e fixture de payload real: PENDENTES

> Feitas depois, no [D-128](#d-128--validação-manual-da-barra-e-fixture-de-payload-real). O texto
> abaixo fica como estava.

**Não foram feitas.** O mantenedor roda a validação (spec §10): instalar com
`--hooks --statusline --write` numa pasta de teste, abrir o Claude Code, mandar um prompt, editar um
arquivo, encerrar o turno, `#ripwire-off` e `#ripwire-on`, comparando a barra com
`ripwire-broker hook-log --session ID` e com o snapshot, e registrar a versão do Claude Code. O
roteiro está pronto em `~/projects/ai/CECI/statusline-manual/` (a pasta local do mantenedor, não
versionada; `ROTEIRO.md`, `capture.sh` e a pasta
`ws/`); o `capture.sh` grava o payload real do `statusLine` em `payload-<epoch>-<pid>.json`.

Também pendente: transformar um desses payloads em `tests/fixtures/statusline/claude_code.json` (com
`__WORKSPACE__`), trocar por ele os JSONs sintéticos dos testes onde couber e conferir `effort.level`,
`workspace.project_dir` e `agent` contra a spec; se algum divergir, parar e reportar. Até lá, os
testes usam entrada sintética: **a leitura do payload do Claude Code real é a hipótese menos provada
desta entrega.** A versão do Claude Code usada para escrever o código: não registrada; o agente que
preparou o roteiro encontrou a 2.1.285.

### Contagem de testes

`cargo test --all-targets --locked`, antes (master `3505e67`, worktree temporário) e depois (`e3ced9b` mais
esta entrega, que só mexe em docs):

| alvo | antes | depois |
| --- | --- | --- |
| `tests/statusline.rs` (novo) | 0 | 34 |
| `tests/cli.rs` | 42 | 62 |
| `tests/hooks.rs` | 23 | 30 |
| demais alvos | iguais | iguais |
| **padrão** | **323 passados, 2 ignorados** | **384 passados, 2 ignorados** |
| **`--features online`** | **337 passados, 4 ignorados** | **398 passados, 4 ignorados** |

Mais 61 testes nas duas features (34 + 20 + 7); `mcp_surface` fica em 11 (13 com `online`) e os alvos
`online*` não mudam. Os números de registro do T5 (`89b0c50`) eram 361/375 (padrão/`online`); o T6 somou 7, o T7 somou 5 e o
T8 somou 11 (com as rodadas de correção), o que dá os 384/398 finais.

### Verificação

`cargo fmt --all --check`, `cargo clippy --all-targets --locked -- -D warnings` (também com
`--features online`) e as duas suítes: **OK**, sem falhas. Gate do CA-10: `cargo tree --locked -e normal`
filtrado por `reqwest|secrecy|rustls|hyper` sai vazio.

### Revisão final

Uma revisão do branch inteiro pediu oito correções; todas feitas, cada mudança de comportamento com
teste primeiro (vermelho visto) e mutação (reverter o conserto e ver o teste falhar).

- **D6 revisada (F1).** A documentação do Claude Code (`code.claude.com/docs/en/statusline`) diz que
  o objeto `agent` (`agent.name`) aparece quando a sessão **principal** roda com `--agent` ou
  configurações de agente, e que subagentes usam um `subagentStatusLine` separado. A premissa da D6
  original (o payload com `agent` é de um subagente e não descreve a sessão dos hooks) era falsa, e
  com a regra antiga quem usa `--agent` nunca via os dados dos hooks. *Decisão do mantenedor:*
  `agent` não muda o que é lido nem mostrado; a barra mostra os segmentos normais mais um segmento
  macio `agente: <nome>` logo depois do modelo (nome saneado, no máximo 24 colunas; sem nome usável,
  `agente`). A guarda `(Some(session), false)` de `main.rs` foi removida; `HostInput` guarda
  `agent_name`. A decisão original continua visível, riscada, no §24.13 e na tabela acima.
- **Teste de ponta a ponta sem ripwire (F2).**
  `installed_hook_and_bar_agree_through_a_symlinked_workspace` roda `install --hooks --statusline
  --write` por um symlink, executa por `sh -c` o comando do hook e o da barra que o install escreveu
  (mais `--ripwire /nonexistent/ripwire` e `--state-dir`) e confere `última: erro`. O install grava
  a raiz canônica, então o symlink não é discriminante sozinho: a mutação que bate é desligar a
  publicação do hook. Os helpers que rodam o binário agora removem `XDG_STATE_HOME`.
- **Defeito conhecido (F3):** documentado acima (`#ripwire-off` também fica sem processar).
- **`install` (F4, ruling).** Se o settings do usuário passou a ter barra alheia e o do projeto tem
  a **nossa** (identificada pela estrutura, como `bar()` já faz), a do projeto é removida e sai uma
  nota ("removing the broker's statusLine ... so it does not shadow ..."), no dry run e no
  `--write`; reexecutar é idempotente. Uma barra alheia no projeto nunca é removida.
- **`"statusLine": null` (F5)** lê como ausente em `bar()`, não como alheia.
- **Saída da barra (F6):** `let _ = writeln!(stdout, ..)` no lugar de `println!`, que entra em
  pânico (101) com stdout fechado (EPIPE). Teste: `a_closed_stdout_never_makes_the_bar_fail`.
- **Docs (F7, F8):** README (mesmo `--workspace` nos hooks e na barra; `--agent`; sombreamento), §19
  do PRD reformatado, e a pasta `statusline-manual/` marcada como local e não versionada.
- **Continua pendência:** o endurecimento de `write_private` contra links (e os itens da lista de
  pendências menores acima), a validação manual e a fixture real.
- **Contagem depois da revisão** (`cargo test --all-targets --locked`): padrão **391 passados, 2
  ignorados** (+7); com `online` **405 passados, 4 ignorados** (+7). `tests/statusline.rs` 34 -> 36
  (o teste de agente foi substituído, +1 de nome do agente, +1 de stdout fechado); `tests/cli.rs` 62
  -> 67 (+5: `null`, remoção da barra nossa em dois cenários, barra alheia do projeto preservada, e
  o ponta a ponta). Gate completo (fmt, clippy nas duas features, as duas suítes) OK; `cargo tree`
  filtrado sai vazio.
- **Segunda rodada.** O corte do nome do agente era quadrático e sem limite de bytes: `truncate`
  recalculava a largura da saída a cada caractere e só parava ao passar do limite, então marcas
  combinantes (largura zero) nunca o paravam (um nome de 240 KB levou 190 s e imprimiu 240 KB).
  Agora o nome é limitado a 64 caracteres antes de medir (`MAX_AGENT_CHARS`) e `truncate` mantém a
  largura corrida; o corte é aparado no fim, sem espaço sobrando. Testes novos:
  `a_zero_width_heavy_agent_name_is_bounded_and_fast`,
  `a_cut_after_a_space_leaves_no_trailing_space` e
  `the_agent_segment_is_soft_and_goes_before_the_alert_and_ctx` (larguras 40 e 80). Contagem final:
  padrão **394 passados, 2 ignorados**; com `online` **408 passados, 4 ignorados**.

## D-124 — Cores do estado dos hooks na barra

**Data:** 2026-10-01. **Pedido do mantenedor**, depois do D-123.

Com `--color always`, o segmento de estado dos hooks ganha cor, como o `ctx`:

| texto | cor | ANSI |
| --- | --- | --- |
| `hooks off` | vermelho | `\x1b[31m` |
| `hooks on` | azul claro | `\x1b[38;5;117m` |
| `hooks sem dados` | sem cor | — |

- **Por quê:** `hooks off` é uma pausa pedida pelo usuário (`#ripwire-off`) e é essencial na ordem de
  descarte (D2); o vermelho a destaca como os outros alertas. `hooks on` em azul claro mostra o estado
  normal sem confundir com as faixas do `ctx` (cinza, branco, amarelo, vermelho).
- **`hooks sem dados` fica sem cor:** não é um estado que a sessão escolheu, só a falta de projeção.
- **Escolha do azul:** o índice 117 da paleta de 256 cores (o mesmo formato do cinza 250 do `ctx`). A
  aparência exata depende da paleta do terminal, como diz o §24.5.
- **`--color never`** continua sem ANSI; o ajuste à largura continua calculado sem os escapes.
- **Teste:** `hooks_off_is_red_and_hooks_on_light_blue_when_colored` (falhou antes da mudança; a
  mutação que devolve `hooks on` a `Plain` é pega). O teste de `--color never` passou a remover também
  o escape azul ao comparar o texto visível. Contagem: padrão **395 passados, 2 ignorados**; com
  `online` **409 passados, 4 ignorados**.

## D-125 — O marcador de opt-out só vale na borda do prompt

**Data:** 2026-10-01. **Pedido do mantenedor**, no mesmo PR do D-124.

- **Defeito:** o hook tratava como comando qualquer prompt que *contivesse* `#ripwire-off`
  (`prompt.contains`), e o opt-out era testado antes do opt-in. Na sessão que implementou a barra, os
  relatórios dos subagentes chegam ao Claude Code como prompts e passam pelo `UserPromptSubmit`. Um deles
  descrevia o defeito do D-123 ("nem `#ripwire-on` nem `#ripwire-off` …") e pausou os hooks da sessão
  sem que ninguém pedisse. A barra do D-124 mostrou `hooks off` em vermelho, e o `hook-log` parava
  ~70 minutos antes.
- **Regra nova:** o marcador só conta como **palavra inteira** e só na **borda**: a última palavra do
  prompt, ou então a primeira. Se as duas bordas tiverem marcadores, vale a última. Fora disso o
  prompt é uma tarefa comum, mesmo que cite o marcador (entre crases, com barra, colado a outra
  palavra ou no meio de uma frase).
- **Tarefa enviada ao broker:** só o marcador da borda é removido. Antes, todo `#ripwire-on` era
  apagado do texto em qualquer posição.
- **Custo:** quem escrevia o marcador no meio da frase ("pode #ripwire-off agora") precisa movê-lo
  para o começo ou o fim. O README e o §8.4 dizem isso.
- **Teste:** `a_marker_only_counts_as_the_first_or_last_word_of_the_prompt` (falhou antes da mudança
  com o primeiro texto citado). Mutações pegas: voltar a `contains`; tirar a exigência de fronteira de
  palavra no fim (`x#ripwire-off`). Os testes anteriores do opt-out (marcador no começo e no fim)
  continuam passando sem mudança. Contagem: padrão **396 passados, 2 ignorados**; com `online`
  **410 passados, 4 ignorados**.
- **Não muda:** o defeito do D-123 continua (com falha de launch, o marcador da borda também não é
  processado).

## D-126 — O marcador vale mesmo sem ripwire

**Data:** 2026-10-01. **Pedido do mantenedor.** Fecha o defeito registrado no D-123 (e lembrado no
D-125).

- **Defeito:** `hook::run` só chegava a `handle`, onde o marcador do prompt é lido, depois de
  `local::launch`. Com o ripwire ausente ou quebrado, o `#ripwire-off` não pausava (o host recebia a
  mensagem de falha) e o `#ripwire-on` não reativava (a sessão pausada continuava muda). A barra
  mostrava o estado errado até um prompt com o ripwire de pé.
- **Correção:** no braço de falha do launch, um `UserPromptSubmit` tem o marcador aplicado antes de
  tudo, pela mesma função (`toggle`) que o caminho normal usa:
  - **`#ripwire-off`:** a sessão é pausada, salva e publicada, e o host recebe a mesma confirmação do
    caminho normal, não a falha. Nada é analisado, então a `última` análise não muda.
  - **`#ripwire-on`:** a sessão é reativada e segue o caminho de falha do D4 (análise `erro`, salva e
    publicada, contadores sem mudança), então a retomada fica gravada.
  - **Sem marcador:** igual a antes (sessão pausada fica muda; ativa recebe a falha).
- **Cache da versão (D-105):** na pausa, o estado volta à versão do ripwire carregada, como no caminho
  de falha, para não gravar a leitura de um binário que não roda.
- **Testes:** `a_marker_is_honoured_even_when_ripwire_cannot_launch` (falhou antes da correção: a pausa
  era respondida como falha) e uma extensão de `a_launch_failure_does_not_cache_the_unrunnable_ripwire_version`
  para a pausa. Mutações pegas: ignorar o marcador no braço de falha; não salvar a pausa; não restaurar
  a versão carregada. Contagem: padrão **397 passados, 2 ignorados**; com `online` **411 passados,
  4 ignorados**.

## D-127 — Pendências menores da barra de status

**Data:** 2026-10-01. **Pedido do mantenedor.** Fecha a lista "Pendências menores registradas nas
revisões" do D-123 (item a item, abaixo), em TDD: teste vermelho, correção, verde, e uma mutação por
teste novo (reverter ou inverter a correção, ver o teste falhar, restaurar e dar `touch`).

**Correções de comportamento**

| # | Mudança | Teste | Mutação (pega) |
|---|---|---|---|
| 1 | `model_label` apara depois de sanear (`"Son \u{7}"` deixava `"Son "`) | `model_labels_are_trimmed_after_the_control_characters_go` | voltar a aparar antes |
| 2 | `sanitize` também descarta U+061C, U+200B–U+200F, U+202A–U+202E, U+2060–U+2064, U+2066–U+2069 e U+FEFF | `invisible_format_characters_are_dropped_like_controls` (cada caractere, vizinhos da faixa que ficam, e o rótulo de ponta a ponta) | deslocar o U+FEFF |
| 3 | `reuso`: `session_hits.saturating_add(delivered)` | `counters_near_the_limit_do_not_overflow_the_reuse_rate` (`u64::MAX`; entrava em pânico em debug) | voltar ao `+` |
| 4 | `fit` acha o `ctx` pelo campo `Segment::ctx`, não pelo prefixo do texto; ordem do D2 intacta | refatoração pura: os testes de largura existentes, sem alteração | `retain` invertido e `ctx` nunca marcado: 3 e 2 testes de largura falham |
| 5 | `statusline_state::read` abre uma vez, com `O_NOFOLLOW` e `O_NONBLOCK`, e verifica o arquivo aberto (regular, tamanho); sem `symlink_metadata` | `symlinks_and_directories_read_as_missing`, `a_fifo_reads_as_missing_without_blocking` (novo; falha por timeout, sem travar) | tirar `O_NOFOLLOW`; tirar `O_NONBLOCK` |
| 6 | `write_private`: temporário com `O_EXCL` e `O_NOFOLLOW`, nome `<hash>.tmp<pid>-<n>` (o `with_extension` troca o `.json`) com contador atômico do processo (até 8 tentativas em colisão), remoção do temporário em qualquer falha, e diretório criado `0700` (a regra do diretório existente foi revista, ver a Revisão) | `writers_of_one_file_do_not_share_a_temporary`, `a_failed_write_removes_its_temporary`, `a_symlink_planted_at_a_temporary_name_is_never_written_through`, `a_looser_existing_directory_is_tightened_and_a_shared_one_is_left_alone`, `the_session_store_tightens_its_directory_too` (vermelhos antes: o das threads, com `NotFound`; o do temporário que sobrava; os dois do diretório `0755` mantido) | nome sem contador; sem a remoção; `create(true).truncate(true)` sem `O_NOFOLLOW`; sem apertar o diretório externo e o interno; sem a guarda de `sticky` |
| 7 | `hook-stats` ignora a sessão sem evento e sem fingerprint (a que só teve falhas de launch) | `hook_stats_skips_sessions_whose_events_all_failed_to_launch` | filtro desligado; só `events > 0`; só fingerprints |
| 8 | `hook::run` lê `session_id` uma vez | refatoração pura (testes de hook existentes) | n/a |
| 9 | `install`: a nota `hooks sem dados` só sai com a barra escrita; programa cujo nome começa por `ripwire-broker` e primeiro argumento `statusline` é nosso | `the_hooks_note_is_printed_only_when_our_bar_is_written`, `a_renamed_or_versioned_binary_still_owns_its_bar` | nota sem `bar_wanted`; voltar à igualdade do nome; `ends_with` em vez de `starts_with` (pega em `ownership_is_structural_not_a_substring`) |

Escolhas que o pedido deixava em aberto:

- **`libc`:** a constante `O_NOFOLLOW`/`O_NONBLOCK` vem do `libc`, que já estava no grafo normal
  (`tokio`, `sha2`) e no `Cargo.lock`. Virou dependência direta (uma linha no `Cargo.toml`, uma linha
  no `Cargo.lock`); nenhum crate novo, nenhum `unsafe` (o crate o proíbe).
- **Diretório existente (item 6):** a primeira versão apertava para `0700` o diretório existente que
  fosse do mesmo dono; revista abaixo (nunca se muda um diretório existente).
- **`hook-stats` e sessões antigas (item 7):** só some a sessão sem eventos e sem nenhuma fingerprint.
  Uma salva antes dos contadores existirem (zero eventos, fingerprints reais) continua contando, como o
  README promete. A redação da saída não mudou.

**Testes que faltavam (10 a 17):** sem defeito achado; cada um foi mutado.

- **10:** `token_counts_show_whole_below_a_thousand_and_drop_a_zero_decimal` (mutações: limite
  `< 100`; sem o corte do `,0`) e `age_counts_seconds_minutes_and_hours_and_a_future_stamp_is_zero`
  (faixa dos minutos deslocada; `wrapping_sub` no `updated_at` futuro). Futuro: `há 0s`, sem `dados antigos`.
- **11:** `tiny_widths_cut_the_prefix_on_a_column` (larguras 0, 1, 4, 5, 6 e 7; mutação: `cols.max(7)`).
- **12:** `reading_creates_nothing` ganhou o state-dir existente sem `statusline/`.
- **13:** `paths_that_run_no_analysis_leave_the_last_analysis_untouched` (opt-out em edição e `Stop`, edição
  fora do workspace, edição coalescida, com uma análise sentinela; uma mutação por caminho, chamando
  `analysed`), `a_state_that_was_never_bound_serializes_without_the_status_line_field` (sem o
  `skip_serializing_if`) e a checagem de `last_analysis` vazia em `opt_out_and_opt_in_show_in_the_projection`.
- **14:** `no_session_id_or_codex_publishes_nothing` agora exige a saída `no context` e as duas sessões
  salvas (o hook rodou), e tem o controle positivo (claude-code com id publica). Mutações: publicar para
  Codex; publicar sem id; nunca publicar.
- **15:** `a_launch_failure_does_not_cache_the_unrunnable_ripwire_version` ganhou a versão semeada para
  outro binário, que sobrevive à falha (mutação: não restaurar `loaded_ripwire` quando havia uma).
- **16:** `a_settings_local_that_is_a_directory_still_gets_our_bar_with_a_note` (mutação: um
  `settings.local.json` diretório desliga a barra).
- **17:** `the_status_line_creates_and_changes_nothing_with_existing_state_either` (árvore do state-dir
  e do workspace com tamanho e mtime, antes e depois; sessão com e sem projeção; mutação: `read` cria um arquivo).

**Limpezas:** doc do módulo de `src/cli.rs` quebrada em 110 colunas (18); comentários de largura dos
testes de ordem de descarte corrigidos com os números reais (19: sem detalhes 90 colunas, sem contadores
62, sem modelo 45, sem `hooks on` 32, só prefixo e `ctx` 17; essenciais 44); imports no topo de
`tests/statusline.rs` (20).

**Sem vermelho observável:** a abertura sem `symlink_metadata` (5) e o `O_EXCL` (6) não mudam nada
que um teste sem corrida veja; o teste do FIFO e o do symlink plantado já passavam antes e provam o
código novo pelas mutações acima (o plantado cobre 5000 nomes `tmp<pid>-<n>`).

**Contagem (antes da Revisão):** padrão **416 passados, 2 ignorados**; com `online` **430 passados,
4 ignorados** (eram 397 e 411: 19 testes novos). `cargo tree --locked -e normal | grep -Ei 'reqwest|secrecy|rustls|hyper'`
(CA-10) sem saída.

### Revisão

Uma revisão independente deu "com ajustes"; tudo abaixo foi feito em commits novos, sem reescrever o
histórico.

**Decisões**

- **Nunca mudar um diretório existente (1).** O `tighten` do item 6 dava `chmod 0700` em qualquer
  diretório existente do mesmo dono e sem `sticky`. Um `--state-dir ~` ou `.` (o workspace) seria
  alterado sem volta (e perderia setgid e bits de grupo), contra "nunca escreve no workspace". O
  `tighten` foi removido: o diretório que o código cria (o de estado, se faltar, e o `statusline/`) nasce
  `0700` desde o início, e um existente fica como está. Custo: um diretório de estado antigo e mais
  aberto continua mais aberto (os arquivos dentro seguem `0600`), e o usuário o aperta à mão. Some
  também a falha de `chmod` que derrubava a escrita inteira.
- **Programa `ripwire-broker` exato ou versionado (4).** `starts_with("ripwire-broker")` reivindicava
  `ripwire-brokerage` e `ripwire-broker-wrapper.sh`. Agora o nome é `ripwire-broker` ou
  `ripwire-broker-` seguido de dígito (`ripwire-broker-0.2`). Custo: uma cópia renomeada de outro modo
  (`ripwire-broker.old`) volta a ser tratada como barra alheia e fica como está.
- **Temporários órfãos (11).** Com nomes únicos, o temporário deixado por um crash nunca é reaproveitado.
  Aceito, sem código: é inofensivo para `sessions()`, que só lê `.json`, e `0600`.

**Correções**

| # | Mudança | Teste | Mutação (pega) |
|---|---|---|---|
| 1 | sem `tighten`; diretório criado `0700`, existente intacto (`0755`, `2770` setgid, `1777`) | `existing_directories_keep_their_mode_and_new_ones_are_private` (substitui os dois testes de aperto; vermelho: o diretório mudava) | `chmod 0700` do existente; criar com `0755` |
| 2 | `write_private` recusa diretório de outro uid (compara com o dono do temporário recém-criado, sem `unsafe`; o temporário é removido) | `a_state_directory_owned_by_another_user_is_refused`: usa `/tmp` (do root, gravável por todos), e sai cedo se o dono for o próprio usuário | a comparação sempre aceita |
| 3 | `StateStore::lock` abre com `O_NOFOLLOW` | `the_session_lock_does_not_follow_a_symlink` (vermelho: o alvo era criado) | tirar a flag |
| 4 | o nome do programa é `ripwire-broker` ou `ripwire-broker-<dígito>` | `ownership_is_structural_not_a_substring` (`ripwire-brokerage`, `ripwire-broker-wrapper.sh`, `ripwire-broker-`) e `a_renamed_or_versioned_binary_still_owns_its_bar` (`-1.0.0`, exato) | `starts_with`; sem o nome exato |
| 5 | `sanitize` descarta também U+00AD, U+034F, U+180E, U+2028, U+2029, U+FE00–U+FE0F, U+FFF9–U+FFFB, U+115F, U+1160, U+3164, U+FFA0 e U+E0000–U+E007F | `invisible_format_characters_are_dropped_like_controls` (tabela estendida e vizinhos que ficam; vermelho em U+00AD) | tirar U+2028–2029, as tags e os seletores de variação, um a um |
| 6 | docs: README (tabela de comandos, medição, migração) e PRD (§21.3) dizem que a sessão sem evento e sem fingerprint é ignorada; o handoff, na regra das 20 sessões | n/a | n/a |
| 7 | o teste "não cria nem muda nada" registra também o modo de cada entrada | `the_status_line_creates_and_changes_nothing_with_existing_state_either` | `chmod 0755` do `statusline/` dentro de `read` |
| 8 | a nota `hooks sem dados` só sai se o settings do projeto, depois da mescla, não tem hooks nossos | `the_hooks_note_is_not_printed_when_the_project_already_has_our_hooks` (vermelho: a nota saía) | voltar à condição `!args.hooks` |
| 9 | texto do D-127: `<hash>.tmp<pid>-<n>` | n/a | n/a |
| 10 | `model_label`: `trim_end` antes das reticências | `a_model_name_cut_at_a_space_has_no_space_before_the_ellipsis` (vermelho: "aaa …") | tirar o `trim_end` |
| 11 | aceito, ver acima | n/a | n/a |

O PRD §24.13 D5 e o README documentam a regra do nome do programa.

**Contagem:** padrão **419 passados, 2 ignorados**; com `online` **433 passados, 4 ignorados**.
CA-10 sem saída.

## D-128 — Validação manual da barra e fixture de payload real

**Data:** 2026-10-01. **Pedido do mantenedor.** Fecha as duas pendências do
[D-123](#d-123--a-barra-de-status-é-implementada): a validação manual (§24.10) e a fixture de um
payload real do `statusLine`. Roteiro e resultados anotados em `statusline-manual/ROTEIRO.md` (pasta
local, não versionada).

**Ambiente:** Claude Code **2.1.285**, macOS, binário release deste repositório, workspace de teste
`statusline-manual/ws/` (repositório git com `src/lib.rs` e `Cargo.toml`), hooks instalados com
`install claude-code --hooks --statusline --write`. O settings global do mantenedor tem barra própria,
então o `install` não escreveu a barra (D5, como esperado) e a barra de teste entrou como override em
`ws/.claude/settings.local.json`: primeiro o `capture.sh` (grava o stdin e repassa ao broker), depois,
na segunda rodada, o comando que o `install` imprime.

**Resultado:** nos passos 3.1 a 3.6 a barra, o snapshot em `statusline/` e o `hook-log` bateram
(`inj`, `delivered`, `estimated_tokens`, `session_hits`, `opted_out`, `last_analysis.status`). O
payload real tem `effort.level` (string, `"medium"` → `mid`), `workspace.project_dir` (string),
`model.id`/`model.display_name` e `context_window.used_percentage` (número) com os nomes e tipos de
§24.2/§24.8. `agent` não apareceu (sessão sem `--agent`): **a parte de agente do §24.8 segue sem
prova com payload real.**

**Segunda rodada (passo 6), sem o wrapper:** override com o comando que o `install` imprime
(`'<binário>' statusline --workspace '<ws>' --color never`), sessão nova `2d463a40…`. A barra ficou
`rw-brkr · Opus 5.5 mid · ctx 6% · hooks on · última: atenção · inj 1 · não reenviados 0`, igual ao
snapshot novo dessa sessão (um por sessão × workspace) e ao mesmo comando rodado à mão; nenhum payload
novo foi gravado. Antes de a barra se redesenhar, o mantenedor viu `última: incerta`, e estava
certo: o `UserPromptSubmit` também grava `last_analysis` (com o `status` do envelope), e o envelope
desse prompt tinha `status: "unknown"` (ver a divergência 6). Entre o prompt e o `Stop` a barra
mostrava `incerta`; o `Stop` (`attention_required`) trocou para `atenção`.

**Divergências (registradas, nenhuma corrigida; decisões pendentes):**

1. **`hook-log` não mostra a edição (3.2): o roteiro estava errado; não é divergência do broker.**
   O `hook-log` lista injeções por definição (README: "What the hooks injected in a session",
   "lists the last 5 injections"): imprime `state.log`, que só o `record` preenche, para toda
   resposta que chega ao modelo, PostToolUse incluído. Uma edição aparece como linha `PostToolUse`
   quando injeta (`tests/hooks.rs` exige o log `[1, 2]` de prompt e edição); sem novidade
   (`has_news`), só conta em `stats.events`, como na reprodução das fixtures. Na validação nem isso
   podia acontecer: as edições foram por Bash e o hook não rodou (divergência 2). O passo 3.2 do
   roteiro foi corrigido.
2. **`stats.events` sobe 2 por turno mesmo com edição (3.1, 3.2): não é defeito da contagem;
   é um ponto cego.** Contagem 2 → 4 → 6 → 8. O transcript da sessão mostra que o Claude editou
   `src/lib.rs` pela ferramenta Bash (`echo '…' >> src/lib.rs`), não pelo Edit. O PostToolUse do
   broker só casa `Edit|Write|MultiEdit|NotebookEdit` (`src/install.rs`), então o Claude Code nem o
   chamou; os `PostToolUse:Bash` do transcript são de hooks globais do mantenedor. A contagem está
   certa: as fixtures de `tests/fixtures/hooks/` reproduzidas num state-dir novo dão 1 → 2 → 3
   (prompt, PostToolUse de Edit, `Stop`). **Questão aberta para o §24/hooks:** edição feita por shell
   (`echo >>`, `sed -i`, formatadores, geradores) é invisível ao broker, e o Claude escolheu Bash
   sozinho para uma edição trivial. Ou o matcher passa a incluir `Bash` (e a edição é detectada pela
   árvore do git), ou o limite fica documentado. O roteiro (passo 3.2) passou a pedir o Edit
   explicitamente.
3. **`last_analysis.event` é `"Stop"`, maiúsculo; o roteiro conferia `"stop"`: erro do roteiro.**
   O snapshot do §24.6.3 traz `"event": "Stop"`; `event_name` (`src/hook.rs`) usa os nomes de evento
   do próprio Claude Code (`UserPromptSubmit`, `PostToolUse`, `Stop`), os mesmos do `hook-log`; o
   `snap` de `tests/statusline.rs` usa `"Stop"`. O passo 3.3 do roteiro foi corrigido.
4. **`hooks off` mantém `última: atenção` (3.4): conforme, por desenho; não é divergência.** O
   §24.5.3 preserva "pausa dos hooks e alerta da última análise" juntos, o D2 põe `hooks off` e
   `última: atenção`/`erro` entre os essenciais, e o §24.5.2 resolve a leitura como estado atual
   pelo rótulo ("um resultado antigo sempre aparece como `última`, nunca como saúde atual"). O
   opt-out não apaga `last_analysis`, e testes exigem isso
   (`lines_fit_40_80_and_120_columns_and_shed_in_order`, `extreme_widths_keep_alerts_then_the_prefix`,
   `paths_that_run_no_analysis_leave_the_last_analysis_untouched`). Uma `atenção` aponta obrigação
   aberta que a pausa não resolve; escondê-la iria contra "incerteza não é escondida". O exemplo
   de `hooks off` do §24.5 não tem `última:` só porque não tem análise.
5. **`há …` do `--detail` parece a idade da entrega, mas é a da observação (3.6): o código segue a
   spec; a ambiguidade é de apresentação.** `há` é `now - updated_at`, e `updated_at` é gravado a
   cada hook do broker que roda (prompt, edição, `Stop`, opt-out/opt-in), como o §24.5.2 pede ("a
   idade indica o momento da observação"). Na saída `último contexto ~523 tok · há 18s`, os 18 s
   eram desde o último hook (um `Stop`); a última entrega tinha 290 s. Mas o §24.5.2 põe `há` logo
   depois de `último contexto`, e a leitura natural é "contexto entregue há 18 s". **Decisão
   pendente no §24.5.2:** trocar o rótulo (`visto há`/`atualizado há`), mudar a posição, ou somar a
   idade da entrega (`last_delivery.at`, que o snapshot já guarda) ao `último contexto`. **Fechada no
   [D-130](#d-130--duas-idades-no-detalhe-e-o-primeiro-prompt-sem-conteúdo-não-é-injetado): as duas idades, cada uma com nome.**
6. **Envelope sem itens conta em `inj` (6): a contagem está certa; a questão é se ele deve ser
   injetado.** O `UserPromptSubmit` da segunda rodada entregou `context_for_task · 0 items · ~186
   tokens` (`delivered: 0`), e a barra mostra `inj 1`. O envelope não era vazio: o transcript mostra
   `status: "unknown"` e uma limitação `route_uncertain` ("no trace, symbol, change or docs signal
   …; pass mode … or name a symbol"). Ele chegou ao modelo, e `record` (`src/hook.rs`) conta toda
   resposta que chega, como o §24 define `inj`; `delivered` soma itens, testes, riscos e notas, não
   limitações, por isso 0. **Questão aberta para os hooks:** o primeiro prompt injeta o que o
   `context_for_task` devolver, sem filtro, enquanto o PostToolUse só injeta com `has_news`. Um
   envelope só com limitações (~186 tokens para dizer "não achei nada") pode ser sinal útil ou ruído.
   **Fechada no [D-130](#d-130--duas-idades-no-detalhe-e-o-primeiro-prompt-sem-conteúdo-não-é-injetado): não é injetado.**

**Observações do roteiro:**

- O `refreshInterval: 1` do settings global é herdado pelo override local do `statusLine` e gerou um
  payload por segundo; `"refreshInterval": 3600` no override resolveu. O roteiro (passo 1) deve dizer isto.
- Logo ao abrir, a barra já mostrava `hooks on · última: pronta`, não `hooks sem dados`: havia um
  `Stop` gravado para a sessão. Coerente com o código; o roteiro pode citar.

**Fixture:** `tests/fixtures/statusline/claude_code.json`, o último payload da sessão (depois do 3.5),
em 1 espaço de indentação como as fixtures de hooks. `cwd`, `workspace.current_dir` e
`workspace.project_dir` viram `__WORKSPACE__`, `transcript_path` vira `__TRANSCRIPT__` e
`scratchpad_dir` vira `__SCRATCHPAD__`; sem caminho, nome de usuário ou e-mail. Os outros campos
(custo, `prompt_cache`, `rate_limits`, `session_name`) ficam como vieram, para o teste ler o payload
inteiro.

**Teste novo:** `the_captured_claude_code_payload_reads_its_own_projection` (`tests/statusline.rs`)
publica um snapshot para o `session_id` da fixture e roda `statusline` **sem** `--workspace`: a raiz
sai de `workspace.project_dir` e a barra é
`rw-brkr · Opus 5.5 mid · ctx 6% · hooks on · última: atenção · inj 7 · não reenviados 18`.
Os JSONs sintéticos existentes **não** foram trocados: `SONNET` e o de
`the_manual_example_of_the_spec` conferem os exemplos escritos na spec, e os outros testam bordas
(percentual fora da faixa, tipos errados, Unicode, agente) que um payload real não cobre.

**Contagem:** padrão **420 passados, 2 ignorados**; com `online` **434 passados, 4 ignorados**
(eram 419 e 433).

## D-129 — Edições pelo shell chegam ao hook de edição

**Data:** 2026-10-01. **Pedido do mantenedor.** Desenho em
[proposta-edicoes-por-shell.md](plan/xtd/proposta-edicoes-por-shell.md). Fecha a divergência 2 do
[D-128](#d-128--validação-manual-da-barra-e-fixture-de-payload-real): um `echo >> arquivo` pelo Bash
não chegava ao `context_after_edit`. Em TDD, com uma mutação por teste novo, como no D-127.

**O que mudou**

- O `PostToolUse` do Claude Code passa a casar `Bash` (`install` escreve
  `Edit|Write|MultiEdit|NotebookEdit|Bash`; o Codex não muda).
- Antes de subir o ripwire, `hook::run` tira uma impressão digital da árvore (`git status
  --porcelain=v1 -z --untracked-files=all` com `GIT_OPTIONAL_LOCKS=0`, mais `mtime` e `size` de cada
  arquivo sujo) e a compara com a salva pelo hook anterior. Só um Bash que mudou arquivos segue para o
  `context_after_edit`, com no máximo 50 arquivos (cortados depois do filtro de workspace); um Bash só de
  leitura fica em silêncio (sem saída nenhuma), não sobe o ripwire e não conta evento.
- Só contam os caminhos mudados dentro do workspace canônico (prefixo de `Path`, não de string): num
  workspace que é subdiretório do repositório, uma mudança fora dele não sobe o ripwire. A impressão
  continua cobrindo o repositório inteiro.
- `fingerprint` devolve `Result<Fingerprint, Unusable>`, com o motivo: `NotGit` (não é repositório,
  `git` ausente ou falhou), `TooSlow` (passou dos 500 ms das duas chamadas) ou `TooDirty` (mais de 5000
  entradas no `git status`). Todos dão silêncio, sem mensagem.
- **Cache negativo.** `TooSlow` e `TooDirty` ligam `SessionState.worktree_off` (salvo, omitido quando
  falso): pelo resto da sessão nenhum hook chama o `git`, e um Bash fica sem linha de base, em silêncio e
  sem ripwire; o gate do `Stop` continua cobrindo. Uma sessão nova tenta de novo. `NotGit` não liga a
  chave: o `git` falha rápido e sair do estado é barato. O custo num repositório lento fica limitado a um
  atraso de até 500 ms por sessão.
- A chamada do `git` remove `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE` e `GIT_COMMON_DIR` herdados
  (além de `GIT_OPTIONAL_LOCKS=0`): sob um hook do próprio git eles apontariam para outra árvore.
- A impressão fica em `SessionState.worktree` (salva); `shell_edits` (a lista do comando atual) nunca é
  salva.

**Mudanças e testes**

| # | Mudança | Teste | Mutação (pega) |
| --- | --- | --- | --- |
| 1 | `src/worktree.rs`: `fingerprint` e `changed` (T1) | 11 testes em `tests/worktree.rs`, entre eles `a_subdirectory_workspace_gets_paths_from_the_repository_root`, `odd_file_names_come_through_whole`, `a_rename_reports_the_new_name_and_skips_the_old_field`, `a_held_index_lock_does_not_stop_the_fingerprint`, `too_many_dirty_files_are_too_dirty` (antes `too_many_dirty_files_have_no_fingerprint`) | sem o segundo campo do `R`; `top.join` por `root.join`; sem `out.extend`; `!=` por `==` em `changed`; `> MAX` frouxo; `--untracked-files=no`; sem `-z`; `success().then_some` sem o filtro; `stamp` sempre `None`; `--ignored`: todas pegas. **Não pega:** tirar `GIT_OPTIONAL_LOCKS=0` (ver abaixo) |
| 2 | `respond` ramo `Bash`: usa `shell_edits` no lugar dos arquivos do evento, `mem::take`, corte em 50 depois de `in_workspace`; `SessionState.worktree` salva, `shell_edits` com `serde(skip)` (T2) | `a_shell_edit_gets_the_edit_context_for_the_files_run_found`, `a_shell_command_with_no_files_asks_nothing`, `a_large_shell_change_sends_at_most_the_cap`, `a_shell_deletion_still_reaches_the_edit_context`, `shell_edits_are_never_saved_and_the_fingerprint_is` | usar sempre os arquivos do evento; `clone` em vez de `mem::take`; sem o corte; `serde(skip)` por `serde(default)`: todas pegas |
| 3 | `run`: impressão antes do ripwire para todo evento do Claude Code menos o `Stop`; Bash sem mudança, opt-out ou sem git ficam em silêncio (T3) | `a_read_only_command_never_starts_ripwire`, `a_command_that_changed_a_file_goes_on_to_ripwire`, `an_edit_moves_the_baseline_so_the_next_command_is_not_blamed`, `without_a_baseline_nothing_is_blamed`, `opted_out_commands_stay_silent_and_still_move_the_baseline`, `outside_git_a_command_is_silent`, `stop_does_not_take_a_fingerprint` | tirar o `return None`; tirar `\|\| state.opted_out`; impressão só no Bash; `(None, Some(a))` como tudo mudado; `!= Event::Stop` por `true`: todas pegas. **Não pega** nos testes da CLI: tirar `state.shell_edits = changed;` (ver abaixo) |
| 4 | `install`: matcher do Claude Code ganha `Bash`; reinstalar sobre o matcher antigo troca o grupo, sem duplicar (T4) | `install_claude_code_merges_idempotently_and_keeps_foreign_keys` (asserção atualizada), `reinstalling_over_an_old_matcher_adds_bash` | os dois vermelhos antes da mudança; o matcher antigo de volta os derruba |
| 5 | Fixture `tests/fixtures/hooks/claude_code_post_tool_use_bash.json`, gravada do Claude Code 2.1.285 (caminhos, transcript e `scratchpad_dir` trocados por `__WORKSPACE__`, `__TRANSCRIPT__`, `__SCRATCHPAD__`) (T5) | `a_real_bash_payload_after_a_shell_edit_injects_the_edit_context` (ripwire real, o caminho inteiro) | tirar `state.shell_edits = changed;`: pega (saída vazia, `EOF`) |
| 6 | `worktree::Unusable` (`NotGit`/`TooSlow`/`TooDirty`, `switches_off`), `fingerprint_within(root, budget)`, verificação do prazo antes de cada `git` (revisão final) | `a_directory_outside_git_has_no_fingerprint` e `too_many_dirty_files_are_too_dirty` (adaptados), `a_spent_budget_is_too_slow` (novo) | `TooDirty` por `NotGit`; `switches_off` sempre `true`; prazo esgotado antes do `git` como `NotGit`: todas pegas |
| 7 | `SessionState.worktree_off` e o cache negativo em `run`; o estado é salvo quando a chave liga num Bash silencioso (revisão final) | `a_slow_git_switches_detection_off_for_the_session` (`git` falso no `PATH` do filho que dorme 2 s), `a_slow_git_on_a_first_shell_command_is_remembered`, `a_too_dirty_tree_switches_detection_off_for_the_session` (5001 arquivos, `git` real atrás de um contador) | timeout como `NotGit`; ignorar a chave (lento e sujo); não salvar quando só a chave mudou (pega só no teste do primeiro Bash; o do prompt salva pelo caminho do prompt): todas pegas |
| 8 | `run`: só caminhos sob o `root` canônico (revisão final) | `a_change_outside_a_subdirectory_workspace_stays_silent` (com controle positivo dentro de `sub/`) | tirar o `retain`: pega (saída `no context` de um ripwire ausente) |
| 9 | `git` sem `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`, `GIT_COMMON_DIR` herdados (revisão final) | `an_inherited_git_dir_does_not_redirect_the_fingerprint` (as quatro no ambiente do filho; espera a árvore limpa do workspace) | manter cada uma das quatro, uma por vez: todas pegas |
| 10 | Codex não tira impressão (revisão final, só teste) | `codex_events_never_take_a_fingerprint` (prompt e `PostToolUse` do Codex; `worktree` fica `None`, `worktree_off` falso) | tirar `args.host == Host::ClaudeCode`: pega |

Total: 11 + 5 + 7 + 1 + 1 = 25 testes novos na primeira rodada (o da linha 4 ao lado de uma asserção
atualizada), mais 7 na revisão final (linhas 6 a 10: 1 em `tests/worktree.rs`, 6 em `tests/cli.rs`),
32 ao todo. Os testes da CLI põem o `git` falso e as variáveis `GIT_*` só no ambiente do processo filho
(`run_with_env`), nunca no do processo de teste. Na linha 3,
`an_edit_moves_the_baseline_so_the_next_command_is_not_blamed` difere do roteiro do plano (ver abaixo).

**Decisões e desvios**

- **Desvio da spec §4.4.** A spec tirava a impressão "depois de decidir a resposta". Aqui ela sai em
  `hook::run`, antes de o ripwire subir, em todo evento do Claude Code menos o `Stop`. É equivalente,
  porque um hook nunca edita arquivos: a árvore é a mesma antes e depois da decisão, e tirá-la antes
  permite não subir o ripwire num Bash só de leitura.
- **Teste alterado na Tarefa 3.** `an_edit_moves_the_baseline_so_the_next_command_is_not_blamed`, do
  roteiro, ganhou um `shell("ls")` depois do prompt. Sem ele, a mutação "impressão só no Bash" passava
  por silêncio (sem linha de base, nada é atribuído, e o teste esperava silêncio).
- **Timeout ou falha do `git`** (500 ms) troca a linha de base salva por `None`; o próximo Bash que
  editar não tem comparação e não é atribuído (spec §5.2). Timeout e excesso de entradas, desde a
  revisão final, também desligam a detecção pela sessão (cache negativo acima).
- **Workspace num subdiretório do repositório, nomes com espaço/acento/aspas, `git mv`, `index.lock`
  presente e `rm`:** cada um tem teste (T1 e T2), por serem as entradas que a spec implica e não lista.

**Mutações que nenhum teste pegou**

- **Tirar `GIT_OPTIONAL_LOCKS=0`.** O teste do `index.lock` não a vê: com o lock retido, a escrita
  opcional do índice pelo `git` é um no-op silencioso, e numa fixture com o índice fresco não há o que
  atualizar. Pegá-la exigiria uma fixture de índice desatualizado sem lock. Fica registrada; a variável
  continua no código por prevenção.
- **Tirar `state.shell_edits = changed;` em `run`.** Os testes da CLI da Tarefa 3 não a pegam (sem
  ripwire, a execução falha antes de `respond`), mas o teste da Tarefa 5, com ripwire real, pega.

**Custo (Tarefa 6)**

Release, Apple M3, Darwin 27.0.0, 50 execuções, `--ripwire /nonexistent/ripwire` (o ripwire real
nunca rodou fora do repositório). Processo inteiro do hook para um Bash só de leitura, comparado ao
`git status` sozinho:

| Repositório | Hook p50 / p95 / máx | `git status` p50 / p95 / máx | Entradas sujas |
| --- | --- | --- | --- |
| ceci_app (2.503 arquivos rastreados) | 21,7 / 24,8 / 25,9 ms | 13,5 / 14,7 / 15,1 ms | 2 |
| ripwire-broker | 16,4 / 17,6 / 24,9 ms | 6,3 / 6,7 / 6,7 ms | 0 |

O critério passa no ceci_app, que é um repositório **médio**. O critério da spec é para um repositório
**grande**, e a primeira versão do PR #39 não o mediu. Medido depois, a pedido do mantenedor, num clone
raso do kernel Linux (96.049 arquivos rastreados, 13 entradas sujas pela colisão de maiúsculas do
macOS), ele **falhava**:

| Linux, antes | p50 | p95 |
| --- | --- | --- |
| hook, Bash só de leitura (processo inteiro) | 244,8 ms | 248,9 ms |
| `git status --untracked-files=all` sozinho | 233,5 ms | 240,6 ms |
| só os não rastreados (`ls-files -o`) | 175,1 ms | 180,3 ms |
| só os rastreados (`-uno`) | 68,5 ms | 70,0 ms |

O `git status` ficava abaixo do limite de 500 ms, então o cache negativo nunca disparava, e **todo**
hook da sessão pagava ~250 ms. Nem só os rastreados cabem nos 50 ms, e os aceleradores do próprio git
(`core.untrackedCache`, `core.fsmonitor`) exigem mudar a configuração do usuário ou escrever no índice,
o que o código evita de propósito.

**Desligar no portão (decisão do mantenedor).** Uma impressão que leva mais de `SLOW_FINGERPRINT`
(50 ms, o portão da spec) conta em `SessionState.slow_fingerprints`; com `SLOW_FINGERPRINTS_OFF` (2)
seguidas, a detecção se desliga pelo resto da sessão, como num timeout. A primeira lenta ainda é usada,
porque pode ser cache frio; uma rápida zera a contagem. Duas, e não uma, também evitam que um teste sob
carga desligue a detecção por acaso. Depois:

| Repositório | primeiros 3 hooks | Bash só de leitura seguintes (p50 / p95) | detecção |
| --- | --- | --- | --- |
| Linux | 641, 252, 3 ms | 2,7 / 3,3 ms | desligada (2 lentas) |
| ceci_app | 56, 26, 26 ms | 24,6 / 25,7 ms | ligada |

| Mudança | Teste | Mutação (pega) |
| --- | --- | --- |
| contar impressões acima de 50 ms; duas seguidas desligam; uma rápida zera | `one_fingerprint_over_the_gate_is_still_used`, `two_fingerprints_in_a_row_over_the_gate_switch_detection_off`, `a_fast_fingerprint_resets_the_slow_count` (um `git` real atrás de um `sleep 0.06`) | desligar com uma (`SLOW_FINGERPRINTS_OFF = 1`); não zerar; não salvar quando só a contagem muda; nunca lenta — todas pegas |

Com 100 ms de `sleep` no `git` falso, o teste das duas seguidas passava em paralelo pelo motivo errado
(o timeout de 500 ms disparava sob carga); com 60 ms ele só passa pela regra nova.

**Revisão do CodeRabbit no PR #39.** Três achados "Major", corrigidos antes do merge:

| # | Achado | Mudança | Teste | Mutação (pega) |
| --- | --- | --- | --- | --- |
| 1 | a linha de base não era ligada ao repositório: uma sessão que passasse do repositório A ao B veria a sujeira de B como edição | `Fingerprint.top` (raiz do repositório, `serde(default)` para estados antigos); `changed` devolve nada entre repositórios diferentes | `a_fingerprint_of_another_repository_is_no_baseline`; `a_clean_tree_has_an_empty_fingerprint` exige o `top` | tirar a comparação de `top` — pega |
| 2 | o prazo de 500 ms não valia durante os `stat` dos arquivos sujos | o laço confere o prazo a cada entrada e devolve `TooSlow` | nenhum determinístico (um sistema de arquivos lento não se simula com estabilidade); a regra dos 50 ms já mede a impressão inteira, `stat` incluído | tirar a conferência — **não pega** |
| 3 | um `git` (ou invólucro) que sai deixando um processo com o stdout aberto prendia o hook no `join` do leitor, sem prazo | o leitor manda o resultado por um canal, e o hook espera com `recv_timeout` até o prazo; o leitor que sobra é abandonado e termina quando o pipe fecha | `a_git_that_leaves_its_output_open_cannot_hang_the_hook` (um `git` falso com `sleep 5 &`: o hook volta em ~1 s, e não em ~6 s, e a detecção se desliga) | `recv()` sem prazo — pega (5,7 s) |

**Pendência aberta: `bashEditDiff`.** Na captura, o payload do `PostToolUse` do Bash no Claude Code
2.1.285 trouxe `tool_response.bashEditDiff` com `files[{filePath, hunks}]`, `moreFiles` e
`changedFiles` (caminhos absolutos): o próprio host diz quais arquivos o comando mudou. O mantenedor
decidiu manter a impressão do git nesta rodada. Investigar o `bashEditDiff` (semântica quando nada
mudou, `moreFiles`, estabilidade e documentação, a versão que o introduziu) fica como pendência: ele
pode substituir ou complementar a impressão, com atribuição exata e sem depender do git. **Fechada no
[D-131](#d-131--a-lista-do-próprio-claude-code-substitui-a-impressão-do-git): a lista do host vale quando existe, e a impressão fica de reserva.**

**Contagem:** `cargo test --all-targets --locked`: **451 passados, 2 ignorados**; com
`--features online`: **465 passados, 4 ignorados** (D-127: 419 e 433; 32 testes novos, 7 deles da
revisão final), somando todas as linhas `test result:`.
Com o D-128 (PR #38) mesclado no branch: **452 passados, 2 ignorados**; com `online` **466
passados, 4 ignorados** (o teste do D-128; a correção pedida pelo CodeRabbit no teste dele não muda a
contagem). Com o desligamento no portão de 50 ms: **455 passados, 2 ignorados**; com `online` **469
passados, 4 ignorados** (3 testes novos). Com as correções da revisão do CodeRabbit: **457 passados, 2 ignorados**;
com `online` **471 passados, 4 ignorados** (2 testes novos). CA-10
(`cargo tree --locked -e normal | grep -Ei 'reqwest|secrecy|rustls|hyper'`) sem saída.

## D-130 — Duas idades no detalhe, e o primeiro prompt sem conteúdo não é injetado

**Data:** 2026-10-01. **Pedido do mantenedor.** Fecha as divergências 5 e 6 do
[D-128](#d-128--validação-manual-da-barra-e-fixture-de-payload-real), com a opção que ele escolheu em
cada uma.

**Divergência 5 — as duas idades, cada uma com nome.** O `há …` do `--detail` era a idade do snapshot
(`updated_at`, gravado a cada hook), mas, logo depois de `último contexto`, lia-se como a idade da
entrega. Agora são dois segmentos: `último contexto ~523 tok há 290s` (de `last_delivery.at`) e
`visto há 18s` (de `updated_at`). `dados antigos` continua seguindo a idade do snapshot. O §24.5.2 e o
README mudaram junto.

**Divergência 6 — o primeiro prompt sem conteúdo não é injetado.** O primeiro prompt injetava o que o
`context_for_task` devolvesse; um envelope só com limitações (o `route_uncertain` da validação, ~186
tokens) custava tokens e não dava nada para agir. Agora, sem itens, testes, riscos nem notas
(`carries_content`), o hook fica em silêncio, como o PostToolUse sem `has_news`: nada é injetado, nada
conta em `inj`, nada entra no `hook-log`. A análise (`last_analysis`, `unknown`) é gravada antes, e a
barra ainda mostra `última: incerta`. O evento continua contando em `events`.

| Mudança | Teste | Mutação (pega) |
| --- | --- | --- |
| `último contexto … há <idade da entrega>` e `visto há <idade do snapshot>` | `detail_adds_delivered_reuse_last_context_and_age` (entrega a 970, snapshot a 1.000, agora 1.020: `há 50s · visto há 20s`), `token_counts_show_whole_below_a_thousand_and_drop_a_zero_decimal`, `age_counts_seconds_minutes_and_hours_and_a_future_stamp_is_zero` (vermelhos antes) | idade da entrega calculada do `updated_at` — pega |
| `UserPromptSubmit` sem conteúdo → silêncio, análise gravada | `a_first_prompt_with_only_limitations_injects_nothing_but_records_the_analysis` (vermelho antes: injetava) | sempre injetar — pega; tirar só o termo das notas de `carries_content` — **não pega** (nenhum teste monta um envelope só com notas) |

**Contagem:** padrão **458 passados, 2 ignorados**; com `online` **472 passados, 4 ignorados** (eram 457
e 471: 1 teste novo; os 3 do detalhe foram ajustados). CA-10 sem saída.

## D-131 — A lista do próprio Claude Code substitui a impressão do git

**Data:** 2026-10-01. **Pedido do mantenedor** ("investigar, depois preferir"). Fecha a pendência
`bashEditDiff` do [D-129](#d-129--edições-pelo-shell-chegam-ao-hook-de-edição).

**Investigação.** Sete payloads reais do `PostToolUse` do Bash (Claude Code 2.1.285, um comando por
chamada, numa sessão do workspace de teste):

| Comando | `bashEditDiff` | `changedFiles` | `files` (com hunks) | `moreFiles` |
| --- | --- | --- | --- | --- |
| `cat src/lib.rs` (só leitura) | ausente | — | — | — |
| `echo x > /tmp/…` (fora do workspace) | ausente | — | — | — |
| `git diff …; cp … /private/tmp/…` (escrita fora do workspace) | ausente | — | — | — |
| `git checkout -- src/lib.rs` (reverter) | presente | 1 | 1 | 0 |
| `rm novo.txt` (apaga um não rastreado) | presente | 1 | 1, com `"deleted": true` | 0 |
| criar 60 arquivos | presente | **60 (todos)** | 5 | 55 |
| `rm gen_*.txt` (apagar os 60) | presente | **60 (todos)** | 5 | 55 |

A captura do D-129 mostrou também uma edição de arquivo rastreado (`echo >> src/lib.rs`, 1 caminho).
Conclusões: o campo só aparece quando algo mudou **dentro do workspace**, e nunca vem vazio;
`changedFiles` traz **todos** os caminhos, absolutos (o `files` com diff para em 5, e `moreFiles` conta o
resto); reverter, apagar e criar não rastreado contam. O campo não é documentado, e a ausência não
distingue "nada mudou" de "versão sem o campo".

**Desenho.**

- O primeiro payload de Bash com `bashEditDiff` grava `SessionState.host_reports_bash_edits` e apaga a
  impressão guardada.
- Com a marca: o campo presente dá os arquivos editados (`changedFiles`, cortados ao workspace e a 50,
  sem chamar o `git`); o campo ausente é "nada mudou" (silêncio, sem ripwire, sem evento). Nenhum hook da
  sessão tira impressão: o custo do `git` vai a zero, em qualquer tamanho de repositório.
- Sem a marca (versões que não mandam o campo, ou antes do primeiro comando que mude algo): a impressão
  do D-129 continua, com os mesmos limites e desligamentos.
- O corte ao workspace aceita o caminho como o host o escreve e a raiz canônica (no macOS, `/var/…` e
  `/private/var/…`).

**Custo, se a hipótese falhar:** se o host omitir o campo numa mudança real do workspace (um caso que a
captura não mostrou), essa edição fica sem contexto no meio do turno; o gate do `Stop` continua vendo.

| Mudança | Teste | Mutação (pega) |
| --- | --- | --- |
| `host_bash_edits` lê `changedFiles` | `the_hosts_own_list_of_changed_files_is_used` (fixture real de 60 arquivos, nada mudou no disco: só a lista do host faz disso uma edição) | campo nunca lido — pega (3 testes) |
| com a marca, sem o campo: silêncio e nenhum `git` | `once_the_host_reports_a_command_without_the_field_changed_nothing_and_git_rests` (`git` falso com contador) | `git` continua rodando — pega (3); impressão mantida — pega |
| lista cortada ao workspace; a marca é salva mesmo quando a resposta é silêncio | `the_hosts_list_is_cut_to_the_workspace` | sem o corte — pega; marca não salva no silêncio — pega |
| ripwire real com a lista do host | `a_real_bash_payload_naming_its_changed_file_injects_the_edit_context`; o teste do D-129 tira o campo do payload e cobre a impressão de reserva | — |

Fixture nova: `tests/fixtures/hooks/claude_code_post_tool_use_bash_many.json` (o comando dos 60
arquivos, com `__WORKSPACE__`, `__TRANSCRIPT__` e `__SCRATCHPAD__`, sem dado pessoal).


**Contagem:** padrão **461 passados, 2 ignorados**; com `online` **475 passados, 4 ignorados** (eram 457
e 471: 4 testes novos). Com o D-130 (PR #40) mesclado: **462 passados, 2 ignorados**; com `online`
**476 passados, 4 ignorados**. CA-10 sem saída.

## D-132 — Documentação alinhada ao D-131

Revisão da documentação e do diagrama depois do D-128 a D-131. Nenhuma mudança de código.

- **`integrations/claude-code/settings.json`:** o matcher do `PostToolUse` era
  `Edit|Write|MultiEdit|NotebookEdit`. Desde o [D-129](#d-129--edições-pelo-shell-chegam-ao-hook-de-edição)
  o `install` grava `Edit|Write|MultiEdit|NotebookEdit|Bash`; quem copiasse o exemplo, que o README
  indica, ficaria sem as edições feitas pelo shell. O exemplo agora é igual ao do `install`. O do
  Codex já batia.
- **PRD:** o cabeçalho, o roadmap (§19) e o §24 diziam que a validação manual e a fixture real
  estavam pendentes. Agora apontam para o D-128 e dizem como cada divergência foi fechada. O campo
  `agent` (§24.8) fica registrado como ainda não visto num payload real.
- **`handoff.md`:** estado até o D-131, contagem de testes (462 e 476), o `src/worktree.rs` em
  "Onde está o quê", e o campo `agent` como pendência nova.
- **Diagrama (`spec/diagrams/`):** ele parou antes da barra de status
  ([D-115](#d-115--diagrama-de-arquitetura-versionado)). Ganhou dois nós e três ligações:
  - **Status line** (`src/statusline.rs`, `src/statusline_state.rs`): o host manda o JSON do
    `statusLine`, e o comando só **lê** o estado que os hooks escrevem (tracejado: não chama o
    broker nem o ripwire);
  - **git** (`status --porcelain`): o hook pergunta se um comando do shell mudou arquivos (D-129).
    A ligação omite o caminho do D-131, em que a lista vem do próprio host e o `git` não é chamado;
  - o estado de sessão passa a citar `src/statusline_state.rs`, o hook cita `src/worktree.rs`, e a
    ligação entre os dois vira `writes`;
  - uma visão guiada nova, **Status bar**, e a do modo automático inclui o `git`.

  As referências agora apontam para o commit `db84cf3` (o `guarded_call` desceu da linha 708 para a
  715). Para caber em 1440×900 sem rolagem, as faixas foram aproximadas em vez de o texto encolher.
  A primeira versão falhou nisso: com 110 px a mais de altura, a página rolava 73 px.

  Verificação: `validate --quality showcase` com 9/9 checagens, 0 erros, 0 avisos e 0
  cruzamentos. `deliver`: especificação sha256 `d9e3c1fd…` (9429 bytes), HTML `3e343a37…`
  (725607 bytes), 21 referências de fonte verificadas. `visual-check` no Chrome, numa cópia com o
  mesmo sha256: sem rolagem em 1440×900, 1600×1000, 1920×1080 e 2048×1320, menor texto projetado de
  6,6 px a 1440 (mínimo 6). As capturas não foram versionadas, como no D-115.
- **Correção de uma afirmação minha:** eu disse que o archify não estava instalado nesta máquina.
  Estava, mas como skill em `~/.agents/skills/archify/`, fora do `PATH` e dos plugins onde procurei.
- **Planos (`spec/plan/`) não foram mexidos:** são o registro do que foi planejado, não o estado.

## D-133 — Auditoria da documentação contra o código

**Data:** 2026-10-02. Pedido do mantenedor: verificar se a documentação está desatualizada em relação
ao código. Nenhuma mudança de código.

**Método.** Cada flag do `--help` dos dois binários procurada no README e no PRD; as variáveis de
ambiente lidas pelo código; os parâmetros e orçamentos das tools em `src/mcp.rs`; os tipos de
limitação e de `source.basis` citados no skill; as constantes de `src/hook.rs`, `src/worktree.rs`,
`src/statusline.rs` e `src/online/` contra os números do README e do §8.4; as fixtures em
`tests/fixtures/`; e a contagem de testes (padrão **462 passados, 2 ignorados**; com `online`
**476 passados, 4 ignorados**, igual ao `handoff.md`).

**O que estava faltando ou desatualizado:**

- **`--edit-interval-ms` não aparecia em lugar nenhum fora do changelog.** O README e o §8.4 diziam
  que cada edição recebe `context_after_edit`, mas desde o
  [D-106](#d-106--uma-rajada-de-edições-é-uma-pergunta-não-uma-por-edição) uma edição dentro da
  janela (1000 ms) não pergunta nada e os arquivos vão com a próxima; só os 32 primeiros arquivos
  distintos da rajada são guardados, e os demais ficam para o `Stop` (o comentário de
  `MAX_HELD_EDITS` dizia "as mais recentes", mas o código guarda as primeiras; o comentário foi
  corrigido no PR seguinte). Os dois ganharam o parágrafo,
  com os orçamentos dos hooks (1500 no prompt, 800 depois de uma edição), que também não estavam lá.
- **README, fixtures:** dizia que as de `tests/fixtures/hooks/` vinham do Claude Code 2.1.283. As
  duas de `Bash` vêm da 2.1.285 (D-129, D-131), e não citava `tests/fixtures/statusline/` (D-128) nem
  `tests/fixtures/eval/` (sintética).
- **README, `ripwire-eval`:** `--broker`, `--ripwire`, `--timeout-s` (1800) e `--check-timeout-s`
  (600) só estavam no `--help`.
- **README:** `prompt --budget N` e `--jev-provider typesafe` (este já estava no §23.6).

**Conferido e sem mudança:** variáveis de ambiente, versão mínima do ripwire (0.6.4), toolchain
(1.98.1), orçamentos e pisos das tools (2500/1500/1800, 256 e 512 com `--online`), limites do modo
online, da barra de status e da impressão do git, os exemplos de `integrations/` e o skill. Flags que
só o README documenta (`--codex-home`, `--redact-workspace`, `--log-refs`, `--summarizer-timeout-ms`)
ficam assim: o PRD não é referência de CLI.

**Nota de método:** o primeiro laço que comparou as flags usou `for f in $flags` no zsh, que não
divide a variável, e respondeu "nada faltando". É a armadilha já listada no `handoff.md`.

## D-134 — Plano de implementação do `--memory`

**Data:** 2026-10-03 12:36.

**Decisão:** o PRD [`docs/jev-mem-prd.md`](../docs/jev-mem-prd.md) (v0.2) ganha um plano de
implementação, [`spec/plan/jev-mem-plan.md`](plan/jev-mem-plan.md). Nenhum código de produção entra
com ele.

**O que o plano fixa:**

- **TDD por tarefa, como condição de "feito":** teste vermelho na costura pública, visto falhar
  pelo motivo esperado; o menor código que o faz passar; mutação que prova que o teste morde; a
  documentação afetada; os portões locais. Só então a tarefa é marcada, com a linha dela no
  registro de evidência.
- **Seis fases**, na ordem do PRD §15: contratos; store e coleta (build padrão, sem rede);
  controle Jev (feature `online`); leitura e host; consolidação; avaliação; e um fechamento com
  auditoria e incorporação ao PRD principal. Cada critério verificável do PRD §14 tem tarefa.
- **Fica em `spec/plan/`**, com os planos das outras fases; o PRD que ele implementa continua em
  `docs/`, por ainda ser proposta.

**Achados da validação contra o código** (tabela V1 a V16 do plano). Os que mudam o que o PRD
supõe:

- o estudo que o PRD §1 dá como ausente está no checkout (`docs/jev-mem.md` e o PDF, com o mesmo
  SHA-256); a reconciliação é a primeira tarefa;
- `memory drain --online` colide com o D-064 (`--online` só no `serve`);
- o PRD não diz como o hook liga a coleta, nem o que reativa a coleta depois de `forget --all`;
- o texto MCP hoje é o próprio JSON do envelope (`src/mcp.rs`), então a seção legível do PRD §11
  muda o bloco de texto;
- o portão de fixtures do CI recusa strings com cara de credencial: os dados sensíveis dos testes
  de admissão são montados dentro do teste, não em arquivo.

**Pendente do mantenedor:** PD-1 a PD-5 do plano. Cada uma bloqueia só a tarefa indicada.

**Verificado:** linha de base no `master` em `60c77b9`: `fmt`, `clippy` (padrão e `online`),
462 testes (2 ignorados) e 476 com `online` (4 ignorados), CA-10 e a guarda de fixtures, tudo
verde. O teste de exemplo do plano (T1.1) foi compilado contra o código e falha pelos motivos que
o plano declara; `tests/cli.rs` não mudou.

## D-135 — Decisões PD-1 a PD-5 do `--memory`

**Data:** 2026-10-03 12:50.

**Decisão:** o mantenedor aceitou as cinco propostas que o plano
([D-134](#d-134--plano-de-implementação-do---memory)) deixou pendentes.

| ID | Decisão | Tarefa do plano |
| --- | --- | --- |
| PD-1 | `memory add --workspace PATH --file PATH` entra neste incremento, na Fase 1, local e sem rede, como no PRD jev-mem §5.2 | T1.13 |
| PD-2 | `--online` passa a valer para `serve` **e** `memory drain`, e só para eles; é uma exceção explícita ao [D-064](#d-064--cache-diagnóstico-e-integração-proposta), não a revogação dele | T2.11 |
| PD-3 | O hook liga a coleta com `hook … --memory`: publica no spool local, nunca faz HTTP e não implica `--online`; o instalador grava a flag só com `install --memory` | T1.15, T1.16 |
| PD-4 | Depois de `forget --all`, um marcador `revoked` no store impede a coleta; só o comando novo e local `memory resume --workspace PATH` o remove | T1.12 |
| PD-5 | A Fase 2 (controle Jev) pode começar antes de fechar as medições do `--online`, atrás de `--memory` e declarada experimental | Fase 2 |

**Consequência:** nenhuma tarefa do plano fica bloqueada por decisão. As superfícies novas
(`memory add`, `memory resume`, `hook --memory`, `install --memory`, `memory drain --online`) ainda
não estão no PRD jev-mem §4: levá-las para lá é a T0.2 do plano. Nenhum código mudou.

## D-136 — Fase 0 do `--memory`: PRD jev-mem v0.3

**Data:** 2026-10-03 13:05.

**Decisão:** as duas tarefas da Fase 0 do [plano](plan/jev-mem-plan.md) estão feitas, sem código.
O PRD [`docs/jev-mem-prd.md`](../docs/jev-mem-prd.md) passa à v0.3.

**T0.1, estudo reconciliado.** A v0.2 dava o estudo e o PDF como ausentes. Os dois estão no
repositório, e o PDF tem o mesmo SHA-256 da cópia lida (`413c5924…5e87`). O estudo
[`docs/jev-mem.md`](../docs/jev-mem.md) foi confrontado seção por seção com o PDF (texto extraído,
Tabelas 1–2, Appendix B), com o código e com o PRD. O resultado é o novo §2.4 do PRD:

- **O que confere:** os números do LoCoMo e os baselines de cada um (+11,0% e −36,7% sobre MAGMA,
  6,6× sobre Nemori), o algoritmo de escrita, consolidação e leitura com todos os limiares e
  limites, a descrição do `--online` atual (D-046, `src/notes.rs`, `src/broker.rs`), a
  impossibilidade de o servidor MCP chamar o modelo da sessão e as referências internas.
- **Duas imprecisões do estudo:** a consolidação é a cada 20 escritas Jev *bem-sucedidas*, e o
  timestamp do paper é de observação, não do evento (Appendix B.1). O PRD já tratava as duas
  (§9, §5.4).
- **Seis divergências, todas decididas a favor do PRD:** a flag fora do `serve` (D-135); a
  consulta e a preferência tiradas do prompt, que o PRD não persiste (§5.2, §10); sqlite e o hash
  do workspace sem worktree (§3, §5.1); tempo por mtime/commit (§5.4); `role: memory` (§11);
  `--memory` *exigir* `--online` em vez de implicá-lo, e a comparação com Mem0 (§4, §14).
- **Dois pontos do §2.2 atacavam a transcrição, não o estudo:** ele diz que um System One local
  não existe *no broker*, o que é verdade, e registra a escrita sem filtro como a do paper.

O §1, a última linha do §2.2, o §15 e o §17 deixam de falar em pendência.

**T0.2, superfícies do D-135 no PRD.** A tabela do §4 ganha `memory add`, `memory resume`,
`hook … --memory` e `install … --memory`, e a linha de `memory drain` diz que é a exceção ao
[D-064](#d-064--cache-diagnóstico-e-integração-proposta). O §6 nomeia o marcador `revoked`; o
CA-2 e o §16 passam a cobrir os quatro subcomandos locais e as duas portas de `--online`. A
pendência que o D-135 deixou para a T0.2 está fechada.

**Verificado:** os testes vermelhos do plano falham no PRD v0.2 (`grep "não foram encontrados"`
encontra; o `grep` das superfícies novas não encontra nada) e passam na v0.3. Portões locais
verdes; nenhum arquivo de código mudou.

## D-137 — Fase 1 do `--memory`: store e coleta

**Data:** 2026-10-03 15:12.

**Decisão:** a Fase 1 do [plano](plan/jev-mem-plan.md) está feita, uma tarefa por commit, cada
uma com o teste vermelho visto falhar, o código mínimo, mutação que derrubou o teste, a
documentação afetada e os cinco portões verdes. O registro de evidência do plano (§9) tem a
linha de cada tarefa. Nada de rede: tudo no build padrão, e o CA-10 continua valendo.

**O que entrou:** `--memory` (implica `--online`) e as cinco opções `--memory-*` com faixas;
`src/memory/` com o registro `memory/v1` e seus limites, a identidade (workspace com git-dir e
common-dir, entidades, `content_hash`, `node_id`), a admissão com o renderizador
`memory-observation/v1`, o relógio injetável e a sequência, e o store
(`<state-dir>/memory/<workspace_id>/`, 0700/0600) com spool, snapshot durável, tetos, lock de
escritor, retenção, `forget` com tombstones e o marcador `revoked`; os comandos locais
`memory status|forget|add|resume`; a coleta depois do envelope em `context_after_edit` e
`context_before_finish`; `hook … --memory`; `install --memory` e a linha `memory` do `doctor`.
Testes: 462 → 512 no build padrão, 476 → 526 com `online`.

**Decisões tomadas no caminho:**

- **A T1.7 veio antes da T1.6.** O vermelho da T1.6 ("mtime e commit não mudam o registro")
  precisa do construtor de observações, que é a T1.7.
- **`ingest_seq` é dado na incorporação, sob o lock**, não no hook: o hook não espera lock. O
  `content_hash` já excluía a sequência, então a identidade não muda.
- **PII é só e-mail.** Uma regra de sequência longa de dígitos recusaria nomes de migração
  (`20260101120000_create.exs`), comuns no corpus do A/B. Segredos: prefixos conhecidos
  (`sk-`, `AKIA`, `ghp_`…), JWT e atribuições (`password=`…). Conservador, sem promessa de pegar
  tudo, como o PRD §5.2 pede.
- **A tombstone do `memory forget` dura 365 dias**, a maior retenção permitida: o comando não
  sabe com que retenção o servidor roda. O hook guarda com a retenção padrão de 30 dias, porque
  não recebe `--memory-retention-days`.
- **O marcador `revoked` é gravado antes de apagar** no `forget --all`: uma queda no meio nunca
  deixa a coleta ligada. Ele vale contra `--memory` depois de reiniciar (achado do CodeRabbit no
  PR da Fase 0, levado ao PRD §6).
- **A coleta espera no máximo 25 ms** e nunca mais de 4 escritas em voo; o que passa disso conta
  como `unconfirmed`, nunca como durável. Uma resposta `unknown` não vira observação.
- **O `serve --memory` ainda não liga a coleta das tools.** Ligar no binário pede credencial e
  uma sessão MCP de ponta a ponta para testar; vai para a T2.11, junto com o worker. Nesta fase o
  binário coleta pelos hooks; as tools coletam no núcleo do broker, que está testado.
- **Os testes de processo do hook ficaram em `tests/cli.rs`**, ao lado da infraestrutura e2e, e
  rodam só com o ripwire real (pulados sem ele, como os demais e2e). Os testes em processo
  (`tests/hooks.rs`) rodam no CI; dois deles nasceram verdes, porque o hook já usa o broker da
  T1.14, e ficaram como caracterização, com mutação provando que mordem.
- **`integrations/` não mudou:** nada novo chega ao agente nesta fase. A T3.11 atualiza a skill
  quando `memories[]` existir.

**O que ficou sem teste, e por quê:** a comparação de uid do dono do store (exige root para criar
um arquivo de outro usuário) e o `sync` do diretório (exige queda de energia). Um mutante
equivalente: o git-dir no `workspace_id`, que é determinado pela raiz e pelo common-dir; fica
porque o PRD §5.1 o nomeia.

**SLO do hook (PRD §8.2), medido à mão em release com o ripwire real:** 60 pares alternados, p95
+6,9 e +4,1 ms, p99 +3,6 e −0,9 ms sobre um hook de cerca de 80 ms. A primeira medição, sem
alternar a ordem, deu −97 ms: o primeiro hook depois de uma mudança paga o aquecimento do
ripwire. Teste `#[ignore]` `the_hook_overhead_meets_the_slo`.

**Nota de método:** a família `shell_edits` de `tests/cli.rs` (prazos de 50 e 500 ms, D-129)
falhou três vezes nos portões desta fase, sempre sob carga, e passou em todas as repetições
isoladas, inclusive seis rodadas da suíte `cli` com e sem os testes novos de hook. É a
armadilha do `handoff.md`; os testes desta fase não a causam, mas aumentam a carga do binário
`cli`. Se aparecer no CI, a folga desses testes é o lugar de mexer.

**Auditoria do fim da fase (plano §7):** portões verdes; propriedades com 4096 casos (39) e
`props_fs` (10) verdes; CA-10 sem crate de rede; guarda de fixtures verde; nenhum `reqwest`,
`secrecy`, `println!` ou `unsafe` em `src/memory/`.

**Revisão independente do diff (plano §7, item 6), feita por um agente revisor só de leitura:**
11 achados, 3 médios. Dez corrigidos em TDD (teste vermelho, correção, mutação que derrubou):

- **Médio — `forget --all` perdia a corrida para um `enqueue` em curso:** o hook passava pela
  checagem do marcador, o `forget --all` listava e apagava o spool, e o arquivo do hook aparecia
  depois, sem tombstone. Agora o `enqueue` confere o marcador de novo depois de escrever e retira o
  que escreveu (`an_enqueue_racing_forget_all_never_survives_it`, com o ponto de injeção
  `Store::enqueue_with`).
- **Médio — temporários de escritores mortos ficavam para sempre,** fora dos tetos e fora do
  `forget --all` (o PRD §6 pede excluí-los). Agora contam no espaço do spool, a incorporação apaga
  os com mais de 60 s, e o `forget --all` apaga todos, também os do snapshot.
- **Médio — `forget --all` sobre um snapshot ilegível revogava e deixava o spool:** agora o spool
  sai antes de ler o snapshot, que continua intocado.
- **Baixo:** a mensagem do `--online` sem chave ganhara o prefixo `--online:` (saída mudada sem
  `--memory`; agora só `--memory` ganha prefixo); `memory add --file note.json` relativo falhava;
  o arquivo do `memory add` dentro do workspace só tinha o nome checado (agora o caminho inteiro
  passa pela política, então `.private/` e `target/` são recusados); uma escrita que entrasse em
  pânico prendia sua vaga em voo para sempre (agora um guarda devolve a vaga, e a reserva é
  atômica); uma entrada ruim no spool (link, diretório) travava toda incorporação (agora é
  descartada sem ser seguida); uma entrada de schema mais novo era apagada (agora fica); um
  `spool/` trocado por link era escrito através dele (agora é recusado).
- **Não corrigido, registrado:** a estimativa de tamanho do snapshot usa os bytes do spool (com
  `ingest_seq` 0), as tombstones não têm teto, e `forget`/`sweep` não checam o teto do snapshot.
  Nenhum dos três é alcançável com os limites padrão (2.000 × 16 KiB contra 64 MiB); entram na
  Fase 2, que introduz arestas e jobs e já revisita o tamanho do snapshot.

## D-138 — Fase 2 do `--memory`: controle Jev

**Data:** 2026-10-03 17:00.

**Decisão:** a Fase 2 do [plano](plan/jev-mem-plan.md) está feita em TDD, uma tarefa por commit, com
o teste vermelho visto falhar, mutação que o derrubou, documentação e os cinco portões. O registro
de evidência (§9 do plano) tem a linha de cada tarefa. A T2.0 rodou à mão com a chave real
(o mantenedor a pôs no `.env`, fora do git): `jev-1.13.0` respondeu um Choice no formato do PRD §7,
aceito pelo parser, escolhendo `after` com probabilidade 1.0 em 312 ms (conteúdo inventado). O
contrato do Choice deixa de ser só documentado.

**O que entrou:** `JevQuestion::choice` e `StateRequest` (estado estruturado qualquer); respostas
tipadas `Decision::{Noul, Choice, Unknown}` com id repetido detectado e Choice validado sem
renormalizar; um `post` comum no `JevClient` para descoberta e memória (`MemoryClassifier`);
`memory-prompts/v1` com as oito etapas; a fila (`memory::queue`) com um job por nó, leases presos a
lock de arquivo, duas execuções e a quota de 24 h no snapshot; o controlador (typing, até K
candidatos determinísticos, relações por par, arestas com limiar 0,60 e direção causal); commit
atômico por par, geração vista no commit, contador de enriquecimento uma vez por nó; falhas do
provider (401/403 suspendem, 429 só dentro do prazo, um retry, quatro tentativas); um teto de
requisições em voo por processo (`online::classifier::Shared`) e um job remoto por workspace; o
worker no `serve --memory` (que agora liga também a coleta das tools, adiada da T1.14) e
`memory drain --online`; o custo por operação no status e a quota em uso no `memory status`.
Testes: 519 → 562 no build padrão, 533 → 578 com `online` (com as correções da revisão).

**Decisões tomadas no caminho:**

- **O controlador compila no build padrão.** `online::request`, `response` e `classifier` já
  compilavam sem a feature (V15); só o `JevClient` a exige. Assim o domínio é testado nos dois
  builds e o CA-10 continua valendo. O plano previa `controller.rs` sob `cfg(feature = "online")`.
- **O formato da resposta Choice segue o PRD §7**: `{type: "choice", choice, probabilities,
  confidence}`, confirmado contra o provider pela T2.0.
- **As chaves do estado saem em ordem alfabética** (`serde_json` sem `preserve_order`): deterministas,
  o que serve à chave de cache futura. Perguntas e critérios mantêm a ordem dada.
- **Lease por lock de arquivo, não por PID**: `leases/<id>.lock`; quem consegue o lock de um job
  "leased" sabe que o dono morreu. Um lease abandonado na segunda execução falha o job.
- **Candidatos:** quem compartilha entidade, quem compartilha palavra e a observação anterior mais
  próxima; ordem por entidades, palavras, distância na sequência e id. Alias só se pergunta quando
  os ids não se cruzam; tempo implícito só quando os dois lados têm referência temporal.
- **Um par conta inteiro ou não conta:** uma decisão desconhecida descarta todas as inferências do
  par; a aresta determinística (entidade compartilhada) fica.
- **Lotes divididos renomeiam o candidato**: as perguntas citam `candidates[i]` com o índice dentro
  do pedido, não o global.
- **O teto do processo é um classificador `Shared`** com semáforo, que envolve o `JevClient` e é
  dado à descoberta e ao worker. O `Scheduler` não mudou.
- **Os testes de ciclo de vida são de biblioteca** (`memory::runtime::from_serve`, `Runtime`,
  `drain`): um teste do binário com `serve --memory` faria o worker chamar o provider real.
- **401/403 suspendem até um novo processo**, que é como a credencial muda.

**O que ficou de fora, registrado:** cache de decisões (o PRD §7 o prevê; nada de cache ainda, então
nada a contar como acerto); arestas temporais determinísticas por sequência de ingestão; a estimativa
de tamanho do snapshot e o teto de tombstones (do D-137) continuam inalcançáveis com os limites
padrão; o diagrama de `spec/diagrams/` não foi atualizado, porque o archify é um skill da máquina
do mantenedor, fora desta sessão.

**Auditoria do fim da fase (plano §7):** portões verdes; propriedades com 4096 casos (41) e
`props_fs` verdes; CA-10 sem crate de rede; guarda de fixtures verde; nenhum `reqwest`, `secrecy`,
`println!` ou `unsafe` em `src/memory/`.

**Revisão independente do diff (plano §7, item 6), por um agente revisor só de leitura:** 12
achados, 2 altos. Dez corrigidos em TDD (teste vermelho, correção, mutação que derrubou):

- **Alto — a quota de 24 h esgotada falhava todos os jobs em um minuto:** cada recusa gastava uma
  execução, e nada recuperava um job `Failed`. Agora uma tentativa que nada enviou (quota esgotada
  ou store ocupado) devolve o job com `Outcome::Defer`, sem gastar a execução; e `memory retry`
  é a ação explícita do PRD §8.2 que devolve as execuções aos jobs falhos.
- **Alto — um lock ocupado perdia respostas pagas:** `charge`, `commit_enrichment` e `finish`
  falhavam na hora com `Locked`. Agora esperam até 2 s (`Store::writer_waiting`); o escritor comum
  continua sem esperar, e o hook nunca toma o lock.
- **Médio:** o prazo de 5 s valia só para a espera de um 429 (agora limita toda tentativa); depois de
  um 429 fora do prazo os outros lotes seguiam (agora param); uma falha de transporte nas relações
  concluía o job e o contava como enriquecido (agora o job volta, as relações ficam devidas, e o
  contador sobe no `finish(Done)`, uma vez, porque `Done` é terminal); o `--online` sozinho passara a
  dividir um teto de processo com a descoberta (agora `classifier::for_process` só junta os dois com
  `--memory`); o commit não respeitava os tetos de 32.000 arestas e do snapshot (agora respeita, e
  descarta as arestas novas que transbordariam, guardando o resto da resposta).
- **Baixo:** o `drain` dizia "vazio" quando um servidor segurava o worker ou o provider recusava a
  chave (agora `Busy` e `Suspended`, com saída de erro) e ignorava o modelo e o K do servidor (agora
  `--jev-model` e `--memory-write-candidates`); os bytes de resposta da memória entravam no
  `jev_response_bytes` da descoberta (agora não); a documentação do `drain` dizia que um job cortado
  fica pendente sem gastar execução (corrigida: a execução conta).
- **Não corrigidos, registrados:** um salto do relógio para a frente congela a quota pelo tamanho do
  salto mais 24 h (é o outro lado de "relógio atrasado não libera quota"; distinguir os dois exige
  uma referência de tempo confiável que o broker não tem); a E/S de disco do worker roda nas threads
  do tokio e cada cobrança regrava o snapshot (tirar o livro-razão do snapshot é uma mudança de
  formato; fica para quando o tamanho do store pesar).

## D-139 — Fase 3 do `--memory`: leitura e entrega

**Data:** 2026-10-03 21:33.

**Decisão:** a Fase 3 do [plano](plan/jev-mem-plan.md) está feita em TDD (T3.1 a T3.10), uma
tarefa por commit, com o teste vermelho visto falhar, mutação que o derrubou, documentação e os
cinco portões; o registro de evidência (§9 do plano) tem a linha de cada tarefa e a da revisão. A
T3.11 (validação manual no Claude Code e no Codex) fica pendente: pede sessões reais do mantenedor,
e até lá nenhum host conta como consumidor de memória.

**O que entrou:** o índice local (`memory::index`: palavras com idf, entidades exatas, fusão por RRF
k = 60, no máximo 8 âncoras); a leitura (`memory::retrieve`): routing nas quatro visões com 12
expansões por maiores restos, scoring 0,40/0,20/0,15/0,15/0,10 com entrada em 0,60, beam 4,
profundidade 2, tetos de 16 nós e 128 arestas, todos os `stop_reason`, prazo de 750 ms com 250 ms
por tentativa, sem retry, e o quarto pedido reservado à parada; fontes mudadas omitidas e
revalidadas antes da entrega; `memories[]` e `provenance.memory` no envelope, ausentes sem
`--memory`; o orçamento da memória (3 itens, 600 tokens, 20 %, só a sobra) e a seção legível do
bloco de texto MCP; `memory::recall`, que lê ao lado da parte estrutural de `context_for_task` e
mantém o snapshot quente entre chamadas; os hooks prontos para memórias (conteúdo, novidade,
seção). Testes: 562 → 639 no build padrão, 578 → 655 com `online` (com as correções da revisão).

**Decisões tomadas no caminho:**

- **A T3.10 veio antes da T3.9.** Os testes dos hooks precisam de um broker que leia memória.
- **Os hooks não trazem memórias na v1.** O hook nunca faz HTTP e não há cache de decisões, então
  não há como validar uma memória num hook. A T3.9 deixou pronto o resto: um envelope só com
  memórias conta como conteúdo, uma memória não recebida é novidade, e o contexto injetado leva a
  seção legível quando cabe nos 9.000 caracteres.
- **A reserva do orçamento para a memória** (`budget::memory_reserve`, ~150 tokens): achado na
  T3.9, a T3.8/T3.10 escreviam `provenance.memory` e as limitações depois do encaixe, e um envelope
  cheio passava do orçamento em ~100 tokens com `estimated_tokens` desatualizado. Agora a forma mais
  larga desse registro fica reservada das entradas (o raciocínio do D-103), as memórias são medidas
  com o registro no lugar e a estimativa é refeita no fim.
- **Mutante equivalente:** trocar `MAX_VISITED` na reserva por um número menor não muda o número de
  dígitos e não muda a reserva.
- **Testes instáveis sob carga** (macOS com `syspolicyd` varrendo binários novos): a família
  `shell_edits`, o summarizer, `memory_retry` e um `Locked` em `memory_retrieval`. Passam isolados e
  na suíte em máquina folgada; não são regressões desta fase.

**Revisão independente do diff (plano §7, item 6), por um agente revisor só de leitura:** 12
achados, 2 altos. Todos corrigidos em TDD (teste vermelho, correção, mutação que derrubou):

- **Alto — a checagem de frescor era bloqueante, sem teto, na thread assíncrona e fora do prazo:**
  cada chamada clonava o snapshot e calculava o hash das fontes de todas as memórias antes de o
  prazo começar, o que segurava também a resposta estrutural ao lado. Agora só as âncoras e os
  candidatos expandidos são conferidos, no pool de bloqueio e dentro do prazo (o ranking das âncoras
  também); os pedidos param 50 ms antes (um quinto do prazo, se menor) para a revalidação final ter
  o seu tempo; `pending()` também sai da thread assíncrona. `stale_omitted` passa a contar as
  memórias velhas que a leitura teria usado, não as do store inteiro.
- **Alto — com `--summarizer-cmd` e `--memory`, as notas comiam a reserva da memória:** `add_notes`
  encaixava contra o orçamento inteiro. Agora deixa a reserva livre.
- **Médio — a leitura não dividia o `--jev-request-limit`:** com `--memory` eram 24 + 4 pedidos por
  consulta. Agora `Broker::connect` dá à leitura até 4 deles e à descoberta o resto; o status mostra
  em `online.request_limit` a parte da descoberta.
- **Médio — as leituras não eram cobradas na quota de 24 h:** uma quota esgotada não as parava.
  Agora a leitura pede no máximo o que resta (nada: nenhuma inferência nova, `degraded` e a
  limitação `memory_incomplete` dizendo que a quota acabou) e cobra o que enviou fora do caminho da
  resposta. Para isso a quota saiu do snapshot para `quota.json`, com lock próprio: cobrar não
  regrava mais as memórias nem espera o escritor delas (o achado "cada cobrança regrava o snapshot"
  que o D-138 deixara registrado). Um store que guardava a quota no snapshot a herda.
- **Médio — escritas do worker esfriavam o cache:** lease, fim de job e cobrança regravam
  `snapshot.json`, e a chave do cache era o arquivo. Agora o store grava ao lado de cada snapshot a
  geração das memórias (`generation`), e a cópia quente só é trocada quando ela muda; sem esse
  registro, comprimento, mtime e inode do arquivo. Consequência registrada: um `snapshot.json`
  danificado por fora do store, sem geração nova, só é notado na próxima carga.
- **Médio — o bloco de texto repetia o texto de cada memória fora do orçamento.** Agora a seção
  legível traz o aviso de autoridade e uma referência por memória (id e fontes); o texto fica só no
  JSON.
- **Baixo/médio (segurança) — campos não confiáveis entravam crus na seção:** uma memória podia
  forjar linhas. Agora id e caminhos saem com escape JSON, e o texto não entra mais na seção.
- **Baixo:** `add_memories` podia passar 1 token (agora mede com a estimativa mais larga e conta as
  já entregues antes de encaixar); entidade casada por substring (`a.rs` em `src/data.rs`; agora o
  caminho inteiro); a profundidade 2 expandia de todos os nós alcançados (agora de um beam dos 4 com
  as relações mais fortes); os testes da T3.6 passavam por `read_store`, que a produção não usava
  (agora passam por `Recall`, com o cache quente; `read_store` e `fit` saíram, e o teste
  `budget_omitted` de `fit` saiu com eles, já coberto por `risks_and_tests_are_never_evicted_to_make_room_for_memory`);
  `the_deadline_cuts_http_and_local_loops` não exercitava laço local (renomeado
  `the_deadline_cuts_the_requests`; o laço local tem teste próprio); um carregamento que entrasse em
  pânico travava as leituras seguintes (agora recomeça).
- **Um achado meu na correção:** `--memory-read-deadline-ms` aceita de 1 a 750, e uma reserva fixa
  de 50 ms zerava a leitura abaixo disso; a reserva passou a ser 50 ms ou um quinto do prazo.
- **Mutantes sobreviventes, registrados:** a parada por prazo dentro do laço de hashes (a resposta
  já sai pelo `timeout_at`; ela só libera a thread de bloqueio mais cedo) e o recomeço de um
  carregamento em pânico (não há como provocar pânico em `Store::load` pela interface).

**O que ficou de fora, registrado:** cache de decisões (sem ele, hooks e `--memory-read-request-limit 0`
não validam memória); a validação nos hosts (T3.11); o diagrama de `spec/diagrams/`.

**Auditoria do fim da fase (plano §7):** portões verdes; propriedades com 4096 casos (44) e
`props_fs` (10) verdes; CA-10 sem crate de rede; guarda de fixtures verde; nenhum `reqwest`,
`secrecy`, `println!` ou `unsafe` em `src/memory/`.

## D-140 — Fase 4 do `--memory`: consolidação

**Data:** 2026-10-03 22:52.

**Decisão:** a Fase 4 do [plano](plan/jev-mem-plan.md) está feita em TDD (T4.1 a T4.3), uma
tarefa por commit, com o teste vermelho visto falhar, mutações que o derrubaram, documentação e
os cinco portões; o registro de evidência (§9 do plano) tem a linha de cada tarefa.

**O que entrou:** `memory::consolidate`. Uma rodada fica devida depois de 20 enriquecimentos
desde a anterior ou quando um par espera há 24 h; contador, início da espera, cursor e decisões
moram no snapshot, então uma queda não perde nenhum deles, e sem processo nada é agendado: o
worker do `serve --memory` e o `memory drain` rodam o que venceu. Cada rodada pergunta sobre no
máximo 4 pares (20 perguntas), em tão poucos requests quanto couberem, com prazo de 5 s e 4
tentativas; um par só é decidido com as cinco respostas válidas. `link_usefulness` ≥ 0,60 cria
uma aresta semântica `linked`; nenhuma observação original é apagada. Com `--summarizer-cmd`, um
par com `merge`/`promote` ≥ 0,85 e contradição < 0,85 recebe uma nota derivada
(`memory-consolidation/v1`), escrita a partir dos dois pais inteiros (até 2.000 caracteres), com
no máximo 600 caracteres, descartada se nomear caminho ou ID que os pais não nomeiam. Testes:
639 → 663 no build padrão, 655 → 679 com `online` (653 / 669 antes da revisão).

**Decisões tomadas no caminho:**

- **Os pares são a vizinhança da escrita.** Cada observação enriquecida (job `done`, nunca uma
  nota derivada) forma par com os candidatos com que a sua escrita a comparou
  (`--memory-write-candidates`, 4 por padrão): entidade compartilhada, depois palavras, depois a
  mais próxima. Palavras sozinhas não serviam, porque o texto renderizado de quase toda observação
  compartilha vocabulário. Os pares são gravados no commit do enriquecimento (achado da revisão,
  abaixo); um store enriquecido antes desta fase só consolida o que for enriquecido depois.
- **As perguntas da consolidação passaram a falar de `pairs[c].newer` e `pairs[c].older`**, em
  vez de `new_memory` e `candidates[c]`, para um request levar vários pares. Elas nunca tinham sido
  enviadas, então nenhum cache dependia do texto antigo e a versão `memory-prompts/v1` ficou.
- **Uma decisão vale por conteúdo, modelo e prompt.** A chave inclui os IDs e hashes dos dois
  pais, o modelo do classificador e as versões do prompt, da política e do schema: trocar o
  `--jev-model` volta os pares a pendentes.
- **Rodada que falhou:** se o provider falhou depois de algo ter saído, o contador é zerado e a
  espera recomeça (a próxima vem em 24 h ou depois de mais 20 enriquecimentos), e o cursor passa
  dos pares enviados, para um par que sempre falha não bloquear os outros. Se nada saiu (quota
  gasta, store ocupado), nada é gravado e a rodada continua devida. Se o commit falhou, ver a
  revisão abaixo.
- **O cache de notas** (`Consolidation.notes`) guarda só IDs, nunca texto, e só para um
  sumarizador com versão confiável (`--summarizer-version-cmd`, novo `Summarizer::trusted_version`).
  Ele serve quando o mesmo par é decidido de novo, por exemplo com outro modelo do classificador.
  Sem versão confiável, o sumarizador é chamado de novo. O `forget` e a retenção levam a nota, a
  decisão e a entrada do cache.
- **A nota derivada** herda entidades e fontes dos pais (fica velha junto com eles), expira com o
  primeiro pai, não ganha job, e registra o modelo do sumarizador, a versão do prompt e, na decisão
  que a autorizou, o seu ID.
- **O `memory drain` consolida sem sumarizador:** ele não recebe `--summarizer-cmd`, então faz
  decisões e ligações e nenhuma nota. O `serve --memory --summarizer-cmd` dá o mesmo modelo das
  notas arquiteturais às rodadas.
- **Métricas:** `rounds`, `notes`, `notes_rejected` e a operação `consolidation` (tentativas,
  perguntas, bytes, falhas) entram nas métricas do worker.
- **Mutantes equivalentes:** no par, a guarda `Decision::Choice` e a leitura da probabilidade da
  opção cobrem o mesmo caso (o parser já recusa Choice sem a opção escolhida); tirar uma sozinha
  não muda nada. A expiração da nota pelo mínimo dos pais não tem teste próprio: a retenção já
  remove os descendentes de um pai expirado.
- **Erro meu na verificação, corrigido:** no zsh, `$T` sem aspas não se divide em palavras, e as
  primeiras rodadas de mutação passavam `--test memory_consolidation` como um argumento só; o cargo
  recusava e o script contava "morta". Todas foram refeitas com os argumentos separados; uma
  sobreviveu de verdade (resposta ausente virando zero), e o teste
  `a_pair_missing_any_one_answer_is_not_decided` entrou para ela.

**Revisão independente do diff (plano §7, item 6), por um agente revisor só de leitura:** um
achado alto, três médios e vários baixos. Corrigidos em TDD (teste vermelho, correção, mutação
que derrubou):

- **Alto — uma rodada cujo commit falhava rodava de novo a cada tick, pagando de novo:** contador,
  espera e cursor só eram gravados no commit; com o snapshot cheio, o writer ocupado por mais de
  2 s ou o disco cheio, a rodada continuava devida e o worker a comprava a cada 5 s (a quota diária
  acabaria em ~83 min, e com ela o enriquecimento e as leituras). Agora, sem lugar para as decisões,
  a cadência é gravada sozinha; se nem isso der, o worker espera 10 min (`RETRY_AFTER_MS`) antes de
  outra rodada.
- **Médio — achar os pares crescia com o quadrado do store e rodava de novo dentro do lock de
  escrita** (~56 s com 2.000 memórias; `forget` recusado e os commits dos outros processos
  esperando): os pares agora são gravados pelo enriquecimento, e a rodada só filtra a lista.
- **Médio — o `memory drain` podia cortar uma rodada já paga** antes do commit, e o drain seguinte
  comprava os mesmos pares: agora ele só começa uma rodada se couberem os 5 s dela, e não a corta.
- **Médio (testes) — o commit da rodada não tinha teste de falha nem de pai esquecido no meio:**
  vieram `a_round_that_cannot_be_committed_does_not_run_again_at_once`,
  `what_is_forgotten_during_a_round_is_neither_summarized_nor_recorded` e
  `a_note_that_cannot_be_added_is_neither_pointed_at_nor_cached`.
- **Baixos:** uma rodada que não enviou nada consumia o gatilho (agora nada é gravado); o cursor
  passava de pares que não saíram numa rodada dividida (agora para no último enviado; a divisão em
  dois requests e o remapeamento dos índices ganharam teste); um `forget --all` no meio da rodada
  não parava os requests seguintes nem o sumarizador (agora a rodada relê o store antes das notas e
  checa a revogação antes de cada request); o cache de notas podia guardar o ID de uma nota que não
  entrou (teto de nós, tombstone) ou que o usuário esqueceu; o validador deixava passar `.env`,
  `a.rs`, `x.svelte` e um commit abreviado (agora checa esses também, e um hex passa como prefixo de
  hash conhecido); os pais entravam crus no prompt do sumarizador (agora como strings JSON); a
  chave da decisão não tinha as versões da política e do schema.
- **Raio de impacto (item 5):** `ripwire --quality-delta` contra `4663a0a` acusou `drain` acima dos
  tetos de complexidade e de tamanho e um auxiliar de teste repetido; corrigidos sem mudança de
  comportamento. O `--test-gate` lista símbolos "sem teste" que são, quase todos, nomes repetidos
  que o resolvedor não liga (329 ambíguos).
- **Registrados, sem correção:** a etapa das notas fica fora dos 5 s da rodada, limitada pelo
  `--summarizer-timeout-ms` de cada nota (até 4 por rodada), com a vaga remota do workspace presa
  nesse tempo; um par grande demais para qualquer request (`TooLarge`) derrubaria a rodada inteira,
  mas é inalcançável com os tetos do registro; os candidatos da escrita podem incluir notas
  derivadas, o que tira vagas de pares reais (o mesmo vale para as relações desde a Fase 2); a
  frescura e a elegibilidade das fontes dos pais não são reconferidas antes do envio, como na
  escrita; nomes sem extensão (`Makefile`) passam no validador; a primeira metade de
  `no_background_timer_runs_without_a_process` é uma guarda (não há o que agendar) e
  `a_crash_at_write_19_keeps_the_counter_at_19` reabre o store sem injetar falha no rename (coberto
  pelos testes de queda da T1.8).
- **Mais um erro meu, corrigido:** um caso novo do teste do validador nasceu errado (o fim de um ID
  em vez do começo), e uma rodada de mutações correu com o teste já vermelho; todas foram refeitas
  com a suíte verde.

**Auditoria do fim da fase (plano §7):** portões verdes; propriedades com 4096 casos (44) e
`props_fs` (10) verdes; CA-10 sem crate de rede; guarda de fixtures verde; nenhum `reqwest`,
`secrecy`, `println!` ou `unsafe` em `src/memory/`.

**O que ficou de fora, registrado:** a nota derivada não passa por Jev (sem typing nem relações);
o `memory status` não mostra a cadência; o diagrama de `spec/diagrams/`.

## D-141 — Recorte da Fase 5 do `--memory`: braço determinístico e sequências

**Data:** 2026-10-03 23:49.

**Contexto:** a T5.1 do [plano](plan/jev-mem-plan.md) previa os braços B (`broker-memory`) e C
(`broker-memory-deterministic`) só em `src/eval/arm.rs`. Lendo o código, dois pontos não cabiam:

- **O braço C** (PRD jev-mem §14: "mesma admissão/store com seleção determinística e sem Jev de
  memória") não tinha modo no servidor. Com `--memory-read-request-limit 0` a leitura não entrega
  nada, porque não há cache de decisões.
- **A memória não passava de uma sessão a outra no eval:** o runner faz uma cópia nova, num caminho
  aleatório, a cada execução, e o `workspace_id` inclui a raiz canônica; cada execução teria um
  store vazio, e B e C nunca veriam o histórico que o PRD quer medir (sequências de duas ou mais
  sessões).

**Decisão do mantenedor (2026-10-03):**

- **Braço C por flag do `serve`:** `--memory-selection jev|deterministic`, padrão `jev`, só com
  `--memory`, documentada como experimental e para avaliação. Em `deterministic`: a mesma coleta e
  o mesmo store; nenhum worker de enriquecimento nem consolidação (o spool continua sendo
  incorporado e a retenção continua valendo); a leitura entrega as âncoras locais (léxico e
  entidade, RRF) que passam na revalidação das fontes, sem perguntar nada ao classificador, com
  `stop_reason: deterministic`, `basis` próprio e sem `scores` (PRD jev-mem §10: "o braço
  determinístico de avaliação deve ter identidade separada"). O `--memory` continua implicando
  `--online`, então a descoberta é a mesma dos braços A e B.
- **Sequências no corpus:** tarefas com o mesmo `sequence` rodam em ordem, cada uma no seu `base`,
  no mesmo caminho de cópia por (sequência, braço, repetição); o store fica num diretório próprio
  por (sequência, braço, repetição), passado ao servidor por `XDG_STATE_HOME` na configuração MCP.
  Tarefas sem `sequence` rodam como hoje.

**Consequência:** a Fase 5 ganha a T5.0 (o modo do servidor), e a T5.1 passa a tocar
`src/eval/corpus.rs` e `src/eval/runner.rs`. Registrado no plano antes de qualquer código.

## D-142 — Fase 5 do `--memory`: avaliação

**Data:** 2026-10-04 01:01.

**Decisão:** a Fase 5 do [plano](plan/jev-mem-plan.md) está feita em TDD no recorte do
[D-141](#d-141--recorte-da-fase-5-do---memory-braço-determinístico-e-sequências) (T5.0 a T5.2), uma
tarefa por commit, com o teste vermelho visto falhar, mutações, documentação e os cinco portões. A
T5.3 (a rodada com ≥ 30 tarefas em sequências, fora do repositório) fica pendente e manual: sem ela,
o `--memory` continua experimental.

**O que entrou:**

- **T5.0:** `serve --memory --memory-selection jev|deterministic`. Em `deterministic`, a mesma coleta
  e o mesmo store, sem worker de enriquecimento nem consolidação (o spool continua sendo incorporado
  e a retenção continua valendo); a leitura entrega as âncoras locais com as fontes inalteradas, sem
  perguntar nada ao classificador, com `basis: deterministic_rank`, `stop_reason: deterministic` e
  sem `scores` (o campo passou a ser opcional: ausência não vira zero).
- **T5.1:** braços `broker-memory` (B) e `broker-memory-deterministic` (C) no `ripwire-eval`, com
  credencial exigida como no `broker-online` (A); o campo `sequence` no corpus: sessões em ordem, no
  mesmo caminho (o mesmo `workspace_id`), cada uma no seu `base`; o store de cada rodada num
  diretório próprio passado ao servidor por `XDG_STATE_HOME`, removido com a rodada.
- **T5.2:** cada execução de um braço de memória registra, à parte, o que as leituras enviaram e
  entregaram (de `provenance.memory`), a espera por `context_for_task`, o quanto a quota do store
  cresceu na sessão além das leituras (`memory status`), e a duração do agente; `versions.json` com
  as versões dos executáveis, o modelo pinado e o sumarizador; a versão do agente sai do evento
  `init` de cada sessão. O relatório ganha a tabela "Custo da memória" e as versões.

**Achado no caminho:** o transcript lia o envelope com `from_str` sobre o texto inteiro do resultado
MCP; com memórias, o texto traz a seção legível depois do JSON, e o envelope não era lido: o recall
dos arquivos apresentados sairia nulo justamente nos braços B e C. Agora lê o primeiro valor JSON.

**Revisão independente do diff (plano §7, item 6), por um agente revisor só de leitura:** quatro
achados médios e vários baixos. Corrigidos em TDD:

- **Médio — um arquivo perdido no commit da T5.2:** `src/auth.py`, com 8 linhas do agente falso. Na
  primeira versão da T5.2, o runner pedia `--version` ao comando do agente para registrar a versão; o
  agente falso dos testes rodou com a raiz do repositório como diretório e o `git add -A src` o
  levou. O arquivo saiu, e o runner não roda mais o agente fora de uma sessão.
- **Médio — a retomada olhava só a primeira tarefa da rodada:** uma sessão acrescentada a uma
  sequência nunca rodaria, uma reordenação duplicaria linhas. Agora uma rodada gravada em parte para
  a execução antes de rodar qualquer coisa, dizendo quais linhas remover.
- **Médio — a ingestão de uma sessão é paga pela seguinte:** o worker morre com o agente, então os
  jobs enfileirados numa sessão só rodam (e são cobrados) no servidor da próxima, e os da última
  nunca. Não há como medir sem rede nos testes, nem como mudar sem alterar o que a sessão faria: cada
  execução registra agora as observações e os jobs que deixou (`memory status` ganhou
  `jobs_pending`), e o relatório explica a defasagem.
- **Médio — divergências do PRD §14 que o D-141 não dizia:** o histórico de cada braço são as suas
  próprias sessões avaliadas (não um histórico de treino comum e separado), os braços rodam em ordem
  fixa, sem cache frio e quente separados, e uma memória cuja fonte o agente editou fica velha na
  sessão seguinte se o `base` não tiver os mesmos bytes. Registradas na T5.3 do plano e no README,
  para a rodada tratar.
- **Baixos corrigidos:** uma sequência que atravessa repositórios ou tem nome vazio é recusada no
  `check`; uma sessão depois de outra inválida sai marcada `history_incomplete`; uma retomada com
  binários diferentes dos de `versions.json` é recusada; o braço A entra na tabela de custo da
  memória (a espera por `context_for_task`) e o `report --json` traz o custo e as versões; o `basis`
  vem da seleção da leitura, não da presença de `scores`; o PRD jev-mem §10 lista `deterministic`;
  dois testes ficaram exatos (células da tabela, caminho do store, versão do pacote).
- **Registrados, sem correção:** o braço C também cede até 4 pedidos de `--jev-request-limit` à
  leitura (justo entre B e C, menos descoberta que o A); a memória automática do próprio Claude Code
  por diretório, se ativa em `-p` com `--setting-sources local`, valeria para todos os braços dentro
  de uma sequência (não confirmado; conferir antes da rodada paga); um servidor que sobrevivesse a
  uma sessão morta por timeout (só o `claude` é morto) poderia cobrar na sessão seguinte (depende de
  o `serve` sair no EOF do stdin; não verificado); o `memory/v1` ganhou valores (`deterministic`,
  `deterministic_rank`) e `scores` opcional sem mudar a versão do schema, aditivo no modo `jev`.

**Testes instáveis sob carga:** `mcp_surface::an_online_server_says_so_in_its_status_without_the_credential`
falhou uma vez nos portões (a leitura do resource) e passou isolado três vezes; não é desta fase.

**Testes:** 663 → 675 no build padrão, 679 → 691 com `online`.

**Auditoria do fim da fase (plano §7):** portões verdes; propriedades com 4096 casos e `props_fs`
verdes; CA-10 sem crate de rede; guarda de fixtures verde.

## D-143 — Auditoria de 2026-10-04: os cinco defeitos mais graves

**Data:** 2026-10-04 03:40.

**Contexto:** a pedido do mantenedor, uma auditoria do sistema inteiro atrás de bugs, código que nunca
executa e simplificações. Ferramentas: `ripwire --dead-code`, `--clones` e `--quality-panel`, o clippy
com `pedantic` e `nursery`, e cinco revisores só de leitura, um por área (caminho MCP, comandos do
host, modo online, memória, avaliação), que reproduziram parte dos achados com programas
descartáveis fora do repositório. Cerca de 100 achados; o ripwire acusou um único código morto, falso
positivo (`effort_label` é passado por nome).

**Decisão:** corrigir primeiro, em TDD, os cinco que o mantenedor escolheu entre os mais graves; o
resto fica registrado abaixo para tarefas próprias.

**Corrigidos (teste vermelho, correção, mutações):**

- **Eval — corpus por caminho relativo:** `Corpus::load` juntava o `repo` relativo ao diretório do
  corpus, vazio ou `.` quando `--corpus` é relativo (como no exemplo do README); o `git -C <cópia>
  fetch <repo>` procurava o repositório dentro da cópia, e toda tarefa quebrava. Agora os
  repositórios saem em caminho absoluto.
- **Eval — edições commitadas:** os arquivos mudados vinham do `git status` contra o `HEAD`; um agente
  que desse commit (ele pode rodar git) tinha recall 0, e sem `-z` o git escapava nomes não ASCII,
  que nunca casavam com a referência. Agora: o diff contra o `base` da tarefa mais os não rastreados,
  separados por NUL.
- **Sessão restaurada que deixava de lembrar:** a fila de despejo não é persistida; depois de
  restaurada ela vinha vazia, e no teto (5.000 impressões) cada impressão nova era despejada assim que
  chegava. A sessão de um hook, restaurada a cada evento, passava a reenviar tudo inteiro. Agora o que
  veio do disco conta como mais antigo que tudo o que o processo acrescenta. O retorno antecipado
  abaixo do teto é mutante equivalente (só poupa trabalho).
- **Worker da memória e `Retry-After` enorme:** a espera de um 429 chegava sem teto a `Instant +
  espera`; o maior valor que o cabeçalho carrega estourava e derrubava o worker do `serve` em silêncio
  (e o `memory drain`), e um valor grande e finito prendia o job por anos, fora do alcance do `memory
  retry`. Agora o worker guarda no máximo uma hora (`MAX_COOLDOWN`), como o scheduler da descoberta já
  limita o seu, e as somas de prazo saturam.
- **`context_after_edit` com símbolo desconhecido:** o Ripwire real responde `edit_check`/`impact`
  de um símbolo que não conhece com erro JSON-RPC, que virava `upstream_refused` da ferramenta inteira
  e jogava fora a situação já buscada: o caso comum de um símbolo recém-renomeado ou apagado. Agora é
  a limitação `evidence_missing` do verbo, com texto sem "gate" (não há gate depois de uma edição); só
  um upstream indisponível faz a chamada falhar. PRD principal §9.2.

**Registrados para depois, por área (os `arquivo:linha` estão no relatório da auditoria):**

- **Médios:** o roteador casa substrings (`"adr"` em "padrão", `"fix"` em "prefix"), e tarefas em
  português vão para docs; o hook sobe o ripwire mesmo quando não vai perguntar nada; `XDG_STATE_HOME`
  vazio ou relativo grava estado dentro do workspace; no online, id de resposta repetido aceito, task do
  classificador em pânico que trava o scheduler até o prazo, teto de `--jev-max-source-bytes` gasto na
  ordem errada e leitura/hash bloqueando o laço assíncrono; na memória, o arquivo `generation` gravado
  depois do snapshot (uma queda entre os dois mantém a cópia quente com memórias esquecidas), `Defer`
  depois de requests enviados devolvendo a execução, e o tick ocioso que relê o snapshot ~3 vezes a
  cada 5 s segurando o lock de escrita; no eval, o timeout que só mata o filho direto, `{repo}`/`{fix}`
  no `env` chegando ao agente, barras comparando médias de conjuntos diferentes e `test_recall` 1,0
  sem testes de referência; o TOML do Codex inválido com caminhos Unicode decompostos; o dedup pelo
  corpo que descarta símbolos distintos; resumo e status calculados antes do orçamento.
- **Código que nunca executa:** `admission::RENDERER_VERSION`, `transcript::read`,
  `SemanticCache::is_empty`, `FileEvidence.location_only`, `MemoryRead.reads`, `Role::{Config, Test,
  Risk}`, o `_host` de `hook::handle`, o ramo de `main.rs:157`, `"implement"` repetido no roteador,
  `max_edit_checks`/`max_item_tokens` nunca configurados; inalcançáveis em produção a etapa de tempo
  implícito da memória (`temporal_references` sempre vazio), o caminho `Inline` da leitura, a regra de
  vários fragmentos de `file_decision` e a compatibilidade com o `ledger` antigo; cerca de 25 itens de
  API pública usados só por testes.
- **Simplificações:** dividir `main`, `cli::parse`, `hook::run`/`respond`, `retrieve::read_with`,
  `store::commit_round`, `envelope_full` e `discover`; juntar a resolução do diretório de estado
  (9 cópias), os três hashes idênticos, os dois mapas FIFO limitados, as aberturas de lock, os quatro
  jeitos de chamar git no eval, a montagem de batches de controller e consolidate, `tokens`, o
  limitador `unparsed` (6 cópias), `admit`/`admit_note` e `retry_failed`/`retry_all_failed`; structs no
  lugar das listas longas de parâmetros; um só lugar para os defaults repetidos (`"jev-1.13.0"` em três).

**Testes:** 675 → 680 no build padrão, 691 → 696 com `online`.

## D-144 — Auditoria de 2026-10-04: os achados médios

**Data:** 2026-10-04 04:40.

**Decisão:** os achados médios do [D-143](#d-143--auditoria-de-2026-10-04-os-cinco-defeitos-mais-graves)
corrigidos em TDD, um commit por achado, com o teste vermelho visto falhar e mutações que o
derrubaram. Um deles fica registrado sem correção, por falta de um teste determinístico.

**Corrigidos:**

- **Roteador:** casava substrings (`"adr"` em "padrão", `"decision"` em `DecisionTree`, `"fix"` em
  "prefix", `"change"` em "exchange", `"alter"` em "alternative", `"add"` em "address"). Agora uma
  entrada casa o começo de uma palavra, uma terminada em `$` só a palavra inteira, e uma expressão
  palavra a palavra; "altera"/"altere" entram nos radicais portugueses ("altere" só casava por acaso).
- **Hook:** lançava o ripwire (e listava as tools) antes de decidir se o evento perguntaria algo:
  prompts depois do primeiro, sessões pausadas, edições seguradas pela janela do D-106 e edições fora
  do workspace pagavam um lançamento. A decisão virou uma etapa pura, antes de lançar o ripwire ou
  ler sua versão; se o lançamento falha, a sessão volta ao que era. Dois testes antigos passaram a
  perguntar com `--every-prompt`, e eventos que não precisam do ripwire contam nas estatísticas da
  sessão, como contavam com o ripwire presente.
- **Variáveis de diretório:** `XDG_STATE_HOME` vazio ou relativo gravava estado e spool dentro do
  workspace (o diretório de um hook); `CLAUDE_CONFIG_DIR` vazio fazia o instalador ler
  `./settings.json` e não ver a barra do usuário. Um helper só aceita caminho absoluto não vazio
  (diretório de estado, configurações do usuário, home do Codex).
- **Online:**
  - uma pergunta respondida duas vezes era aceita pela última resposta; agora a descoberta recusa a
    resposta, como a memória;
  - uma task do classificador em pânico não liberava a vaga e travava o scheduler até o prazo; agora
    as tasks são seguidas pelo id, e o pânico libera a vaga e deixa o job sem resposta;
  - `--jev-max-source-bytes` era gasto na ordem do planner; agora os blocos que mantêm fonte são
    escolhidos primeiro pela probabilidade.
- **Memória:**
  - um `Quota`/`Busy` nas relações, depois de a tipagem já ter sido paga, devolvia a execução ao
    job; agora é `Retry`;
  - o arquivo `generation` era regravado depois do snapshot, e uma queda entre os dois mantinha a
    cópia quente com memórias esquecidas; agora o registro antigo sai primeiro (novo ponto de queda
    de teste `Step::MidPublish`), e uma geração igual não é regravada;
  - o tick ocioso do worker pegava o lock de escrita e relia o snapshot sem nada no spool; agora o
    `ingest` volta na hora (um store revogado continua dizendo `Revoked`).
- **Eval:**
  - o timeout matava só o filho direto; agora o agente e cada `setup`/`check`/`teardown` têm um grupo
    de processos próprio, morto inteiro (`kill -KILL -<pgid>`, sem `unsafe`);
  - `{repo}`/`{fix}` no `env` chegavam ao agente; o `check` agora os recusa no `env`;
  - as barras comparavam médias de conjuntos diferentes; agora cada comparação usa os pares
    (tarefa, repetição) válidos nos dois braços; `test_recall` sem testes de referência passou a
    faltar em vez de valer 1,0; e a coluna "recall apresentados" conta como 0 o braço com broker que
    não apresentou nada, como a barra já contava.
- **Instalador:** o snippet TOML do Codex usava o `{:?}` do Rust, inválido em TOML com marcas
  combinantes (comuns em caminhos do macOS); agora escreve strings básicas do TOML.
- **Dedup:** a chave do corpo não tinha caminho, e um segundo símbolo com corpo idêntico sumia
  inteiro; agora fica, sem o corpo.
- **Resumo:** era calculado antes do dedup e do orçamento, contava repetições e parecia descrever o
  que foi entregue; agora conta o que foi achado, uma vez cada, e diz "found".
- **Achado no caminho, corrigido:** a chave do dedup de riscos não tinha a mensagem, e quatro
  regressões de qualidade do mesmo símbolo chegavam ao gate de conclusão como uma (o resumo antigo,
  contado antes do dedup, dizia quatro e escondia a perda).

**Registrado sem correção:** a leitura e o hash de arquivos do modo online rodam na thread
assíncrona (snapshots iniciais, lookahead, frescura final e o `Freshness` do scheduler). Sem um
leitor injetável, não há como escrever um teste vermelho determinístico de bloqueio; fica para
quando o leitor tiver uma costura. Também fica o status `ready` com `items[]` vazio quando o
orçamento corta tudo: o `budget.truncated` e o `next_step` já dizem o que aconteceu.

**O CI travou, e por quê:** os dois jobs do PR #55 estouraram o limite sem deixar log, e o passo de
testes ficou `in_progress` além do próprio limite (o runner tinha morrido). Num container Ubuntu
24.04, o `/usr/bin/kill` do procps (4.0.4) leu `-KILL -<pgid>` errado: um pid negativo pequeno vira
número de sinal, e num dos testes o comando matou o próprio script que o chamou, o que no runner
alcança todos os processos do usuário. A correção do timeout do eval passou a usar o `kill` embutido
do `sh`, na forma POSIX `kill -s KILL -- -<pgid>`, conferida no Ubuntu 24.04 e no macOS com pgids
pequenos e grandes; o teste ganhou uma testemunha que tem de sobreviver. Ficam no CI um limite por
teste do nextest (`.config/nextest.toml`, 3 minutos) e um limite no passo de testes (12 minutos),
para que uma trava futura deixe log e nome.

**Datas corrigidas:** os horários do D-141, do D-142 e do D-143 tinham sido escritos sem consultar o
relógio; passam a ser os dos seus commits (23:49, 01:01 e 03:40).

**Um tropeço meu:** um comando de diagnóstico guardou as mudanças não commitadas num `git stash`
antes de ser recusado; nada se perdeu (o stash foi reaplicado e conferido), e diagnósticos passaram
a ser feitos só com edições pontuais.

**Testes:** 680 → 694 no build padrão, 696 → 710 com `online`.

## D-145 — Documentação sincronizada com o código depois da auditoria

**Data:** 2026-10-04 11:04.

**Contexto:** a pedido do mantenedor, um revisor só de leitura conferiu os documentos contra os
fontes (README, `handoff.md`, PRD principal, PRD jev-mem e seu plano, plano do A/B, os `USAGE` dos
dois binários, o workflow do CI e o índice do changelog). A CLI, os números (limites, prazos,
limiares) e as contagens de testes conferiram; os links e âncoras resolvem. O que estava atrasado
eram descrições de estado e de comportamento.

**Decisão:** atualizar os documentos, sem mudar código além de dois comentários de módulo:

- **Estado do `--memory`:** o PRD jev-mem dizia "não implementada" e "as opções ainda não existem na
  CLI"; o README, "being built… not usable yet"; o PRD principal não dizia nada. Agora: Fases 0 a 5
  feitas, experimental, T3.11, T5.3 e Fase 6 pendentes (cabeçalho e §19 do PRD principal ganham a
  entrada). A tabela do §4 do PRD jev-mem ganha `--memory-selection` e `memory retry`.
- **Braços:** seis, não três ou quatro, no PRD principal (§16.2, §23.15), no plano do A/B e no
  handoff; o braço `ripwire` roda `ripwire <workspace> --mcp`.
- **Comportamento das últimas correções:** o exemplo do `summary` traz "found" e o texto diz que
  conta o que foi achado, uma vez cada; o 429 da descoberta espera o `Retry-After` só até 30 s, e o
  worker da memória adia o job por no máximo uma hora (README e PRD §23.5); o hook só lança o
  ripwire quando vai perguntar; `XDG_STATE_HOME` vazio ou relativo conta como ausente; as barras
  comparam os pares (tarefa, repetição) válidos nos dois braços, os vereditos são
  `passa`/`falha`/`insuficiente`, e os arquivos modificados vêm do diff contra o `base`;
  `memory retry` entra nas listas de comandos locais; a tabela de comandos do README ganha
  `doctor --json`/`--jev-model` e a regra do `--state-dir`.
- **Plano jev-mem:** o mapa de arquivos (§4) lista os seis módulos que faltavam, deixa de marcar o
  controlador como `cfg(feature = "online")` e marca `tests/memory_hosts.rs` como pendente; o
  cabeçalho e o registro de evidência citam a auditoria; a T6.1 diz o que a auditoria já cobriu.
- **Changelog:** as linhas do D-138 ao D-144 estavam em ordem crescente dentro do bloco
  decrescente; foram invertidas.
- **Handoff:** data, D-145, lista de suítes de teste, seis braços, a linha da auditoria e as
  pendências da auditoria e da memória.
- **CI e código:** o comentário do workflow fala nos três testes de `online_live.rs`; os
  comentários de módulo de `src/cli.rs` (o subcomando `memory`) e de `src/memory/mod.rs` (o
  controlador compila no build padrão) estavam desatualizados.

## D-146 — Revisão de 2026-10-04: os cinco de maior impacto

**Data:** 2026-10-04 14:00.

**Contexto:** uma revisão de código só de leitura, pedida pelo mantenedor com um roteiro de Rust
(correção, edition 2024, runtime, FFI, MCP, segredos, HTTP, código morto, testes, custo), listou
achados com evidência por arquivo e símbolo. Fechou por evidência o que o `Cargo.toml` não diz: o
`rust-mcp-sdk` 2.0.0 liga o tokio com `full` (o `cargo tree` mostra `fs`, `net` e `signal` em todo
build), o build padrão segue sem crate de rede (CA-10), e o `libc` só fornece constantes
(`#![forbid(unsafe_code)]` nas duas raízes) e já vinha no grafo pelo tokio. O mantenedor pediu os
cinco de maior impacto em produção.

**Decisão:** os cinco corrigidos em TDD, um commit por achado, com o teste vermelho visto falhar e
mutações que o derrubaram:

- **Leitura do online na thread assíncrona** (registrada sem correção no D-144): a descoberta
  percorria os arquivos de ignore, lia até 8 MiB e calculava o sha256 na thread assíncrona, para os
  arquivos do planner, os vizinhos do lookahead, a conferência de frescura antes de cada tentativa
  (no scheduler) e a de antes da saída. Agora o coordenador usa `OnlineEngine::on_disk`
  (`spawn_blocking`), e o scheduler aguarda a frescura no pool bloqueante antes de lançar a
  tentativa, com a mesma ordem e a mesma contagem de requests; uma conferência que entra em pânico
  conta como fonte mudada. O teste que faltava no D-144: um `.gitignore` que é uma FIFO segura cada
  travessia até alguém abrir a outra ponta, e num runtime de uma thread só uma task dessa thread
  abre; uma leitura feita nela nunca termina.
- **TOCTOU no `WorkspaceReader::snapshot`:** os componentes eram conferidos por
  `symlink_metadata` e o arquivo lido de novo pelo nome. Um nome trocado entre os dois era lido
  assim mesmo: um link para fora do workspace era seguido (e o conteúdo podia ir ao classificador),
  e uma FIFO travava a leitura. O teste de corrida achou o link em 6 a 40 de cerca de 3.000 leituras.
  Agora o arquivo é aberto uma vez com `O_NOFOLLOW | O_NONBLOCK`, e as conferências de arquivo
  regular e de tamanho valem para o que foi aberto, como no `read_checked` do store. Fica um
  resíduo: um diretório intermediário trocado por link ainda é seguido; fechar isso pede `openat`.
- **Chave do provedor nos processos filhos:** `RIPWIRE_BROKER_JEV_API_KEY` era herdada pelo
  ripwire (`--version` e servidor MCP), pelo summarizer (programa de terceiros) e seu comando de
  versão, e pelo `git` (do `doctor` e da impressão da árvore). Como `remove_var` é `unsafe` na
  edition 2024 e o crate proíbe `unsafe`, a variável fica no ambiente do broker. Cada filho criado
  por `Command` a remove com `env_remove`. O lançamento do ripwire MCP pelo SDK só sabe acrescentar
  variáveis, então recebe a variável vazia, que conta como ausente. O nome virou uma constante só,
  `online::KEY_VAR`, fora da feature `online`. Os testes de reexecução rodam o próprio binário de
  teste com a chave só no ambiente do filho; o ambiente do processo de teste nunca muda.
- **`ripwire --version` sem prazo:** `serve` (antes de responder ao host), todo hook que pergunta,
  `prompt` e `doctor` travavam com um binário parado no `--version`; o `doctor` levou 60 s no teste
  vermelho. O laço com prazo do `git` da impressão da árvore virou `bounded::output`, usado pelos
  dois. Ele lê o stdout numa thread, espera a resposta só até o prazo, mata o filho que ainda roda e
  abandona o processo que ele deixou segurando o pipe. O `--version` tem 5 s.
- **Worker de memória silencioso:** o laço descartava todo erro, e um enriquecimento que falhava
  encerrava o laço de jobs sem dizer nada. Um store inutilizável deixava a memória coletando sem
  nunca processar. Agora cada etapa (retenção, ingestão, enriquecimento, consolidação) diz no stderr
  quando começa a falhar ou falha de outro jeito, uma vez, e um sucesso limpa o registro; `Locked`
  não é falha. Retenção e ingestão, que fazem `fsync`, passaram ao pool bloqueante; essa mudança não
  tem teste vermelho determinístico, porque o store não abre nada que possa bloquear. Achado do
  CodeRabbit no PR #57: um 401/403 volta como execução (`Enriched.auth_failed`), não como recusa, e
  suspende o worker até o servidor reiniciar; as chamadas seguintes voltam vazias, e nada era dito.
  Agora o worker suspenso diz isso uma vez, na etapa `provider`. O teste usa
  `Runtime::start_reporting`, que recebe as linhas em vez do stderr.

**Mutações:** três no leitor (sem `O_NOFOLLOW`, sem `O_NONBLOCK`, sem a conferência de arquivo
regular); três na leitura fora da thread (o `on_disk` inline, a frescura final inline, a frescura do
scheduler inline); seis na chave (cada um dos seis pontos); três no prazo (o prazo de 60 s, a espera
sem prazo pelo leitor, o filho não morto no prazo); três no worker (sem o `eprintln!`, sem a
deduplicação, a ingestão silenciosa) e duas na suspensão (sem o aviso, sem a deduplicação). Todas
derrubadas.

**Registrado sem correção:**
- o pânico do worker de memória fora do pool bloqueante segue sem ser observado (não há costura
  para provocá-lo);
- o enriquecimento e a consolidação ainda gravam na thread assíncrona;
- os achados restantes da revisão: `unwrap` de mutex dentro de `Drop`, `StateStore::load` sem
  `O_NOFOLLOW`/`O_NONBLOCK`, entradas do `Inflight` sem guarda de drop, stdout do summarizer sem
  limite, o `__watch` que pode matar um pid reaproveitado, `--budget` truncado em `u32`;
- no eval, `is_error` sem distinguir falha de infraestrutura (falta um transcript real de erro de
  API) e o `run_agent` que escreve o prompt antes de ler.

**Falha intermitente, 4ª ocorrência:** `shell_edits::a_fast_fingerprint_resets_the_slow_count`
falhou uma vez nos gates locais e uma vez em cinco execuções isoladas logo depois, sempre na primeira
asserção. Depois disso, não se repetiu em 30 execuções isoladas nem em 6 execuções do binário `cli`
inteiro, nem no `master` (15 isoladas, 6 inteiras). O teste põe um `git` atrás de `sleep 0.06` nas
duas chamadas e conta com terminar nos 500 ms do orçamento; sob carga de processos, estourar o
orçamento desliga a detecção em vez de contar uma impressão lenta. O `bounded::output` repete o laço
anterior (o mesmo poll de 2 ms), então a falha fica registrada como sensível a carga, sem correção.

**Testes:** 694 → 702 no build padrão, 710 → 719 com `online` (mais dois ignorados, os filhos dos testes de reexecução).

## D-147 — Achados baixos da CLI, dos hooks e do estado

**Data:** 2026-10-04 18:30.

**Contexto:** o mantenedor pediu os grupos 3 (o que a revisão do D-146 deixou) e 4 (os achados
baixos, o código morto e as simplificações das auditorias do D-143 e do D-144). Os relatórios da
auditoria só existiam na conversa; foram recuperados do histórico da sessão. Este registro cobre a
primeira área: CLI, hooks, instalador, `doctor`, estado, summarizer e supervisor. Um commit por achado,
teste vermelho visto falhar, mutações derrubadas.

**Corrigidos:**

- **Hook com stdout fechado:** `println!` entra em pânico com EPIPE, e o hook saía com 101 apesar de
  prometer sempre 0. Agora `writeln!` com o erro ignorado, como o status line.
- **Relógio para trás:** `now.saturating_sub(last_edit_ms)` dava 0 e lia como "dentro da janela";
  toda edição ficava segurada até o relógio alcançar. Agora um relógio que voltou fecha a janela.
- **CLI:**
  - `-h`, `--help` e `--version` eram aceitos em qualquer lugar antes do `--`, e
    `prompt … explain the -h flag` imprimia o uso. Agora só valem como argumento próprio, nunca
    como valor de flag nem entre as palavras da tarefa. O `--` encerra as flags, então uma tarefa
    pode citar uma (`prompt -- what does --budget do`).
  - `--budget` e os pids do `__watch` usavam `as u32`: `--budget 4294967296` virava 0. Agora um
    número além da largura é recusado.
  - A mensagem "--online is only available to serve" esquecia o `install` e o `memory drain`.
- **`serve --state-dir`:** `hook --state-dir X --memory` grava o spool em X, mas o `serve` só
  conhecia o diretório padrão e nunca lia esse spool. O `serve` ganhou `--state-dir`, com o mesmo
  sentido dos hooks e dos comandos `memory`.
- **Comando de versão do summarizer:** rodava sem limite antes de o `serve` responder ao host e no
  `doctor`. Agora usa `bounded::output` com 10 s.
- **Sessões nunca apagadas:** cada sessão deixava estado, lock e projeção do status line para
  sempre, e o `hook-stats` lia todos. O primeiro evento de uma sessão nova apaga os arquivos de
  sessões que ninguém tocou por 30 dias.
- **Hooks do instalador:** eram reconhecidos por substring. Um binário renomeado duplicava os hooks
  a cada reinstalação, um comando alheio que só citasse as duas palavras era apagado, e um grupo
  alheio já vazio sumia. Agora um hook é nosso quando o programa é um nome do broker ou o binário que
  instala e o primeiro argumento é `hook`, como o status line já era reconhecido. Só sai o grupo que
  a remoção esvaziou.
- **Estado da sessão lido como os outros arquivos privados** (grupo 3): `StateStore::load` e
  `sessions` liam por nome. Uma FIFO travava o hook para sempre, um link era seguido, e não havia
  limite de tamanho. Agora o arquivo é aberto uma vez com `O_NOFOLLOW | O_NONBLOCK`, e só se lê um
  arquivo regular de até 16 MiB.
- **Summarizer** (grupo 3): escrevia o prompt inteiro antes de ler a resposta, e um modelo que
  imprime antes de ler travava os dois até o limite duro. Agora escreve e lê ao mesmo tempo. A
  resposta é lida até 1 MiB; acima disso é recusada e o modelo, morto.
- **Watcher e pid reaproveitado** (grupo 3): o `__watch` podia mandar `kill -9` a um processo alheio
  que herdasse o pid do ripwire. O watcher lê o início do filho ao começar (`ps -o lstart=`, ou a
  flag `--child-started`) e não mata um processo que começou em outra hora. A primeira versão fazia
  o supervisor ler esse início antes de lançar o watcher; isso alargava a janela em que um
  supervisor morto deixa o ripwire sem vigia, e o `killing_the_supervisor_does_not_orphan_ripwire`
  passou a falhar nos gates. O watcher voltou a ser lançado logo depois do filho.
- **`doctor` perguntava a versão duas vezes:** o lançamento agora reaproveita a que já leu.

**Código morto e simplificações:**

- **Removidos:**
  - `ServeArgs::online_origin` com `OnlineOrigin`: lido só pelos testes;
  - o parâmetro `_host` de `hook::handle`;
  - o ramo inalcançável do `Drain` em `main`.
- **Unificados:**
  - a segunda validação de `--memory-write-candidates` (agora `Flags::within`);
  - os defaults do provedor (`online::DEFAULT_MODEL`, `DEFAULT_TIMEOUT_MS`, `DEFAULT_MAX_IN_FLIGHT`,
    e `memory::runtime::DEFAULT_WRITE_CANDIDATES`; o modelo estava escrito em quatro lugares);
  - os três SHA-256 com prefixo de tamanho, em `identity::hash` (um teste fixa uma chave de nota,
    para as já guardadas continuarem valendo).
- **Divididos:** `main` em uma função por comando; `cli::parse` em uma por subcomando; três passos de
  `hook::run` (impressão da árvore, `Policy`, versão em cache).
- **Pequenos:**
  - o `is_shell` calculado duas vezes;
  - o `is_sorted` antes do `sort`;
  - a dupla busca nas tabelas de flags (agora um guard `if let`);
  - três clones redundantes;
  - o `resume` agora tem nome no `match`;
  - a documentação do `wait_background`, que prometia um desligamento gracioso inexistente.

**Não feitos, com o motivo:**

- **Teto duro na saída do hook (A2):** com 120 a 1.000 itens cortados, a saída fica abaixo de 9.000
  caracteres. Sem caso que falhe, nenhuma guarda foi acrescentada; o caso ficou como teste de
  regressão.
- **Helper do diretório de estado:** as nove ocorrências são o mesmo `or_else(StateStore::default_dir)`
  de uma linha; a regra já mora num lugar só (`default_dir` e `env_dir`, D-144).
- **`VisibleStats.events`:** está no formato da projeção documentado no PRD §24.
- **Variantes de `statusline_state::Read`:** distinguem o motivo para quem observa, ainda que o
  `main` trate todas igual.
- **Locks:** o lock da sessão espera e o slot remoto da memória não; são regras diferentes.
- **Relógios:** `hook::now` é em segundos, não um clone do relógio em milissegundos da memória.
- **`host`/`event`:** já são uma tabela em forma de `match`.

**Teste intermitente:** o fixture do `git` lento (60 ms por chamada, duas chamadas, dentro dos
500 ms do hook) passou a dormir 30 ms por chamada, ainda acima dos 50 ms do limiar (fixado por
uma asserção de compilação). Ele roda o `git` falso uma vez antes do hook, porque no macOS a
primeira execução de um executável novo é lenta, e o grava com `common::write_executable` (ETXTBSY
no Linux). O `shell_edits` passou de 1 falha em 8 execuções para 0 em 15. Com três suítes ao
mesmo tempo, os limiares de tempo real ainda cedem. Na mesma tarde, o
`killing_the_supervisor_does_not_orphan_ripwire` falhou quatro vezes seguidas com a máquina em
carga média 9; não falhou nas sete execuções seguintes.

**Testes:** 702 → 717 no build padrão, 719 → 735 com `online` (gates locais verdes).

## D-148 — Achados baixos do núcleo MCP

**Data:** 2026-10-04 19:40.

**Contexto:** a segunda área dos grupos 3 e 4 (D-147): `broker`, `mcp`, `upstream`, `normalize`,
`budget` e o roteador. Um commit por achado, teste vermelho visto falhar, mutações derrubadas.

**Corrigidos:**

- **Símbolos além do limite:** `context_after_edit` verifica no máximo cinco símbolos e descartava o
  resto em silêncio. Agora a limitação `symbols_truncated` os nomeia.
- **Corte declarado sobre conteúdo não mostrado:** `item_truncated` era escrito antes de a sessão e
  o orçamento decidirem. Um corpo depois enviado como referência curta, ou deixado de fora, ainda
  vinha com "content of X cut" e ocupava orçamento. Agora a limitação só fica para um item mostrado
  com conteúdo.
- **Tarefa vazia:** o schema diz `minLength: 1`, mas nada o aplicava; o ripwire recusava e a resposta
  virava `upstream_refused`. Agora é `invalid_input`, sem chamada.
- **Status que acusava queda com o broker conectado:** o status lia o broker com `try_lock`, e toda
  chamada de ferramenta toma o mesmo lock. Com chamadas em voo, 297 de 300 leituras diziam
  `available: false, reconnecting: true`. O broker conectado foi para um `OnceLock`, lido sem lock;
  um mutex à parte só serializa as tentativas de conexão.
- **`isError` do upstream:** um `CallToolResult` marcado `isError` era lido como resposta. Agora é
  `UpstreamError::Refused`. O ripwire 0.6.4 usa erros JSON-RPC, então o defeito era latente.
- **`affected` ausente:** a limitação dizia que o gate não podia concluir, mas o `affected` nunca
  decide o gate (D-013). Agora diz que falta essa verificação.
- **Cancelamento entre `waiting` e `running`** (sem teste vermelho): o id saía de um mapa e entrava
  no outro com o lock solto no meio, e um cancelamento nessa janela se perdia. Agora a passagem é
  feita sob o lock de `waiting`, que o `cancel` também toma primeiro. A janela é de microssegundos,
  e pela costura pública não há teste determinístico (D-094).
- **Registro de chamadas em voo** (grupo 3; sem teste vermelho): uma chamada descartada pelo SDK ou
  desfeita por pânico deixava sua entrada em `running`. Uma guarda de drop agora a remove em todo
  caminho.
- **Poda de sessões e lock** (comentário do CodeRabbit no PR #58): uma sessão retomada depois de 30
  dias segura o lock enquanto carrega o estado. Uma sessão nova que podasse nesse instante apagava o
  estado antes, e a retomada perdia o seu. Agora a poda só apaga o estado e o lock de uma sessão
  enquanto segura esse lock, e pula a sessão cujo lock está seguro. Um lock órfão antigo também sai.

**Simplificações:**

- **`normalize`:**
  - `unparsed(verb)` no lugar de seis cópias;
  - `inferred()` para `route_uncertain` e `symbol_not_found`;
  - `GraphGaps` no lugar de um `serde_json::Value` montado só para ser lido de volta;
  - `recall` sem `remove(0)` quadrático;
  - `cap_items` corta no lugar em vez de copiar.
- **`broker`:**
  - `Intent::as_str`, `UpstreamError::kind`, `has_gate_risk`, `SummarizerStatus::default()` e
    `shown_workspace` (a regra de redação estava em dois lugares);
  - um construtor só para o registro de uma requisição;
  - o `envelope_full` dividido em `reserve`, `suppress_seen` e `included`;
  - o status do gate em `gate_status`.
- **Roteador:** a tarefa é minúscula e dividida uma vez (eram até quatro), e só se classifica nos
  modos `auto` e `change`.
- **Documentação:** o comentário de `in_workspace` voltou ao lugar; `Role::{Test, Config, Risk}`
  dizem que são reservados no schema v1 (PRD §10.1).

**Não feitos, com o motivo:**

- **`unwrap` de mutex dentro de `Drop` (B11):** sem fonte de pânico nas seções críticas, é defesa em
  profundidade sem defeito demonstrado, a escolha que o mantenedor já recusou no D-094.
- **Reservas que ocupariam todo o orçamento (B8):** nos pisos reais sobram itens (cerca de 174
  tokens com `--memory`, 67 só com o summarizer), e o envelope já diz `truncated` com `next_step`.
- **`add_notes` despejando itens na ordem errada (B9):** inalcançável. A reserva de notas (D-103) é
  medida pela forma mais larga do que `add_notes` escreve, então ele sempre cabe ao tirar notas.
- **`max_edit_checks` e `max_item_tokens` nunca configurados:** são campos do `BrokerConfig`, e o
  PRD os descreve como limites configuráveis.
- **API pública usada só por testes:** com a convenção de testar por costuras públicas (D-094), o
  que os testes exercitam é público.
- **`"implement"` repetido no roteador:** já tinha saído na reescrita do D-144.
- **`call()`:** é o ponto único de conversão de erro, usado por todos os verbos.

**Testes:** 717 → 724 no build padrão, 735 → 742 com `online`. Nos gates locais, três testes de tempo real do `shell_edits` falharam no build `online` com o `syspolicyd` do macOS a 95% de CPU (ele verifica cada executável novo que os testes criam); passaram em duas repetições.

## D-149 — Achados baixos do modo online

**Data:** 2026-10-04 21:25.

**Contexto:** a terceira área dos grupos 3 e 4 (D-147): `src/online/`. Um commit por achado, teste
vermelho visto falhar, mutações derrubadas.

**Corrigidos:**

- **Lote obsoleto contado duas vezes:** as duas metades de um lote dividido têm o id do job, e
  `stale` não era deduplicado. Um lote somava 2 em `stale_batches`.
- **`Retry-After` além de `u64`:** dígitos demais davam `None`, e o scheduler esperava o 1 s padrão
  em vez de desistir. Agora é `Duration::MAX`; o worker da memória já limita a espera antes de
  somá-la a um instante.
- **Ganho além do ripwire:** `semantic_only` era contado na admissão, antes de a conferência de
  frescura tirar os arquivos que mudaram. Agora conta o que sobra.
- **`last_error`:** era a primeira chave de um `BTreeMap`, a ordem alfabética. Uma chamada que
  falhou `invalid_response` e depois `rejected` dizia `invalid_response`. Agora é a falha mais
  recente. Como o `last_error` do upstream, fica até outra falha o substituir.
- **Credencial recusada:** o scheduler parava num 401/403, mas o `discover` não sabia disso, e um
  estágio seguinte montava outro scheduler e mandava os lotes com a mesma chave. Agora a
  descoberta lembra a recusa, e nenhum estágio seguinte envia nada.
- **Arquivos de segredo:** a lista ganhou as variáveis e o estado do Terraform (`*.tfvars`,
  `*.tfstate`, `*.tfstate.backup`), `secrets.toml`, `kubeconfig`, `.htpasswd` e `.git-credentials`.

**Documentado em vez de corrigido:**

- **Métricas `jev_*` com `--memory`:** descoberta e memória dividem um teto de pedidos em voo, e o
  `Metered` da descoberta envolve o cliente compartilhado. Assim, `jev_latency_ms` e
  `jev_in_flight` incluem a espera, e um pedido cancelado na fila já conta em `jev_requests_total`.
- Medir depois da espera exigiria mudar o trait `Classifier` ou desmontar o cliente compartilhado
  que dois testes fixam (um teto só para os dois), o que é desproporcional para uma métrica.
- O PRD §23.11 agora diz o que os números significam.

**Não reproduzido:**

- **Caminho do planner com `./`:** o auditor, que o marcou como incerto, suspeitava que o lookahead,
  comparando caminhos crus, perguntaria de novo pelo mesmo arquivo. Os caminhos chegam normalizados
  ao planner, e o caso ficou como teste de regressão.

**Código morto e simplificações:**

- **Removido:** `FileEvidence.location_only`, escrito e nunca lido.
- **Unificado:**
  - um `ordered_map` para os mapas JSON ordenados do pedido;
  - um `fifo::FifoMap<K, V>` para o cache de notas e o cache semântico, com o despejo e os tetos
    inalterados.
- **Movido:** o tamanho do pedido passa a ser medido antes do lock das métricas.
- **Dividido:** o `discover` (cerca de 200 linhas) em `lookahead`, `drop_changed` e `record`.

**Não feitos, com o motivo:**

- **Diretório intermediário trocado por link (grupo 3):** fechar a corrida pede `openat`, que a
  biblioteca padrão não expõe. Os caminhos são o crate `rustix` ou `unsafe`, que o crate proíbe.
  Fica para o mantenedor decidir.
- **Regra de vários fragmentos de `file_decision`:** é uma regra especificada e testada, ainda que
  a produção só passe um fragmento.
- **`SemanticCache::is_empty`:** o clippy exige esse método ao lado de um `len()` público.
- **API pública usada só por testes:** é a convenção das costuras públicas (D-094).
- **Tabela de limitações do `merge`, varreduras lineares e cópias do texto das unidades:** são
  estética ou micro-otimização sem medição.

**Testes:** 724 → 731 no build padrão, 742 → 749 com `online` (gates locais verdes).

## D-150 — Achados baixos da memória, primeira parte

**Data:** 2026-10-04 22:15.

**Contexto:** a quarta área dos grupos 3 e 4 (D-147): `src/memory/`. O mantenedor pediu o handoff
atualizado e os PRs abertos mesclados no meio do trabalho, e esta parte fecha com sete achados; os
restantes da memória e a área do eval seguem em outro registro. Um commit por achado, teste vermelho
visto falhar, mutações derrubadas.

**Corrigidos:**

- **Gasto de leitura que não chegou à quota:** quando o lock da quota ficava ocupado durante toda a
  espera, ou a gravação falhava, a entrada ficava em memória pela vida do processo. Este processo
  seguia descontando, mas os outros, e ele mesmo depois de reiniciar, não viam o gasto, e o teto de
  24 horas compartilhado era subcontado. Agora o gasto que falhou é marcado como tal, e a próxima
  leitura o soma à sua própria gravação.
- **Leitura com uma requisição:** uma leitura precisa de duas para entregar algo (roteamento e
  pontuação). Com uma, gastava o roteamento e parava no limite sem nada para mostrar. Isso
  acontecia com `--memory-read-request-limit 1`, com um `--jev-request-limit` pequeno ou com uma quota
  que deixa uma tentativa. Agora não pergunta nada e diz que está degradada, como com zero. O teste
  antigo `request_limit` fixava o defeito (1 requisição, 0 memórias) e passou a medir a parada no
  limite de 2.
- **Arquivos de lease:** `leases/<id>.lock` ficava para sempre, depois de `Done`, `forget`,
  retenção e `forget --all`. O disco crescia, e um id esquecido continuava como nome de arquivo.
  Agora sai quando o job não pode mais ser tomado: terminado, falho ou fora do estado.
- **Temporários de escritor morto:** um snapshot ou uma geração temporária deixada por um escritor
  que morreu guarda texto de memória, e só o `forget --all` apagava os de snapshot. `forget <id>` e a
  retenção também os apagam agora, sob o lock de escrita que todo escritor desses arquivos segura. O
  temporário da quota, gravado sob outro lock, só sai se for antigo.
- **`memory drain` que perde o slot:** o drain conferia o slot remoto com um temporário que o
  soltava na hora. Se o `serve` o tomasse entre jobs, o worker dizia "nada", e o drain respondia
  `Empty` com jobs pendentes. Agora um "nada" confere o slot de novo, e um slot seguro por outro
  processo é `Busy`. O teste usa o relógio que o drain recebe para tomar o slot depois da sonda.
- **Worker esperando o store na thread assíncrona** (grupo 3): os locks do store esperam com
  `std::thread::sleep` por até 2 s, e as gravações sincronizam arquivos e diretórios. O worker as
  fazia na thread que divide com o servidor (tomar, terminar e gravar um job, cobrar a quota,
  carregar e gravar uma rodada de consolidação). No teste vermelho, um timer de 10 ms não avançou
  nenhuma vez em 2 s. O `Store` é um diretório e seus limites, então virou `Clone`, e
  `Store::blocking` roda cada chamada numa cópia no pool bloqueante, sem mudar assinaturas públicas.
  A conferência de revogação antes de cada nota derivada continua por nota.
- **Id adulterado:** `Record::parse` não confere o `node_id`, e um spool adulterado podia pôr um id
  como `../escape` nos jobs. Todo `lease_next` passava a falhar com `InvalidId`, e o enriquecimento
  parava. Agora o ingest recusa um registro cujo id não nomeia o próprio arquivo de spool, e o
  `lease_next` pula um id inválido de um estado antigo.

**Também nesta sessão:**

- **PRs mesclados:** o #60 (dependabot) e o #61 (o prompt da revisão de Rust, o prompt de CI/CD
  revalidado e o plano de CI/CD do mantenedor).
- **Branches apagados:** os locais e remotos criados há mais de 10 horas. Os quatro que não eram
  ancestrais do `master` tinham PRs mesclados por squash (#28, #29, #45 e #46).
- **Teste intermitente no CI:** `bookkeeping_writes_keep_the_snapshot_warm` falhou uma vez no job
  `online` do #60, com `memory_incomplete` por prazo. O teste dá 100 ms à leitura e passou na
  reexecução.

**Seguem para o próximo registro:**

- **Memória:**
  - o ingest preso perto do teto do snapshot;
  - o `memory retry` que não alcança jobs pendentes com `not_before`;
  - as somas da quota que estouram num `quota.json` corrompido;
  - o pânico do worker fora do pool bloqueante;
  - o código morto e as simplificações da área.
- **Eval:** a área inteira.

**Testes:** 731 → 738 no build padrão, 749 → 756 com `online` (gates locais verdes).

## D-151 — Achados baixos da memória, segunda parte, e do eval

**Data:** 2026-10-05 00:30.

**Contexto:** a quarta e a quinta áreas dos grupos 3 e 4 (D-147): o que o D-150 deixou da memória e
o eval inteiro. Um commit por achado, teste vermelho visto falhar, mutações derrubadas. Os
achados do eval E7 e E9 dependiam de um transcript real. Os dois foram gravados com o Claude Code
2.1.289 apontado para uma porta fechada (`ANTHROPIC_BASE_URL=http://127.0.0.1:9`), sem requisição
para fora e sem custo.

**Corrigidos, memória:**

- **Lease de job vivo apagado** (CodeRabbit no #63): a retenção e o `forget` apagavam o arquivo de
  lease mesmo com um worker vivo segurando o lock. Um job reingerido com o mesmo id tomava um segundo
  lock, e o `Done` do primeiro worker marcava o job novo. Agora:
  - o arquivo só sai depois de tomado o seu lock;
  - um lease seguro fica, e a retenção o remove depois como órfão;
  - o `finish` ignora um lease cujo run ou estado não bate mais com o job.

  O `lease_next` também apaga o lease de um job que esgota as execuções.
- **Somas da quota:** eram somas `u32` simples. Um `quota.json` editado à mão ou corrompido entrava
  em pânico em debug e dava a volta em release, o que libera a quota. Todas saturam agora.
- **`memory retry` e jobs adiados:** um job que o `Retry-After` de um 429 adiou (por até uma hora)
  ficava pendente com `not_before`, fora do alcance do comando. Agora fica pronto na hora, com as
  execuções que já tinha, e a mensagem conta "failed or waiting".
- **Ingest perto do teto do snapshot:** a estimativa de crescimento deixava de fora a entrada do job
  e os dígitos de `ingest_seq` e `generation`. Perto do teto, o lote passava pela estimativa e era
  recusado inteiro pela conferência final, a cada tick. Agora entra o que cabe.
- **Pânico do worker** (grupo 3): o worker só era abortado no drop. Um pânico fora do pool bloqueante
  encerrava a memória pela vida do servidor sem aviso. Uma task de vigia agora diz uma vez que o
  worker parou; parar o servidor não é pânico e não diz nada.
- **Simplificações:**
  - um laço só de espera por lock (`lock_waiting`);
  - o slot remoto via `lock`;
  - `admission::RENDERER_VERSION` removido;
  - as palavras do controller vêm de `index::tokens`.

**Corrigidos, eval:**

- **E1, guarda de shell contornável:** `timeout 30 graft`, `nice -n 5 graft`, `sudo -u x graft`,
  `env -u V graft`, `stdbuf`, `bash -lc '…'`, `if`/`do`/`{`/`!` antes do comando, `xargs graft` e
  `find -exec graft` escapavam da checagem de contaminação. A guarda agora:
  - pula o valor das opções de cada wrapper e a duração do `timeout`;
  - acha `-c` entre flags curtas;
  - ignora palavras-chave;
  - segue `-exec`/`-execdir`/`-ok` (o `find` continua contado como busca).
- **E2, `{repo}`/`{fix}` sem aspas:** um caminho com espaço, aspa ou `;` virava várias palavras no
  `sh -c`, ou rodava parte do caminho como comando. Os valores entram como uma palavra só, entre
  aspas simples quando precisam; os simples ficam iguais.
- **E3, `spent` avaliado sempre:** `before.and(spent(..))` rodava `memory status` depois de cada
  sessão de braço sem memória. Agora é `and_then`.
- **E4, id de tarefa como nome de arquivo:** `../x` ou `a/b` gravavam transcript e logs fora do
  diretório de saída. O `check` agora aceita só letras, dígitos, `.`, `_` e `-`, sem `.` no início.
- **E5, CLI do `ripwire-eval`:** o comando agora recusa:
  - `--repeats 0` (que não rodava nada) e `--repeats 4294967297` (que virava 1 por `as u32`);
  - braço ou flag repetidos;
  - flag que o comando não lê;
  - `report` sem `results.jsonl`.

  O `--help` agora sai 0, com o uso no stdout.
- **E6, `history_incomplete` nunca lido:** o relatório agora lista essas sessões à parte e as deixa
  fora das médias. Só braços com memória recebem a marca, porque só eles carregam histórico.
- **E7, `is_error` sem distinguir infraestrutura** (grupo 3): com a API inacessível, o Claude Code
  encerra a sessão com `is_error: true`, `subtype: "success"` e `terminal_reason: "api_error"`. A
  sessão contava como falha do braço; agora é inválida e diz o erro.
- **E8, prompt escrito antes de ler** (grupo 3): o prompt era escrito inteiro antes de o relógio do
  timeout começar. Um agente que não lia um prompt maior que o pipe segurava a execução até sair:
  30 s num timeout de 1 s no teste vermelho. Agora o prompt vai de uma thread própria.
- **Código morto e simplificação:**
  - `transcript::read` removido;
  - os quatro jeitos de chamar git no eval viraram `eval::git`, que também fecha o stdin que a
    checagem do corpus deixava aberto.

**Também nesta sessão:**

- **Diagrama** (`spec/diagrams/`, último no D-132): ganhou a memória, com o store por workspace,
  o worker do `serve --memory` e o seu HTTPS para o Jev, e uma visão guiada "Memory". O layout foi
  compactado para caber em 1440×900. `deliver` e `visual-check` do archify passaram em 1440×900,
  1600×1000, 1920×1080 e 2048×1320, e a captura foi conferida a olho.
- **Imagens do OrbStack:** as três baixadas para diagnosticar o CI do #55 foram apagadas; o
  `postgres`, que não era desta sessão, ficou.

**Fechado sem mudança:**

- **E9, o status `connected`:** o init real do Claude Code 2.1.289 com o broker na
  `--mcp-config` traz `{"name": "ripwire-broker", "status": "connected", "source": "dynamic"}` em
  três de três sessões. É o valor que a checagem exige.
- **Mutante equivalente:** trocar `counts` por `valid` no filtro de `paired` sobrevive, porque a
  interseção de chaves já vem de `counts`.

**Segue pendente:**

- o diretório intermediário trocado por link no leitor do online, que pede `openat` (crate `rustix`
  ou `unsafe`): decisão do mantenedor;
- `unwrap` de mutex em `Drop` (D-094);
- os itens de API pública usados só por testes;
- as refatorações maiores do D-143 (`read_with`, `commit_*`, batches, `admit`/`admit_note`).

**Testes:** 738 → 754 no build padrão, 756 → 772 com `online` (gates locais verdes).

## D-152 — Leitor do workspace por `openat`

**Data:** 2026-10-05 02:30.

**Contexto:** o resíduo do D-149. O `WorkspaceReader::snapshot` confere cada componente com
`symlink_metadata` e depois abre o arquivo pelo caminho inteiro, com `O_NOFOLLOW` só no último
componente. Um diretório do caminho trocado por um link depois das conferências era seguido, e o
conteúdo de fora do workspace podia ir ao classificador remoto. A biblioteca padrão não expõe
`openat`, e o crate proíbe `unsafe`.

**Decisão:** a crate `rustix` (só as features `std` e `fs`), escolhida pelo mantenedor em vez de
uma exceção ao `#![forbid(unsafe_code)]`. Ela já estava no grafo pelo `tempfile` dos testes, não
tem rede (CA-10 segue) e é a base do `tempfile` e do `cap-std`. O `cap-std` resolveria o mesmo com
mais crates para um uso só. A dependência é normal, não da feature `online`: a memória usa o mesmo
leitor no build padrão.

**Mudança:** o arquivo é aberto componente por componente, cada um relativo ao diretório aberto
antes e com `O_NOFOLLOW`; os diretórios com `O_DIRECTORY`, o arquivo com `O_NONBLOCK`. Um link em
qualquer nível falha a abertura (`ELOOP` vira `Symlink`, o resto `Unreadable`), e as conferências
de arquivo regular e de tamanho continuam valendo sobre o que foi aberto. As conferências por nome
de antes ficam, porque dão os motivos na ordem de precedência. Não usei `openat2` com
`RESOLVE_BENEATH`, que só existe no Linux: a descida por componente funciona igual no macOS.

**Teste:** `a_directory_swapped_for_a_link_after_the_checks_is_never_followed`. O mesmo tronco
fundo existe dentro e fora do workspace, e `src` troca de nome com um link para fora de forma
atômica (`renameat_with` com `EXCHANGE`: `RENAME_SWAP` no macOS, `RENAME_EXCHANGE` no Linux). Sem
a troca atômica, o instante em que `src` não existe derrubava toda conferência que o pegava, e a
corrida nunca aparecia. O diretório real fica um tempo variável antes da troca, para que as
conferências, que andam o caminho inteiro, às vezes passem nele logo antes do link. Antes da
correção, 34 e 50 de cerca de 1.350 leituras seguiram o link em 3 s.

**Mutações:** derrubadas: diretórios abertos seguindo link, arquivo aberto seguindo link, arquivo
sem `O_NONBLOCK` (trava na FIFO), diretório aberto pelo caminho inteiro. Sobrevive `ELOOP` como
`Unreadable` em vez de `Symlink`: o motivo só muda dentro da corrida, que os testes não conferem
por motivo, e a leitura é recusada nos dois casos.

**Testes:** 754 → 755 no build padrão, 772 → 773 com `online`.

## D-153 — Migração do repositório para aquental

**Data:** 2026-10-06 15:15.

**Contexto:** o usuário transferiu o repositório da organização `CeciApp` para a sua conta
`aquental` no GitHub. O GitHub redireciona (HTTP 301) `CeciApp/ripwire-broker` para
`aquental/ripwire-broker`, então o clone antigo continuava funcionando, mas o redirecionamento
deixa de valer se alguém criar um repositório com o nome antigo.

**Feito:**

- `origin` passou a `git@github.com:aquental/ripwire-broker.git` (`git remote set-url`; só o
  `.git/config` local, nada versionado).
- `spec/diagrams/ripwire-broker.architecture.json` e o `.html` gerado dele apontam para
  `https://github.com/aquental/ripwire-broker` (a URL do repositório e os 27 links `blob/` para a
  revisão `dff7a9d`).
- `Cargo.toml`, CI e código fonte não referenciavam a organização; nada a mudar.

**Mantido:** as menções a `CeciApp` em D-054, D-055, D-087 (PR #1) e em
`docs/2026-10-03_Jev-Mem.md` são registro histórico e ficam como estão. A nota do D-055 sobre a
titularidade da licença deixa de ter ressalva: repositório e copyright estão com o autor.

## D-154 — O servidor na barra: Jev, memória e online

**Data:** 2026-10-06 15:52.

**Pedido do usuário:** três segmentos novos na barra de status:
- `[jev:N]` no "modo --jev", com as chamadas ao Jev dos últimos 5 segundos;
- `[mem: retr N, stor M]` com `--memory`, com as leituras e as gravações da memória dos últimos 5 segundos;
- `(online)` no fim da linha com `--online`.

**Interpretação:** não existe flag `--jev`. O Jev só entra pelo `--online`, e o `--memory` implica o
`--online`. Por isso `[jev:N]` e `(online)` aparecem juntos, sempre que um `serve` online está vivo. O
`[mem: …]` aparece além deles só com `--memory`. `retr` conta cada leitura de memória do
`context_for_task`. `stor` conta cada observação que as ferramentas despacham para gravar.

**Desenho:** a barra é um processo à parte e só lia a projeção dos hooks, que não sabem o modo do servidor
(§24.3.1). O §24.4.2 deixava "estado ao vivo do servidor MCP" fora da primeira versão, sem IPC nem daemon. O
caminho escolhido mantém isso: um arquivo privado por processo `serve` e workspace, em `statusline/`, com
modo e contagens por segundo (`src/server_status.rs`).
- O `JevClient` registra cada POST antes de enviá-lo, recusado ou não. O broker registra cada leitura, e o
  `Publisher` da memória cada gravação despachada.
- Uma task reescreve o arquivo no máximo uma vez por segundo com atividade nova, e a cada 10 s sem ela. O
  `Drop` apaga o arquivo sob o mesmo lock da escrita, então uma escrita em curso não o recria.
- A barra lê só os arquivos do workspace (até 16), com as proteções do `read_regular`. Ela ignora os não
  renovados há 30 s, porque um arquivo não prova um servidor vivo (§24.6.4), e soma os servidores vivos.
- `render` e `segments` ficam como estavam. `render_with_server` recebe o estado do servidor.
- `[jev:N]` e `[mem: …]` têm a prioridade dos contadores, e `(online)` a de `hooks on`.

**Limites:** o `stor` não vê as observações dos hooks, que são outros processos. Sem `refreshInterval`, a
barra só se redesenha em eventos do host. O instalador continua sem adicioná-lo (§24.7).

**Testes:** 755 → 773 no build padrão, 773 → 793 com `online`. Em TDD, com mutações que derrubam:
- a remoção do arquivo ao encerrar, no teste do publisher e no ponta a ponta do `serve --online`;
- a contagem de leituras e a de gravações da memória, no teste do broker.

## D-155 — Sem chave, chave recusada e o log do Jev

**Data:** 2026-10-06 16:34.

**Pedido do usuário**, no modo `--jev` (o `--online`, como no D-154):
- **sem `RIPWIRE_BROKER_JEV_API_KEY`:** mostrar `[jev: no key]` e ligar a variável global
  `no_jev_api_key`, que faz pular toda chamada ao Jev;
- **chave existente que o Jev recusa** (expirada ou mal copiada): mostrar `[jev: invalid key]`;
- **`--log`:** gravar `jev.log` com tudo o que vai ao Jev e a resposta, com a duração, fácil de ler.

**O que muda numa regra:** o invariante 3 do §23 e o CA-ONLINE-02 mandavam o `serve --online` sem
credencial falhar antes de publicar o MCP, para não haver downgrade silencioso. O pedido o faz subir.
O downgrade continua não sendo silencioso: o stderr diz por quê (sem ecoar o valor) e a barra mostra o
estado. Os dois textos foram riscados e revistos na spec. Os testes que fixavam a recusa
(`online_without_a_credential…`, `memory_without_a_credential…`) agora fixam o comportamento novo.
`doctor --jev-probe`, `memory drain --online` e o eval continuam exigindo a chave: são pedidos
explícitos de falar com o Jev.

**Desenho:**
- **Sem chave:** `online::no_jev_api_key` é um `AtomicBool` do processo, ligado só pelo `serve`. O
  `JevClient` ganhou chave opcional (`without_key`). Sem chave, ou com o interruptor ligado, o `bearer`
  devolve `ClassifyError::NoKey` antes de qualquer envio, contagem ou log. `NoKey` (categoria `no_key`,
  nunca repetido) é tratado como a chave recusada: a descoberta para (`Stop::Auth`) e a memória falha
  com `Failure::Auth`, então os jobs esperam. A resposta é a offline.
- **Chave malformada** (espaço no meio): também não é enviada. Ela mostra `[jev: invalid key]`, e o
  interruptor global fica desligado, porque a chave existe.
- **Estado da chave:** `Activities` guarda `KeyState` (`ok`, `invalid`, `missing`). Um 401/403 marca
  `invalid`, e o próximo 200 volta a `ok`, porque um 403 pode ser passageiro. A mudança é publicada como
  atividade nova, e o arquivo do servidor ganhou `jev_key`. Entre servidores vivos vale o pior estado.
  Na barra o rótulo substitui `[jev:N]`, em vermelho e com prioridade de alerta (`Essential`).
- **`--log`** (só no `serve`, exige `--online`; o `install` não repassa as opções `--jev-*`):
  - o arquivo é `jev.log` no state dir, 0600, aberto sem seguir link, e o caminho sai no stderr;
  - cada chamada é um bloco escrito de uma vez, com régua, número, hora UTC e finalidade
    (`discovery` ou `memory`), e as seções `enviado`, `recebido` (status HTTP, ou "sem resposta", mais
    a categoria do erro) e `duração` (ms do envio ao último byte lido);
  - o JSON sai indentado, e o corpo de uma resposta de erro só é lido quando há log;
  - o header sai como `Bearer [redacted]`, e qualquer eco da chave é trocado antes da escrita.

**Limites:**
- **Contexto:** o arquivo cresce sem rotação e guarda o código enviado ao classificador, então
  apague-o quando não precisar mais.
- **Métricas:** com `NoKey` a memória ainda conta a tentativa na sua métrica, mas nada foi enviado.

**Testes:** 773 → 778 no build padrão, 793 → 804 com `online`. Em TDD, com mutações que derrubam:
- a checagem do interruptor global, num binário de teste próprio, porque o estado é do processo;
- a marcação de chave inválida;
- a redação da chave no log.

Um teste antigo de memória (`hashes_and_generation_are_revalidated_right_before_delivery`) falhou
uma vez na suíte cheia, num `unwrap` do `forget` sob carga. Ele passou em 5 de 5 execuções isoladas e
na suíte seguinte. Ele usa `Recall` direto, que esta mudança não toca.

## D-156 — Prazos da leitura de memória e recurso local

**Data:** 2026-10-06 18:06.

**Sintoma:** num teste ponta a ponta com `serve --memory` e o Jev real, o `context_for_task` nunca
devolvia memória. A leitura parava em `stop_reason: deadline`, às vezes com `requests 1` e
`visited 0`, às vezes com `visited 2` e mesmo assim sem nada. O braço determinístico, sobre o mesmo
store, entregava as duas memórias.

**Causas:**
- **A fila contava como HTTP.** Com `--memory`, descoberta e memória dividem 4 pedidos em voo
  (`Shared`). O `Run::ask` punha a chamada inteira, espera pela vaga incluída, dentro dos 250 ms da
  tentativa. Uma leitura atrás da descoberta estourava antes de enviar. O PRD dá os 250 ms à
  tentativa HTTP (§8.2), então isso era bug.
- **O Jev é mais lento que a tentativa.** Com `--log`, as chamadas mediram 255–418 ms na descoberta
  e 228–334 ms na memória. Mesmo sem fila, uma tentativa de 250 ms quase nunca cabia.
- **Nada validado, nada entregue.** `out.memories` só era preenchido depois do scoring das âncoras.
  Um prazo esgotado no roteamento ou no scoring devolvia a lista vazia.

**Pedido do usuário:** subir a tentativa para 450 ms e o prazo total para 850 ms, e, quando o Jev
não responde a tempo, entregar as candidatas locais como `deterministic_rank`, marcadas como
degradadas.

**O que muda numa regra:** a tabela do §8.2 do PRD jev-mem ("deadline 750 ms", "cada uma ≤250 ms")
e o default de `--memory-read-deadline-ms` (§4: `750`, faixa 1–750) foram revistos. As metas de
latência sobem junto: p95 ≤850 ms e p99 observado ≤900 ms. A spec MCP e o README dizem o mesmo.

**Desenho:**
- **Tentativa:** `ReadConfig::attempt_timeout` passa a 450 ms. `MemoryClassifier::decide_within`
  aplica o limite à tentativa. O `Shared` espera a vaga antes e só então começa a contar. A espera
  sai do prazo da leitura, que continua cortando tudo. Sem retries, como antes.
- **Prazo:** `ReadConfig::deadline` e o default da CLI passam a 850 ms, faixa 1–850. Os 50 ms da
  revalidação final continuam reservados.
- **Recurso local:** `read_with` guarda as âncoras frescas na ordem do índice antes de perguntar
  ao Jev. Se o roteamento ou o scoring das âncoras terminam em `Deadline`, elas saem como no braço
  determinístico, sem `scores`, com `degraded: true` e `stop_reason: deadline`. A limitação
  `memory_incomplete` continua dizendo que a leitura parou cedo.
- **Fora do recurso:**
  - `ProviderError`: um pedido recusado ou quebrado não diz nada sobre as âncoras, então não entrega
    nada.
  - `Cancelled`, `RequestLimit` e `QuestionLimit`: a leitura não terminou por falta de tempo do Jev.
  - Prazo esgotado depois do scoring (expansão, parada): o que o Jev já validou é entregue, como antes.
- **`basis`:** passa a ser de cada memória, `jev_scored` com `scores` e `deterministic_rank` sem
  eles. Numa leitura `jev` os dois nunca se misturam: ela entrega o recurso local inteiro ou só o
  que o Jev validou.

**Junto, sem relação com a memória:** `ripwire_eval_runs_every_arm_and_never_touches_the_source_repo`
falhava no `master` em qualquer shell com `RIPWIRE_BROKER_JEV_API_KEY`. O teste afirma que o braço
`broker-online` recusa sem chave, mas o helper `eval()` herdava o ambiente, e o braço rodava. O
helper agora remove a variável, como `tests/cli.rs` já fazia.

**Medido de novo**, mesmo store e mesmas tarefas, release com o Jev real: de 6 leituras, 5
entregaram memória `jev_scored` (score ~0,77) e 1 caiu no recurso local com as duas âncoras. Antes,
só com a correção da fila, foi 1 de 12, e sem ela 0 de 5.

**Testes:** 778 → 782 no build padrão, 805 → 809 com `online`. Em TDD, os novos e os revistos
falharam antes da mudança:
- `waiting_for_a_slot_is_not_spent_from_the_attempt` (a descoberta segura as 4 vagas por
  300 ms; a memória responde em 100 ms);
- `each_attempt_gets_at_most_450ms_and_there_are_no_automatic_retries`, agora com limite inferior,
  então um corte antes dos 450 ms o derruba;
- `a_read_jev_cannot_answer_in_time_delivers_the_local_anchors_degraded`, no roteamento e no scoring;
- `a_provider_error_is_not_a_late_answer_and_delivers_nothing` e `memories_jev_scored_say_so`;
- `deadline`, `the_deadline_cuts_the_requests` e os defaults da CLI (850, e 851 recusado).

## D-157 — Plano do plugin e do mod do Claude Code

**Data:** 2026-10-06 19:00.

**Pedido do usuário:** um plano em `spec/plan/mod-plan.md` para transformar o projeto num mod do
Claude Code, em duas etapas, validado contra a documentação da Anthropic.

**O que é um mod, e por que duas etapas:** um mod é um plugin cujo comportamento está num módulo
JavaScript ou TypeScript (`hooks/hooks.json` com `"modules"`), que o Claude Code chama em cada
evento. Tudo o que o broker já faz pelos hooks clássicos, pelo servidor MCP e pela skill cabe num
**plugin comum**, que é estável e instalável por nome. O mod acrescenta o que só código dentro do
Claude Code consegue: usar o servidor MCP já conectado em vez de abrir um processo por evento,
entregar memória pelos hooks e desenhar a barra de status. A API dos mods é de acesso antecipado,
exige Claude Code 2.1.287 (o mantenedor tem 2.1.285) e pode mudar entre versões, então ela fica
numa etapa própria, condicionada, e nada da Etapa 1 depende dela.

**O plano:** [`spec/plan/mod-plan.md`](plan/mod-plan.md). Seis fases, trinta tarefas, a regra de TDD
do plano do `--memory` adaptada a três costuras (Rust, arquivos do plugin via `tests/plugin.rs` e
`claude plugin validate --strict`, e o mod via `claude plugin test`). O §2 do plano registra a
validação contra a documentação: 29 recomendações aplicadas, 7 pontos que a documentação não fecha
e viraram tarefas de verificação, e as 7 decisões abaixo.

**Decisões do mantenedor** (todas as recomendadas pelo plano):
- **DM-1 · Binário por script explícito.** `scripts/install-binary.sh` baixa o asset do GitHub Release
  fixado em `scripts/checksums.txt`, confere o SHA-256 e grava em `${CLAUDE_PLUGIN_DATA}/bin/`; o
  hook `SessionStart` só verifica e diz como instalar; `cargo install` continua valendo. Rejeitado o
  download automático na sessão: contradiz a postura de nenhuma rede sem pedido (CA-10, D-064) e
  executaria um binário baixado sem ninguém pedir.
- **DM-2 · Raiz do plugin em `integrations/claude-code/`.** Já tem a skill no layout padrão; os
  modelos `settings.json` e `mcp.json` viram os arquivos reais. Uma pasta nova duplicaria a integração.
- **DM-3 · Servidor MCP chamado `broker`.** Dá `plugin:ripwire-broker:broker` e tools
  `mcp__plugin_ripwire-broker_broker__context_for_task`. O nome muda em relação ao `.mcp.json` de
  projeto em qualquer escolha; o mais curto foi preferido.
- **DM-4 · Marketplace `aquental`.** O nome identifica o publicador, como a documentação exemplifica, e
  comporta outros plugins sem renomear; `ripwire-broker@ripwire-broker` seria redundante. O nome é
  permanente para quem já instalou.
- **DM-5 · Interruptor mod ↔ clássico pelo ambiente.** O mod põe `RIPWIRE_BROKER_MOD_ACTIVE=1` em
  `session.start`; o resolvedor dos hooks clássicos sai com 0 ao vê-la. Um plugin só, com fallback onde
  mods não carregam. Condicionado à verificação T4.1 (a documentação não garante que `$.env.set`
  chegue aos filhos); reserva `CLAUDE_ENV_FILE`, e, se nem isso, dois plugins. Rejeitado responder os
  eventos `classic.*` sem `next`: calaria hooks de outros plugins.
- **DM-6 · Versão fixada igual ao release.** `plugin.json.version` é a tag cujos SHA-256 estão em
  `checksums.txt`; `Cargo.toml` sobe antes da tag; um teste trava a igualdade. Omitir a versão faria
  cada commit virar uma versão nova e desacoplaria plugin e binário.
- **DM-7 · Chave do Jev como opção sensível.** `jev_api_key` com `sensitive: true` vai ao cofre do
  sistema e chega ao servidor por `env`; a variável do shell continua valendo. O resolvedor remove a
  variável vazia, porque o D-155 trataria `""` como chave malformada.

**Fora do plano:** Codex não muda; o eval ganha um braço `broker-plugin` só como proposta (T6.2);
Windows continua fora, como o broker.

**Testes:** nenhum código de produção. O vermelho da T0.1 foi `grep -n "D-157" spec/changelog.md`
saindo com 1; o verde é esta entrada e o plano com `Status: aprovado`.

**Revisão adversarial (Codex), 2026-10-06 19:30:** quatro achados, incorporados no §2.3 do plano:
- o binário em `${CLAUDE_PLUGIN_DATA}/bin/` sobreviveria ao update e seguiria preferido → um
  diretório por versão, e o resolvedor só aceita a versão fixada em `checksums.txt` (DM-1 revista);
- `env` com `RIPWIRE_BROKER_JEV_API_KEY: ${user_config.jev_api_key}` sobrescreveria a chave do shell
  com `""` → a opção viaja em `RIPWIRE_BROKER_PLUGIN_JEV_API_KEY`, e o resolvedor só substitui a chave
  real quando a opção não está vazia (DM-7 revista);
- `context_after_edit({ files: [] })` depois de um Bash reanalisaria uma árvore suja → o mod usa a
  lista do host, senão `git status` antes/depois, e não pergunta quando nada mudou; `incremental`
  passa a `true` por padrão no plugin;
- variáveis do módulo zeram no reload → o estado de controle da sessão vai para `$.state`, com uma
  verificação de reload real.

## D-158 — Etapa 1 do plugin: os arquivos e os testes

**Data:** 2026-10-06 20:15.

**Pedido do usuário:** implementar o [plano do plugin](plan/mod-plan.md) em TDD, de uma vez, no que
não depende de uma sessão interativa, de um release publicado nem do Claude Code 2.1.287. Três
divergências do plano, decididas pelo mantenedor antes de começar:
- **Nome da constante:** a T1.3 citava `install::ONLINE_CONSENT`, que se chamava `CONSENT`.
  Renomeada para `ONLINE_CONSENT`, e passou a `pub`.
- **Texto do consentimento:** o texto do `install` dizia "export RIPWIRE_BROKER_JEV_API_KEY" e
  "built with `--features online`", errado como `description` de uma opção do plugin, que tem chave
  própria e binário do release. `ONLINE_CONSENT` e `MEMORY_CONSENT` agora guardam só o que é enviado
  ao Jev; a nota do `install` os compõe com o prefixo da flag e com `KEY_NOTE`, e sai byte a byte
  igual. O teste confere a igualdade só dessa parte comum.
- **Ordem T1.2 ↔ T2.2:** o resolvedor lê a versão do `scripts/checksums.txt`, que só nascia na T2.2.
  Ele nasce na T1.2 com a linha `v0.1.0`; a T2.2 acrescenta os hashes (quando houver release).

**Feito** (cada tarefa com vermelho, verde, mutação, docs e portões; evidência no §8 do plano):
- T0.2: as páginas da Anthropic relidas; sete divergências anotadas no plano. As que mudaram o
  trabalho: `title` é obrigatório em toda opção do `userConfig`; `claude plugin validate --strict`
  passa num diretório sem manifesto, então o vermelho da T1.1 é só o teste Rust; as páginas
  discordam sobre `CLAUDE_PROJECT_DIR` no ambiente do servidor stdio, e o resolvedor usa
  `${CLAUDE_PROJECT_DIR:-$PWD}`.
- T1.1 a T1.5: manifesto, resolvedor `scripts/broker`, `userConfig`, `hooks/hooks.json` em forma exec,
  `.mcp.json` com o servidor `broker`. Os modelos `settings.json` e `mcp.json` saíram.
- T1.8: `install claude-code` abre a saída com os dois comandos do plugin (`Plan.lead`).
- T1.9: README do plugin, README principal, `SKILL.md` com os dois nomes das tools, §25 do PRD.
- T2.2 e T2.3: `install-binary.sh` (SHA-256 antes de desempacotar; nada parcial; `--prune` só dentro
  de `bin/`) e o `check` do `SessionStart`, que não baixa nada.
- T3.1 (arquivo), T3.2, T3.3 (job): o marketplace `aquental` na raiz, os testes que travam a ordem do
  release, e o job `plugin` do CI com o Claude Code CLI fixado em 2.1.285.

**Pendente, e por quê:**
- T1.6, T1.7 e a instalação da T3.1: pedem uma sessão do Claude Code com `--plugin-dir` e uma
  instalação no escopo do usuário, que muda a configuração do mantenedor.
- T2.1 (`release.yml`) e os hashes reais em `checksums.txt`: pedem uma tag empurrada, que é
  autorização do mantenedor. Até lá, `install-binary.sh` diz que o release não tem asset e aponta o
  `cargo install`; o README do plugin diz isso.
- T3.3: se o `validate` roda no CI sem login só o primeiro PR diz.
- T3.4 (fechamento e medição do resolvedor) e toda a Etapa 2 (Claude Code 2.1.287).

**Testes:** 782 → 802 no build padrão e 809 → 829 com `online` ao fim da T3.3 (20 testes novos: 19 em `tests/plugin.rs`, 1 em `tests/cli.rs`) (o número de cada
tarefa está no §8 do plano). Dois testes antigos falharam uma vez cada sob carga e passaram em
seguida, isolados e sem as mudanças: `memory_controller::auth_failures_suspend_the_worker_until_reauthorized`
e `memory_retrieval::hashes_and_generation_are_revalidated_right_before_delivery` (`Err(Locked)`).
São intermitentes anteriores a este trabalho; ficam registrados para quem investigar.

## D-159 — Etapa 2 do plugin: o mod

**Data:** 2026-10-06 21:12.

**Pedido do usuário:** depois do merge da Etapa 1 (PR #75), registrar as pendências que só o
mantenedor pode fazer e seguir para a Etapa 2. O mantenedor disse que o Claude Code fora atualizado;
nesta máquina o `claude` do `PATH` continua 2.1.285 (`~/.local/share/claude/versions` não tem versão
mais nova). O próprio CLI diz como ligar os módulos nessa versão, `CLAUDE_CODE_ENABLE_FUNCTION_HOOKS=1`,
e com ela o kit de testes roda e um mod carrega numa sessão `claude -p --plugin-dir`. A Etapa 2 foi
feita assim, e a atualização ficou como pendência (P5).

**Pendências do mantenedor:** a seção §5a do [plano](plan/mod-plan.md) lista oito (P1 a P8): as
verificações numa sessão real da Etapa 1 (T1.6, T1.7, a instalação da T3.1), o primeiro release
(T2.1), atualizar o Claude Code, o que só uma sessão com o mod responde (T4.1 b, c, e, f), ver a faixa
(T5.5) e as medições (T3.4, T6.1).

**O que os tipos do 2.1.285 resolveram da T4.1** (o `claude-code/index.d.ts` que ele gera ao carregar
o plugin): `$.mcp.connect('broker')` devolve o nome que `$.mcp.call` aceita, então o mod não adivinha
`plugin:ripwire-broker:broker`; `$.env.set` vale para os processos que a sessão inicia depois, o que
sustenta o interruptor DM-5; o `context` do resultado de `tool.call` é lido pelo modelo como o de um
`PostToolUse`; o broker não declara output schema, então o envelope chega no bloco de texto, não em
`structuredContent`; as opções do `userConfig` chegam em `register(on, options)`.

**Feito**, em TDD com o kit de testes do Claude Code (45 testes em `integrations/claude-code/tests/`)
e mutação em cada tarefa:
- T4.0 a T4.3: o kit nos portões e no job `plugin` do CI; o `modules` e o interruptor.
- T5.1 a T5.3: os três momentos pelo servidor conectado, com as regras de `hook::plan`. O retrato de
  um Bash porta o `worktree::fingerprint` inteiro (`git status` mais data e tamanho de cada arquivo
  sujo), porque só o `git status` não vê um arquivo já sujo que o comando escreveu de novo; depois que
  o host manda `bashEditDiff` uma vez, o `git` não é mais chamado, como no `hook::run`.
- T5.4: a paridade. `hook::decide` devolve como dados o que `plan` decidiu; `tests/hooks.rs` roda sete
  cenários a partir dos fixtures reais e guarda o resultado em `integrations/claude-code/tests/parity.ts`,
  um golden que o mod tem de reproduzir.
- T5.5: a faixa acima do prompt e `/ripwire-status`, com os rótulos do `statusline` e os segmentos do
  servidor lidos dos mesmos arquivos.
- T5.6: README do plugin (o que o mod faz a mais e a menos, por que `incremental` vem ligada, e as
  linhas `hooks:`/`calls:` do `validate`), §25.2 e nota no §24 do PRD.

**Achados no caminho:**
- Um `$.prompt.submit` passa por todos os hooks menos o que chamou: o prompt do portão do `Stop`
  chegava ao `prompt.submit` do próprio mod e virava uma pergunta `context_for_task`. O mod reconhece
  o próprio prompt pela origem `{ kind: 'plugin', name: 'ripwire-broker' }` e, onde ela não vem
  carimbada (o kit), pelo texto que enviou.
- A mutação achou lacunas nos testes, todas fechadas antes do commit: o marcador colado a uma
  palavra; um arquivo sujo antes e limpo depois; as bordas da janela de 1 s, que o primeiro cenário
  de paridade não tocava; e seis pontos da faixa (a chave conferida no conteúdo, a borda da janela de
  5 s, o limite de 16 arquivos, o `inj` e o erro registrado em cada um dos três caminhos).

**Fora:** `não reenviados` na faixa (o mod não sabe o que o servidor deixou de reenviar); `hook-stats`
e `hook-log` só contam sessões dos hooks clássicos. T6.1 (medir) é a P8; T6.2 (o braço
`broker-plugin` do eval) segue proposta.

**Testes:** Rust 803 no build padrão e 830 com `online` (o teste de paridade em `tests/hooks.rs`); o
kit, 45. Portões em cada commit, com `claude plugin test` desde a T4.2.

## D-160 — Workflow de release

**Data:** 2026-10-06 22:21.

**Pedido do usuário:** "autorizo a tag v0.1.0, escreve o release.yml" (P4 do §5a do
[plano](plan/mod-plan.md), T2.1). O mantenedor disse também que o Claude Code está atualizado; nesta
máquina o `claude` do `PATH` ainda responde 2.1.285, então a P5 continua aberta.

**O que o `.github/workflows/release.yml` faz**, numa tag `v*`:
1. `gates`: chama o `rust.yml` (que ganhou `workflow_call`), com os mesmos jobs `default`, `online` e
   `plugin` de um PR.
2. `draft`: recusa a tag que não for `v` + a versão do `Cargo.toml` e cria o release como rascunho
   (`gh release create --draft --verify-tag --generate-notes`).
3. `build`: um job por alvo, os quatro que o `install-binary.sh` conhece. `aarch64-apple-darwin` e
   `x86_64-apple-darwin` no `macos-latest` (o segundo compilado de forma cruzada), `x86_64-unknown-linux-gnu`
   no `ubuntu-latest` e `aarch64-unknown-linux-gnu` no `ubuntu-24.04-arm`, todos nativos menos um.
   `cargo build --release --locked --features online --bins`; onde o runner executa o alvo,
   `ripwire-broker --version` tem de dizer a versão da tag. O tarball
   `ripwire-broker-<tag>-<alvo>.tar.gz` leva `ripwire-broker` e `ripwire-eval` na raiz, como o
   `install-binary.sh` espera, e sobe para o rascunho.
4. `publish`: baixa os quatro tarballs do rascunho, confere que são quatro, gera e sobe o
   `SHA256SUMS`, escreve no resumo do job as linhas do `checksums.txt` e tira o release do rascunho.

**Decisões.** Só `actions/checkout` (fixado por SHA, como no `rust.yml`) e o `gh` do runner: sem ações
de artefato, o rascunho do release é o lugar onde os jobs se encontram. Uma falha em qualquer alvo
deixa o rascunho sem publicar (`fail-fast`). A tag não precisa bater com o `plugin.json` nem com o
`checksums.txt`, porque a ordem de publicação do README do plugin fixa o plugin **depois** que o
release existe; para a `v0.1.0` os três já dizem `0.1.0`. Os binários de Linux vêm do Ubuntu 24.04 e
pedem glibc 2.39 ou mais nova (dito no README).

**Depois da tag:** os SHA-256 do `SHA256SUMS` publicado vão para o
`integrations/claude-code/scripts/checksums.txt` num PR; só então o `install-binary.sh` tem o que
baixar. Os builds não são reprodutíveis, então os hashes vêm dos assets publicados.

**Testes:** `tests/plugin.rs::the_release_workflow_publishes_what_install_binary_downloads` lê os
alvos do `install-binary.sh` e exige um build para cada um, o nome do asset, os dois binários, o
`--features online`, o `SHA256SUMS`, os portões antes e o rascunho até o fim; cinco mutantes
derrubados. `actionlint` sem achados nos dois workflows.

**Publicado (2026-10-06):** com o `release.yml` no `master` (PR #77), a tag `v0.1.0` em `ccd5a2e`
rodou o Release (run 37558534044): portões, rascunho, os quatro builds e o `publish`, todos verdes;
<https://github.com/aquental/ripwire-broker/releases/tag/v0.1.0>. O `checksums.txt` passa a fixar os
quatro SHA-256 do `SHA256SUMS` publicado. Conferido nesta máquina: `shasum -a 256 -c` dos quatro; o
`install-binary.sh` real (rede, sem `--from`) instalou o de `aarch64-apple-darwin`, que responde
`ripwire-broker 0.1.0`; os outros três têm a arquitetura do alvo (`file`), e o de `x86_64-apple-darwin`
não rodou só porque esta máquina não tem Rosetta. O build de `x86_64-unknown-linux-gnu` passa a usar
`ubuntu-24.04` fixo, e não `ubuntu-latest`, que vira Ubuntu 26 em 2026-10-19 (aviso do próprio run) e
subiria em silêncio a glibc mínima que o README promete.

## D-161 — Claude Code 2.1.292, sem a variável dos mods

**Data:** 2026-10-06 23:10.

**Pedido do usuário:** "P5: qual a versão deve ser instalada?", e depois `claude install 2.1.292`.

**Por que o `claude update` não saía do 2.1.285:** o canal `stable` do npm (`dist-tags`) apontava
para o 2.1.285, e o `latest` para o 2.1.292. O instalador nativo segue o `stable` por padrão, então
para ele não havia atualização. `claude install 2.1.292` instala a versão; `"autoUpdatesChannel":
"latest"` no `settings.json` mantém o canal. Nesta máquina, o lançador `~/.local/bin/claude`
continuou apontando para o 2.1.285 enquanto a sessão antiga rodava; os portões passam a chamar o
binário do 2.1.292 pelo caminho da versão.

**O que mudou no comportamento:** sem `CLAUDE_CODE_ENABLE_FUNCTION_HOOKS`, o 2.1.292 roda o kit (45
testes), passa os dois `validate --strict` e carrega um mod numa sessão `claude -p --plugin-dir` (o
comando `/rwprobe` da sonda da T4.0 responde). O 2.1.285, que em 2026-10-06 recusava ("hooks modules
are not turned on in this build yet"), agora também carrega: o early access parece ter sido ligado do
lado do servidor. A variável sai dos portões (§1 do plano), do job `plugin` do CI, do README do
plugin, do §25 do PRD e do `handoff.md`; o job `plugin` passa a instalar o 2.1.292. As menções ao
2.1.285 que descrevem o que foi observado nele (fixtures, D-128, D-131) ficam.

**Pendências:** a P5 está feita. A P6 e a P7 devem ser feitas no 2.1.292.

## D-162 — Trabalho futuro: o braço `broker-plugin` do eval

**Data:** 2026-10-07 01:20.

**Pedido do usuário:** "anota a T6.2 como trabalho futuro no changelog" (T6.2 do
[plano](plan/mod-plan.md)).

**A proposta.** Um braço `broker-plugin` em `src/eval/arm.rs` que rode o Claude Code com
`--plugin-dir integrations/claude-code`, em vez de `--mcp-config` com o `.mcp.json` e os hooks do
`install`, para medir o broker como o usuário do plugin o recebe: o servidor pelo resolvedor
`scripts/broker` e, com mods, os três momentos pelo `hooks/register.ts`.

**O que ele exigiria do `arm.rs`.** O braço declara um servidor pelo nome que as tools carregam
(`mcp__NAME__tool`, `arm.rs:71`) e recusa a sessão em que aparece um servidor que não declarou
(`arm.rs:143-160`). Com o plugin, o mesmo servidor tem dois nomes: `plugin:ripwire-broker:broker` na
lista de servidores da sessão, e `plugin_ripwire-broker_broker` no prefixo das tools
(`mcp__plugin_ripwire-broker_broker__context_for_task`, que o `split("__")` da linha 151 corta aí).
Os dois seriam lidos como estrangeiros, e o braço seria recusado pelo próprio servidor. O braço
precisaria declarar os dois nomes, ou o eval normalizar `plugin:P:S` para `plugin_P_S` antes de
comparar. Além disso: os hooks do plugin e os do braço `broker` não podem rodar juntos (o
interruptor `RIPWIRE_BROKER_MOD_ACTIVE` vale só para o mod), e o braço teria de instalar o binário
fixado ou apontar a opção `binary` para o build em teste.

**Por que esperar.** O plugin roda o mesmo binário e as mesmas tools que o braço `broker`; o que ele
muda é a entrega (o resolvedor e o mod), e o que essa entrega custa está nas medições da P8 (T3.4 e
T6.1), que ainda não existem. Sem elas não há pergunta para o braço responder. A decisão volta
depois da P8, ou se o eval passar a medir latência por evento.

**Nada muda no código.** A T6.2 sai do plano como decidida: proposta, não feita.

## D-163 — `hooks sem sessão` quando falta o `session_id`

**Data:** 2026-10-09 16:30.

**Pedido do usuário:** "mostra \"sem sessão\" quando não vier session_id".

**Por quê:** o retrato da barra é achado por `(host, session_id, raiz)` (`statusline_state::path`).
Sem `session_id` nenhum arquivo pode ser nomeado, e a barra dizia `hooks sem dados`, o mesmo texto de
uma sessão cujos hooks ainda não gravaram. Ao testar o comando da barra à mão com um JSON sem
`session_id`, o `hooks sem dados` levou a investigar hooks que estavam funcionando.

**O que muda:** sem retrato, `hooks_segments` mostra `hooks sem sessão` quando a entrada não traz
`session_id`, e `hooks sem dados` quando traz. Mesma prioridade (`Keep::Soft`) e sem cor, como o
`sem dados` (D-124). O Claude Code sempre manda `session_id`, então na barra real o texto novo só
aparece com uma entrada fora do contrato; a nota do `install` sobre `hooks sem dados` continua certa.

**Testes:** `a_missing_session_id_is_told_apart_from_a_missing_snapshot` (novo); as expectativas de
`hooks sem dados` com entrada sem `session_id` passam a `hooks sem sessão` em `tests/statusline.rs`.

## D-164 — `--memory-debug-log`: a memória acompanhada ao vivo

**Data:** 2026-10-09 18:00.

**Pedido do usuário:** "É possível adicionar um parametro novo (--memory-debug-log) que gera um
arquivo local com tudo o que está acontecendo para que um outro processo rode um `tail -f`", e
depois "sim, implemente com esse desenho".

**O que faltava:** acompanhar uma observação do começo ao fim. Havia contagens (`memory status`, o
resource de status), uma linha no stderr quando uma etapa passa a falhar e o `jev.log` (D-155), que
só mostra as conversas com o Jev. A coleta acontece nos hooks, processos curtos que não fazem HTTP;
o enriquecimento e a leitura, no `serve`; o `drain` e os comandos, em processos próprios.

**O desenho:**
- **Um arquivo por workspace, escrito por todos os processos:** `debug.log` no diretório do store,
  0600, aberto com `O_NOFOLLOW` e `O_APPEND`; cada linha numa única escrita, então linhas de
  processos diferentes não se misturam. O log fica no `Store`, que todos os processos já abrem
  (`Store::with_debug_log`); o `Publisher` recebe o mesmo pelo `MemoryConfig::debug`.
- **Uma linha por evento:** hora UTC, `processo#pid` (`serve`, `hook`, `drain`, `cli`), etapa
  alinhada e detalhes `chave=valor`. Etapas: `collect`, `spool`, `ingest`, `enrich`, `consolidate`,
  `read`, `retention`, `forget`, `retry`, `resume`, `drain` e `worker` (o que o worker já diz no
  stderr). Um ciclo sem nada a fazer não escreve.
- **O que entra:** ids (12 primeiros caracteres), contagens, motivos de recusa e de parada,
  probabilidades agregadas, durações. **O que não entra:** o texto de uma memória, o corpo de um
  arquivo, o prompt e a tarefa, que aparece como `task#` e 8 dígitos hex do SHA-256, mais o
  tamanho: o README promete que a tarefa nunca vai para o disco, e o log não quebra isso. O payload
  inteiro continua sendo do `jev.log` (`--log`), que é outra escolha.
- **Rotação:** passando de 10 MiB, o arquivo vira `debug.log.1` e outro começa; um escritor que
  acha o caminho apontando para outro inode reabre. `tail -F` segue a troca. Dois processos que
  cruzam o limite no mesmo instante podem pôr de lado um arquivo cada, e o segundo substitui o
  `debug.log.1` do primeiro: aceito num log de depuração.
- **Onde se liga:** `serve --memory --memory-debug-log` (sem `--memory` é erro de uso, como os
  outros `--memory-*`), `hook … --memory --memory-debug-log`, `install … --memory
  --memory-debug-log` (escreve a flag no servidor e nos hooks e mostra o caminho) e os comandos
  `memory` que mudam o store (`add`, `forget`, `drain`, `retry`, `resume`; o `status` não). Só por
  argumento: a configuração não usa variáveis de ambiente (D-022).
- **Falhas:** o `serve`, o `drain` e os comandos param se o arquivo não abre (pediram o log); o
  hook segue sem ele, porque um hook nunca falha o host. Uma escrita que falha é ignorada.

**Outras mudanças:** o `utc()` do `jev.log` saiu de `online/log.rs` (só com a feature `online`)
para `memory/time.rs`, que compila no build padrão; o `jev.log` passa a usá-lo de lá.
`Refusal::as_str` dá a categoria de uma recusa do store para as linhas.

**Testes:** `tests/memory_debug.rs` (formato, permissões e link recusado, caracteres de controle,
dois escritores sem mistura, rotação seguida por quem tinha o arquivo antigo sem sobrescrever o
`debug.log.1`, o `Store` dizendo o que fez por id e não por conteúdo, nenhum arquivo sem a flag);
em `tests/cli.rs`, as flags em cada comando, `memory add`, o hook e o `install`; em
`tests/memory_retrieval.rs`, a leitura sem o texto da tarefa; em `tests/memory_controller.rs`, o
enriquecimento e o `serve`. Dez mutações (cada ponto de log, a rotação, a detecção do arquivo
trocado, a troca de caracteres de controle, a flag do `install`) são pegas.

**Nota de método:** a primeira rodada de mutações deu "sobreviveu" para todas, falso: no zsh, o
`$t` sem aspas chegou ao cargo como um argumento só e nenhum teste rodou, a mesma armadilha do
D-140 que o handoff registra. Com `${=t}` e conferindo `panicked` no log, nove das dez foram pegas;
a que sobrou (a detecção do arquivo trocado) passava porque, no cenário do teste, o arquivo antigo
também estava cheio, e o teste foi refeito para deixar o novo com pouco conteúdo.

## D-165 — A leitura de memória em menos idas e voltas

**Data:** 2026-10-09 19:00.

**Pedido do usuário:** depois de ver uma leitura real voltar vazia com `stop=deadline`, "verifique
se vale reduzir as perguntas por leitura, ou o número de candidatas, para caber no prazo", e então
"sim, implemente as duas mudanças".

**O que se viu:** com o Jev real, `context_for_task` com `--memory` parava em `deadline` com 3
requests e nada entregue, mesmo com a memória certa entre as candidatas. O `jev.log` mostrou o
caminho: o routing respondeu em 364 ms, o scoring em 246 ms e rejeitou as candidatas (relevância
0,54 contra o limite 0,60), e a request de stopping, perguntando se uma evidência **vazia** bastava,
estourou o prazo. O recurso local do D-156 não entrou, como desenhado: o Jev já tinha decidido.

**A medição:** nas 217 chamadas com HTTP 200 do `jev.log`, a latência não depende do número de
perguntas nem do tamanho da request: p50 293 ms com 1–6 perguntas, 284 ms com 12–16, 281 ms com
17–20; correlação r = −0,06. O que custa é cada ida e volta, ~290 ms. Com ~800 ms úteis, duas
requests cabem (p95 ~760 ms) e três não (p50 ~870 ms). Cortar perguntas ou candidatas não ganha
tempo e tira informação do Jev; juntar perguntas numa request não custa tempo.

**O que muda:**
- **Routing com o primeiro scoring:** `Run::route_and_score` manda as 6 perguntas de routing e as
  de scoring das âncoras numa request só, sobre o estado do scoring (`query`, `evidence` vazia,
  `candidates`). O routing só usa a `query`, que está no estado, e o seu resultado só é usado
  depois, na expansão. Uma request a menos em toda leitura.
- **Sem stopping sem evidência:** se nada passou no scoring nem na expansão, a leitura termina em
  `stop_reason: empty` sem perguntar. Antes, a pergunta ia com a evidência vazia, gastava uma
  request e, no caso visto, estourava o prazo, e o `stop_reason` dizia `deadline` quando o resultado
  já estava decidido.
- **Uma request basta para ler:** com `--memory-read-request-limit 1`, a request única roteia e
  pontua e entrega o que o Jev validou (`stop: request_limit`). Revê o D-150, que exigia duas
  porque o routing gastava a primeira. Com 0, nada muda (`degraded`, nada enviado).

**Risco aceito:** o Jev responde as perguntas de routing vendo também as candidatas. O routing só
escolhe visões e profundidade da expansão; o scoring não depende dele. Medido depois num A/B da
leitura ([abaixo](#medição-da-seleção-ab-da-leitura)): a seleção não mudou. O efeito na tarefa do
agente continua para os braços do eval (`broker-memory`, T5.3), que não rodaram.

**Medido depois, com o Jev real e o mesmo store:**

| Tarefa | Antes | Depois |
|---|---|---|
| "como o CI exige a branch em dia em handoff.md" | 3 requests, 802 ms, `deadline` | 1 request, 332 ms, `empty` |
| "o que fazer quando o PR não está em dia com o master em handoff.md" | — | 2 requests, 560 ms, a nota entregue (`jev_scored`) |
| "update README.md status line section" | 3 requests, 802 ms, `deadline` | 1 request, 290 ms, `empty` |

**Testes:** em `tests/memory_retrieval.rs`, dois novos
(`routing_travels_with_the_anchor_scoring_in_one_request`,
`with_nothing_validated_the_read_ends_without_asking_to_stop`) e as contagens revistas
(`question_limit`, `the_deadline_cuts_the_requests`, o recurso local com scoring mudo,
`the_last_request_is_reserved_for_stopping`, `a_single_request_routes_scores_and_delivers`); em
`tests/broker.rs`, a cota de leituras seguidas e o limite compartilhado com a descoberta, que passa a
usar 1 request para continuar exercitando o teto. Três mutações (sem o atalho do `empty`, o routing
sem as respostas certas, a guarda antiga de duas requests) são pegas.

### Medição da seleção: A/B da leitura

**Data:** 2026-10-09 21:30.

**Pedido do usuário:** "medir no eval o efeito na qualidade da seleção (T5.3)". A T5.3 não roda nesta
máquina: o corpus do A/B (32 tarefas, dois repositórios privados) fica noutra máquina e não tem
sequências; aqui só há o corpus de diagnóstico do D-121 (8 tarefas, sem sequências); e a rodada
paga sessões reais do agente. Escolhido no lugar: um A/B da leitura, que mede o risco aceito acima
sem sessões de agente.

**Como:**
- **Store sintético** num workspace temporário: 20 notas explícitas (`memory add`, sem
  `references`, para nenhuma ficar velha), em inglês, sobre assuntos de um projeto, com palavras
  em comum de propósito (deploy, CI, retries, tokens, tenant, worker) para cada tarefa ter
  distratoras. Enriquecidas uma vez (`memory drain`: 20 jobs e uma rodada de consolidação); o
  enriquecimento é o mesmo código nos dois binários.
- **22 tarefas rotuladas** escritas para o teste: 18 com uma nota esperada, 4 sem resposta (falso
  positivo).
- **Dois binários**, ambos release com `online`: o `master` antes do #87 (`1d270a4`) e o D-165
  (`ab958b3`). Um servidor de cada vivo ao mesmo tempo, sobre o mesmo store; para cada tarefa os
  dois leem em ordem sorteada (semente fixa), uma leitura por vez, depois de uma leitura de
  aquecimento cada. Três repetições: 132 leituras contra o Jev real.

**Resultado:**

| | antes do #87 | D-165 |
|---|---|---|
| nota esperada entregue | 54/54 | 54/54 |
| precisão (entregues que eram a esperada) | 54/56 (96%) | 54/58 (93%) |
| algo entregue numa tarefa sem resposta | 0/12 | 0/12 |
| mesmo conjunto entregue pelos dois | — | 65/66 |
| leituras paradas em `deadline` | 25/66 | 3/66 |
| requests por leitura (média) | 3,06 | 1,88 |
| latência p50 / p95 (medida no cliente) | 782 / 805 ms | 524 / 801 ms |

**Leitura:**
- **A seleção não mudou.** As memórias a mais, e a única discordância, vieram todas do recurso local
  do D-156: o Jev não respondeu a tempo e as âncoras saíram sem pontuação (`degraded`), distratoras
  incluídas, duas vezes no D-165 e uma antes. O que o Jev pontuou foi o mesmo conjunto nos dois.
- **O ganho é de tempo:** −258 ms na mediana e oito vezes menos leituras cortadas pelo prazo. O p95
  continua no prazo, que é quem o limita.
- **Um custo novo, ainda sem tamanho:** com routing e scoring numa request, uma resposta lenta leva
  a leitura inteira ao recurso local; antes, o routing podia responder e o scoring cair sozinho.
  Duas leituras contra uma é amostra pequena demais para dizer se é tendência.
- As três leituras lentas foram todas na primeira repetição, provavelmente com o Jev ainda frio. A
  maior, 1.278 ms, é do cliente e inclui o resto do `context_for_task`, não só a memória.

**Limites:** mede a seleção da memória, não o efeito na tarefa do agente (isso é a T5.3, que
continua pendente). Store pequeno e sintético, só notas explícitas, uma nota esperada por tarefa,
tarefas escritas por quem fez a mudança. O script e os dados ficaram fora do repositório, no
scratchpad da sessão.

## D-166 — `--jev-provider cloudflare`

**Data:** 2026-10-09 22:30.

**Pedido do usuário:** `spec/prompt/xtd/jev-provider-cloudflare.md`: apontar o broker para o Clef e o
Clef-flash da Cloudflare (publicados em 01/10/2026), que implementam o protocolo `systemone`, "sem
tocar no builder de pedidos nem no parser de respostas", com TDD. Plano em
`spec/plan/xtd/plan-jev-provider-cloudflare.md`. Durante a implementação: "limite MAX_QUESTIONS a 64
quando o --jev-provider for cloudflare".

**O que a doc da Cloudflare diz, contra o que o pedido trazia** (verificado em 2026-10-09 na
página dos modelos, na de preços e no guia REST do Workers AI):

| Ponto | Pedido | Doc |
|---|---|---|
| Preço do clef-flash | 0,09 $/Mtok | 0,038 $/Mtok de entrada; saída não cobrada |
| Contexto do clef-flash | 65.536 tokens | 24.576 na página do modelo, 64K no changelog; vale o menor |
| Como recusa | "erro 5006" | status 4xx (422 observado) com `{"success":false,"errors":[...]}` no corpo |
| `model` | `clef` ou `clef-flash` | o mesmo, e tem que bater com o da URL |
| Perguntas por pedido | não dizia | 1 a 64 |

Endpoint, token (Workers AI Read+Edit), envelope e `usage` dentro de `result` conferem. O
Content-Type da resposta não está documentado, e o cliente exige `application/json`: só uma
chamada real prova.

**Decisões:**

1. **`JevProvider`** (`src/online/mod.rs`, fora da feature `online` porque a CLI compila sem
   ela): `TypeSafe` (padrão) ou `Cloudflare`. Dá o nome, o host, o modelo padrão, o teto de
   perguntas e a URL. `endpoint()` valida o que entra na URL e devolve o erro que nomeia a opção
   a corrigir; a CLI só repassa. Uma validação, um lugar.
2. **Nenhuma URL vem da configuração, como antes.** `JevClient::new` fica com a assinatura que o
   teste `the_production_client_cannot_be_pointed_anywhere...` fixa por tipo. O construtor novo,
   `for_provider`, recebe o enum e o account id, nunca uma URL, e tem o seu teste igual. O account
   id só aceita letras e dígitos (até 64): `a/b`, `..`, `a@host` são recusados antes de virar path.
   O plano previa mudar a assinatura de `new`; isso apagaria a garantia.
3. **O envelope é aberto no cliente** (`unwrap_envelope`, em `JevClient::post`), então descoberta e
   memória herdam. TypeSafe: identidade. Cloudflare: `success: true` com `result` entrega o
   `result`; `success: false` vira `InvalidResponse::Refused` com os `errors` sanitizados, sem a
   chave, em até 256 bytes; uma raiz sem envelope segue inteira (o binding de Worker responde
   assim). `parse_answers` e `parse_decisions` não mudaram.
4. **O `result` segue byte a byte** (`serde_json::value::RawValue`, feature `raw_value`, sem
   dependência nova). O plano dizia "re-serializado"; passar por `Value` colapsaria chaves
   repetidas e o parser deixaria de ver `DuplicateQuestion`. Há um teste para isso.
5. **`InvalidResponse::Refused(String)`** tirou o `Copy` do enum. Nenhum dos 29 usos dependia
   dele. É a única mudança em `response.rs`, e é no tipo, não nos parsers. A categoria continua
   `invalid_response`; só o `doctor` mostra o texto, a quem rodou o probe.
6. **O 4xx real não passa pelo desembrulho.** O status decide a categoria (`rejected`) antes de
   o corpo ser lido, como para a TypeSafe, e os `errors` ficam no `jev.log`. Teste de
   caracterização. O ramo `200 + success:false` que o pedido descreve fica como defesa.
7. **Modelo:** o padrão com Cloudflare é `clef-flash`; `jev-1.13.0` lá é 5006 certo. `--jev-model`
   com Cloudflare só aceita `clef` ou `clef-flash`, e a recusa é de uso, antes de qualquer pedido.
8. **64 perguntas por pedido com Cloudflare** (decisão do usuário). `batches_within` fecha o
   lote no teto que recebe; `batches` continua em 128 e o seu teste não mudou. O coordenador usa
   `OnlineConfig.max_questions`, que `with_provider` preenche junto com o nome e o host. Com os
   padrões (16 candidatos + 32 vizinhos) um pedido nunca passava de 48; o teto protege quem sobe
   `--jev-max-candidates` e `--jev-lookahead-max` num diretório de arquivos pequenos. Os arquivos
   perguntados são os mesmos, em mais pedidos. **Toca `request.rs`**, que o pedido mandava não
   mudar: a forma do pedido e `build` são os de antes; mudou só onde o lote fecha, a pedido.
9. **Account id no log: redigido.** Não é credencial (sozinho não dá acesso, e a Cloudflare o
   mostra nas URLs do painel), mas identifica o tenant, é estável, e o `jev.log` existe para ser
   lido e colado numa issue. O cliente o trata como um segundo segredo do bloco inteiro: a URL sai
   `accounts/[redacted]/` e um eco do id numa resposta também é trocado. O plano redigia só a
   linha do `POST`; uma mensagem de erro que ecoa a URL vazaria por ali. No status vai só o host.
10. **Credencial:** a mesma `RIPWIRE_BROKER_JEV_API_KEY`. A ajuda, a mensagem de chave ausente
    (a que o `doctor --jev-probe` mostra) e a nota do `install` dizem "chave TypeSafe ou token
    Cloudflare, conforme --jev-provider".
11. **`doctor --jev-probe`, `memory drain --online` e `install`** levam `--jev-provider` e
    `--jev-account-id`, validados pela mesma função. O `install` grava as duas flags no
    `.mcp.json` e no TOML do Codex só quando o provider é Cloudflare: a configuração de quem usa
    TypeSafe é a de sempre, byte a byte.
12. **`endpoint_host`** saía fixo em `api.typesafe.ai` e ninguém o sobrescrevia. Com dois hosts
    isso mentiria no status e juntaria os dois providers na mesma chave de cache.

**Testes** (cada um visto falhar pelo motivo esperado antes do código):

- `tests/online_protocol.rs`: o envelope aberto na descoberta e na memória (falhava com
  `Malformed`); a recusa com os `errors` e sem a chave (falhava com `Malformed` com a variante já
  criada, o que prova que a asserção mede o desembrulho); raiz sem envelope; pergunta respondida
  duas vezes dentro do envelope; a TypeSafe não abre envelopes; o 4xx com os erros no log; o path
  `/client/v4/accounts/<id>/ai/run/@cf/cloudflare/<model>`; o construtor sem URL; o account id fora
  do log; e o log da TypeSafe comparado byte a byte com o formato de antes.
- `tests/online_units.rs`: as duas URLs exatas; o que uma URL não pode carregar; nome, host e
  modelo padrão; o teto por provider; `batches_within`; `with_provider`.
- `tests/online.rs`: com 100 arquivos pequenos, um pedido leva 100 perguntas sem o teto (o
  controle) e no máximo 64 com ele, perguntando sobre os mesmos arquivos.
- `tests/cli.rs`: provider sem account, account sem provider, account com `/`, modelo de Jev com
  Cloudflare, os quatro comandos, os snippets do `install`, os textos de ajuda e de chave ausente.
- `tests/mcp_surface.rs`: o status de um servidor Cloudflare, com o provider e o host e sem o
  account id (falhava com `api.typesafe.ai` sem a linha do host).

**Medido contra a Cloudflare real** (2026-10-09, só conteúdo sintético):

- **O transporte funciona.** HTTP 200, `Content-Type: application/json` (a dúvida que a doc
  deixava), envelope `{errors, messages, result, success}` e `result` com `{answers, model, usage}`,
  como os testes de loopback supunham.
- **`doctor --jev-probe`** com `clef-flash`: `ok`, 1 pergunta sintética em 1.434 ms na primeira
  chamada (p=0,94); 786 ms numa segunda. O pedido do probe tem 458 bytes e a Cloudflare conta
  224 tokens de entrada e 0 de saída: 0,0000085 $ por probe com `clef-flash` (0,038 $/Mtok) e
  0,000054 $ com `clef` (0,24 $/Mtok).
- **`online_live`** com `RIPWIRE_BROKER_LIVE_PROVIDER=cloudflare`:

  | Teste | `clef-flash` | `clef` |
  |---|---|---|
  | Descoberta num repositório sintético | `complete`, 2 requests, 2.243 ms | não rodado |
  | Um `choice` da memória | `after` com 0,95, 617 ms | não rodado |
  | Admissão do corpus (`auth.py`, o teste dele, um CSV alheio) | 0,90 / **0,05** / 0,01: reprova | 0,98 / 0,73 / 0,01: passa |
  | Seleção do corpus (`validate_token`, outro bloco) | 0,93 / 0,10 | 0,97 / 0,64 |

  Os números se repetiram iguais em duas rodadas de cada modelo.
- **O achado:** o `clef-flash` rejeita `tests/test_auth.py` (0,05 contra o limiar de 0,25), que o
  Jev e o `clef` admitem. Não é defeito de transporte: é o modelo menor julgando diferente com os
  limiares calibrados para o Jev. O teste `a_real_provider_classifies_the_synthetic_corpus`
  reprova com o padrão `clef-flash` e não foi afrouxado. É um corpus de três arquivos, pouco
  para recalibrar limiar; basta para pôr em dúvida a decisão 7 (o padrão `clef-flash`).

**Decidido pelo mantenedor (2026-10-09, depois das medições):** o modelo padrão com Cloudflare
continua `clef-flash`. `clef` se comporta como o Jev no corpus e custa 6,3 vezes o `clef-flash`;
quem o quiser passa `--jev-model clef`. Consequência aceita: com o padrão, o teste ao vivo
`a_real_provider_classifies_the_synthetic_corpus` reprova na Cloudflare (roda-se com
`RIPWIRE_BROKER_LIVE_MODEL=clef`), e ele não foi afrouxado. O provider em uso segue o Jev.

**Em aberto:** os limiares por provider, que ficam fora deste diff. Fora de escopo, como no
pedido: `images`, Clef local, e os padrões de `--jev-deadline-ms` e `--jev-max-candidates`.

## D-167 — Código sem uso, mutex no `Drop`, diagrama

**Data:** 2026-10-10 00:15.

**Pedido do usuário**, sobre a lista de pendências do [`handoff.md`](../handoff.md): a Cloudflare
não será o provider; auditar o código e remover o que não é usado; atacar o `unwrap` de mutex no
`Drop`; rever o `sha2`; pôr a Cloudflare no diagrama.

### Código sem uso

**Método.** Numa biblioteca, o compilador não acusa item `pub` sem uso. Numa cópia descartável do
`src/`, todo `pub` virou `pub(crate)` e os dois binários viraram módulos da biblioteca; aí o
`dead_code` lista o que nenhum binário alcança. Rodado com e sem a feature `online`: 32 itens.

**Removidos** (nenhum binário alcança, e os testes que os usavam só testavam o próprio item):

| Item | O que foi com ele |
|---|---|
| `statusline::segments` | nada; ninguém chamava |
| o reexport `online::OnlineTotals` | nada |
| `JevClient::new` e `jev::ENDPOINT` | o teste que fixava a assinatura; o de `for_provider`, que fixa a mesma garantia (nenhuma URL vem da configuração) para os dois providers, ficou |
| `identity::Symbol` e `symbol_entity` | dois testes; a parte sobre `file_entity` virou `a_file_entity_belongs_to_its_workspace`. Nada em produção cria entidade de símbolo |
| `prompts::state_fields` | um bloco de asserções |
| `Worker::reauthorize` | o fim de um teste; em produção só um processo novo retoma, e o comentário agora diz isso |
| `Worker::metrics` | os testes usam `metrics_handle`, que a produção já usava |
| `Runtime::config` e o campo `config` | uma asserção |
| `Store::retry_failed` | os testes usam `retry_all_failed`, o do `memory retry` |
| `consolidate::MAX_QUESTIONS` e `PER_PAIR` | uma asserção; o teste continua contando as 20 perguntas enviadas |
| `Sequence::resume`, `Sequence::stamp`, `time::elapsed_ms` | os testes montam o `Stamp` como a produção, com `advance`; a propriedade retoma a sequência pelo formato gravado |
| `Calls::exploratory` | uma asserção; `RunRecord::exploratory` é o que o relatório usa |

**Ficam, com o motivo** (os 20 que a análise ainda acusa):

- **costuras de teste**, por onde os testes exercitam código de produção: `JevClient::loopback*`
  e `endpoint`, `JevProvider::loopback`, `Broker::inspect_semantic_cache` e
  `OnlineEngine::inspect_cache` com `SemanticCache::dump` e `FifoMap::iter` (CA-ONLINE-13),
  `wait_background` (dois), `hook::decide`, `statusline::render`, `retrieve::read` com o
  `Local::Inline`, `request::batches`, `Store::publish` e `ingest_crashing_at`,
  `Runtime::workspace_id`, `Report::incomplete`;
- **`is_empty`** em `SemanticCache` e `SessionMemory`: o clippy o exige ao lado de um `len` público;
- **`Role::{Test, Config, Risk}`**: reservados no schema v1 (PRD §10.1). Tirá-los muda o contrato
  publicado; é decisão do mantenedor;
- **`queue::Outcome::Failed`**: só os testes o constroem, mas o store o trata; é um estado da
  máquina de jobs, não um item solto.

As simplificações maiores do D-143 (`read_with`, `commit_*`, batches, `admit`/`admit_note`) não
entraram: são refatoração, não remoção.

### `unwrap` de mutex no `Drop`

`Unfinished::drop` roda enquanto um pânico desenrola a pilha, e um segundo pânico ali aborta o
servidor. Os três locks desse caminho (`metrics`, `spans`, `stages`) agora recuperam o lock
envenenado com `unwrap_or_else(|e| e.into_inner())`, o idioma que `server_status.rs`, `log.rs` e
`debug.rs` já usavam. **Sem teste novo:** nenhuma costura pública envenena esses locks (o motivo
do D-148 para não fazer); a mudança segue por pedido do mantenedor, e a troca de volta para
`unwrap` não é pega por nenhum teste.

### `sha2`

Revisto, sem mudança. O `rust-mcp-sdk` publicado mais novo ainda é o 2.0.0, o pinado, e ele traz o
`sha2` 0.10.9; o 0.11.0 existe, e subir o nosso sozinho só duplicaria a crate (D-114). A linha do
`dependabot.yml` fica.

### Diagrama

`spec/diagrams/`: o nó do provider virou `Jev client` (`src/online/jev.rs`, `JevProvider` em
`mod.rs`), com dois destinos de rede: `TypeSafe Jev`, o padrão, e `Cloudflare Clef`
(`--jev-provider`). O coordenador do `--online` e o worker da memória perguntam ao cliente, e só
ele fala HTTPS. Entregue pelo `deliver` do archify (9 de 9 checagens, evidência conferida no
commit `872d842`).

### Cloudflare

Decisão do mantenedor: a Cloudflare não será o provider; o Jev é. Limiares por provider saem da
lista de pendências.

**Testes:** 834 → 833 no build padrão, 872 → 870 com `online`; clippy e fmt limpos nas duas.

## D-168 — S3.15: cache persistente de notas

**Data:** 2026-10-10 01:30.

**Pedido do usuário:** "Implemente o S3.15 agora", depois de ver a medição do §21.3; e rodar os
passos 1 a 3 do roteiro da T3.11.

### A medição que decidiu

`hook-stats` nesta máquina: 17 sessões, 852 eventos, 85,2% de acerto dentro da sessão e **44,6% de
repetição entre sessões** (160 de 359 fingerprints). A regra proposta no
[plano](plan/plano-ab-e-session-hits.md) põe o S3.15 no plano a partir de 30%, depois de 20
sessões. O mantenedor decidiu com 17.

### O que mudou

[Plano](plan/xtd/plan-s3-15-cache-de-notas.md). `--summarizer-cache`, só com `--summarizer-cmd`, no
`serve`:

- as notas vão também para `<state-dir>/notes/<sha256 da raiz>.json`, um arquivo por workspace,
  escrito inteiro a cada nota gerada por `write_private` (0600, diretório 0700, temporário e
  rename), fora da thread assíncrona e depois de acordar quem esperava a nota;
- um `serve` novo no mesmo workspace parte delas: a nota volta com `cached: true` e conta em
  `cache_hits`, e o modelo não roda;
- a chave não mudou, então evidência, prompt ou modelo diferente dão outra nota;
- o arquivo é dado não confiável: aberto uma vez sem seguir link e sem bloquear, só arquivo
  regular até 2 MiB, chaves só em hex de 64, todo texto de novo pelo `sanitize`, no máximo
  `MAX_CACHED_NOTES`. Ilegível, corrompido ou de outra versão vale como vazio;
- o status ganha `summarizer.persistent: true`, sem o caminho.

**Escolhas que o pedido deixava em aberto:**

1. **Opt-in.** Grava em disco texto de um modelo sobre o código; quem não pede não ganha um
   arquivo novo. É a decisão a rever se o uso mostrar que todo mundo liga.
2. **Dois servidores no mesmo workspace: o último a escrever vence.** Sem lock entre processos nem
   merge; dentro de um processo as escritas são em fila, cada uma com o estado do momento, para o
   arquivo nunca voltar a um estado mais velho (a primeira versão escrevia o retrato tirado na hora
   da nota, e duas escritas fora de ordem perdiam uma nota: o teste pegou).
3. **Os hooks ficam de fora.** Um hook não roda modelo, e o S3.17 saiu no D-046.
4. **Sem comando para apagar:** é um arquivo, e o README diz qual.

### Testes

Vermelhos antes: `the_note_cache_survives_a_restart_and_ignores_corrupt_files`,
`the_cache_file_is_private_and_belongs_to_one_workspace`,
`a_tampered_cache_file_is_sanitized_capped_and_never_read_through_a_link`,
`the_status_says_when_the_note_cache_is_persistent` (`tests/notes.rs`),
`serve_takes_summarizer_cache_only_with_a_summarizer` (`tests/cli.rs`) e
`the_server_keeps_notes_across_restarts_only_with_summarizer_cache` (`tests/mcp_surface.rs`, pelo
binário, com o controle sem a flag). `without_a_cache_dir_nothing_is_written` é a guarda do padrão.

**Mutações**, todas derrubadas: sem `O_NOFOLLOW`; sem `sanitize` na leitura; sem a checagem da
chave; sem a checagem da versão (sobreviveu ao primeiro teste, que usava um arquivo de outra
versão sem notas; agora usa o arquivo honesto com a versão trocada); um arquivo só para todos os
workspaces; a flag ignorada no `main`; nunca escrever.

**Nota de método:** um `Broker` gera uma nota por chamada (uma geração por vez, as outras ficam
`note_pending`). Os testes pedem até todo módulo ter a sua antes de comparar dois processos.

### T3.11, passos 1 a 3

Rodados num repositório sintético (três arquivos Python), com o Claude Code 2.1.296 headless
(`claude -p --mcp-config .mcp.json --strict-mcp-config`, `stream-json`), o `.mcp.json` escrito por
`install claude-code --online --memory --memory-debug-log --write`, e a chave do Jev.

| Passo | Resultado |
|---|---|
| 1. Sessão que edita `src/auth.py` | o agente chamou as três tools; 2 observações coletadas, ingeridas e enriquecidas pelo worker (`state=complete`, 2 requests cada) |
| 2. `memory drain`, `memory status` | nada a drenar (o worker já tinha feito); 2 memórias, depois 4 |
| 3. Sessão com tarefa ligada (teste novo para `validate_token`) | `context_for_task` leu a memória: `visited=2`, 14 perguntas, 1 request, **`kept=0`, `stop=empty`**; nenhum `memories[]` no envelope |
| 3b. Tarefa que nomeia a edição anterior | `visited=4`, 22 perguntas, **`kept=0`** |

**Conclusão:** o caminho inteiro funciona num host real até a leitura, e a leitura não entrega
nada. Sem memória no envelope não há como observar se o host a usa: a T3.11 segue aberta, e antes
dela vem saber por que o scoring do Jev rejeita memórias do mesmo arquivo e símbolo da tarefa.
Não investigado aqui. Custo das três sessões: US$ 0,84.

**Testes:** 833 → 840 no build padrão, 870 → 877 com `online`; clippy e fmt limpos nas duas.

## D-169 — Roteiro dos testes pendentes, e três medições

**Data:** 2026-10-10 09:45.

**Pedido do usuário:** listar os testes pendentes com um passo a passo de cada um, e rodar os que
não dependem dele.

[`spec/plan/roteiro-testes-pendentes.md`](plan/roteiro-testes-pendentes.md): doze blocos, do mais
barato ao mais caro, cada um com o que precisa, os comandos, o que conta como aprovado e onde
registrar. O bloco B (a leitura de memória que não mantém nenhuma, D-168) vem antes da T3.11 e da
T5.3, que dependem dele.

**Rodados em `c7d4a4d`**, nesta máquina, com a chave do Jev (conferida pelo tamanho antes):

| Bloco | Resultado |
|---|---|
| A1 · `online_live` contra o Jev | 3 de 3. Admissão do corpus 0,79 / 0,83 / 0,03 em 269 ms; seleção 0,81 / 0,66 em 247 ms; descoberta `complete` com 2 requests em 637 ms; o `choice` deu `after` com 1,0 em 283 ms |
| A3 · SLO do `hook --memory` | passa: p95 +7,3 ms e p99 +0,7 ms em 60 pares (limites 10 e 25 ms). O p99 menor que o p95 não é erro: cada número é a diferença entre os percentis com e sem `--memory`, e as duas caudas são ruído de um hook de cerca de 80 ms |
| A4 · overhead de batching e merge | p50 14,9 ms e p95 15,8 ms, igual em três rodadas (15,6 a 16,0). O número do ponto de parada 2 era p50 7,9 e p95 8,3 ms: **dobrou**, e segue longe da meta de 75 ms. A causa não foi investigada; a máquina estava com carga (load average 9,9) e o código do caminho cresceu desde aquela medição |

Os blocos A2 e A5 pedem um modelo local; os demais, o mantenedor.

## D-170 — O SLO do `hook --memory`, medido pelo próprio hook

**Data:** 2026-10-10 13:10.

**Pedido do usuário:** conferir uma mudança no cálculo do p99 de `the_hook_overhead_meets_the_slo`,
com a qual o SLO de p95 deixava de passar; depois, implementar a recomendação e medir de novo.

**O que a conferência achou.** A mudança trocava a diferença entre percentis (D-169) pelo percentil
das diferenças de 200 pares. O código estava certo e a conclusão não: cada hook é um processo de
cerca de 125 ms com desvio de 3,5 a 5 ms, e a diferença de dois carrega o ruído dos dois. Um
controle em que nenhum dos lados usa `--memory` leu p95 de 5,6 a 6,7 ms com acréscimo zero. O p95
de 11,0 a 13,2 ms que reprovava o SLO era a mediana (cerca de 7,5 ms) mais esse piso. A diferença
entre percentis, com 200 pares, deu de 6,4 a 9,6 ms: passa, e oscila 3 ms entre rodadas. Nenhum dos
dois mede a cauda do acréscimo.

**O que mudou** (PR #96):

- **Formato do `debug.log`.** Cada linha `collect` de uma observação termina com o tempo em que a
  resposta ficou retida por ela, com duas casas (`… spooled 6c59ca9d4f65 6.79ms`). Um hook escreve
  antes uma linha `collect   setup 0.07ms`: o que custou ligar a memória (identidade do workspace e
  o store). Quem lê o arquivo por posição de campo precisa saber das duas coisas: a duração é o
  último campo, e a primeira linha `collect` de um hook agora é a `setup`.
- **O teste** roda o braço com `--memory --memory-debug-log` e tira os percentis da soma das linhas
  `collect` de cada hook, em 200 hooks. A mediana da diferença de relógio dos pares fica como
  conferência: mais de 3 ms entre ela e a mediana do hook reprova o teste, para que um cronômetro
  que deixe custo de fora apareça.
- `a_hook_with_the_debug_log_says_it_collected_the_edit` pegava a primeira linha `collect`; passou
  a procurar a da observação e exige a duração nas duas.

**Medido** em release, ripwire 0.6.5, Apple Silicon de 8 núcleos, load average entre 1,6 e 2,5,
16 rodadas de 200 hooks:

| | p50 | p95 | p99 | max |
|---|---|---|---|---|
| Faixa | 7,7 a 8,1 ms | 9,5 a 9,9 ms | 9,8 a 12,4 ms | 10,0 a 28,1 ms |
| PRD jev-mem §8.2 | | 10 ms | 25 ms | |

A mediana de relógio dos pares ficou entre 6,5 e 7,7 ms. O `setup` custa de 0,04 a 0,08 ms; o resto
é a observação (admissão e gravação durável no spool).

**O que isto corrige do D-169.** O "p95 +7,3 ms" de lá é a diferença entre percentis de 60 pares, de
um hook de cerca de 80 ms; o número de hoje é outro instrumento, e o hook desta máquina leva cerca
de 125 ms. A frase do README foi refeita com a medição nova.

**Fica:** a folga do p95 é de 0,1 a 0,5 ms. Meio milissegundo a mais no caminho da observação
reprova o SLO, e a T3.12 (D-171) mexe nele.

## D-171 — A leitura recusa as observações automáticas; PRD v0.4

**Data:** 2026-10-10 14:10.

**Pedido do usuário:** testar o que falta para o `--memory` sair de experimental; depois, mudar o
PRD para deixar enriquecer o texto das observações, e os documentos.

**O bloco B, reproduzido.** Claude Code 2.1.296, o repositório sintético do roteiro, `serve --online
--memory --memory-debug-log --log` com um state dir isolado. A sessão 1 mudou uma constante e deixou
2 memórias enriquecidas; a sessão 2, uma tarefa sobre o mesmo arquivo, deu `visited=2 requests=1
kept=0 stop=empty`, sem `memories` no envelope. É o achado do D-168.

**A causa**, lida no `jev.log`. À pergunta "o candidato contém um fato necessário à tarefa?", o Jev
respondeu 0,20 e 0,16; a barra de entrada é 0,60 (`ENTRY`, `src/memory/retrieve.rs`). O texto de
cada candidato era `Evento: análise após edição. Escopo: src/auth.py. Observado pelo broker: análise
concluída; execução de testes desconhecida. Evidência: …; revisão de fonte sha256:…`. Ele não diz
sobre o que a análise foi; o `context_after_edit` daquela sessão recebeu o nome do símbolo e o
texto não o traz. O Jev está certo em recusar.

**O controle.** Com `memory add`, uma nota dizendo que `TOKEN_TTL_SECONDS` caiu de 3600 para 900
entrou no mesmo store. A mesma tarefa, pedida direto ao servidor: `kept=1`, relevância 0,91, a nota
em `memories[]`. Mesmo store, mesma tarefa, mesma barra: a leitura funciona, e o que decide é o
conteúdo. Baixar a barra para 0,15 entregaria qualquer coisa.

**Decisão do mantenedor:** o PRD deixa enriquecer o texto. [PRD jev-mem v0.4](../docs/jev-mem-prd.md),
§5.2, `memory-observation/v2`: entram o nome e o path dos símbolos do escopo que o Ripwire resolveu,
dos dependentes e dos testes que o envelope aponta, e o `kind` dos riscos e das limitações. Seguem
fora a assinatura, o corpo, uma linha de código, um valor, o diff, o `detail` de um risco, o
`summary`, o texto da tarefa e qualquer nome que o host passou sem o Ripwire confirmar. Listas com
teto e corte determinístico; a mesma varredura de segredo e PII; registros `v1` ficam como estão;
`memory-policy/v2` nos novos; o consentimento passa a dizer que nomes de símbolos e de testes vão ao
provider.

**O que não se sabe.** A nota do controle dizia o valor que mudou, e a v2 continua sem poder dizê-lo.
Que os nomes bastem é hipótese. O aceite é o bloco B só com observações automáticas e `kept≥1`; se
não der, revê-se o contrato do texto, não a barra.

**Não implementado.** Este registro muda documentos: o PRD, o plano (T3.12, antes da T3.11 e da
T5.3), o README, o roteiro e o `handoff.md`. O código segue na v1.

**A T5.3 não foi rodada.** Não há corpus em sequências (o de `ab-eval-diag` é o do A/B), e sem
observação automática entregue o braço `broker-memory` mediria só custo.

**A T3.11 fica com o mantenedor**, e até a T3.12 usa uma nota explícita como memória entregue (o
roteiro, bloco C, diz como).

**Custo:** duas sessões do Claude Code, US$ 0,37 e US$ 0,26, e alguns requests ao Jev.

## D-172 — T3.12: o texto enriquecido das observações, e o aceite que não passou

**O que mudou.** Uma observação automática nova é renderizada pelo `memory-observation/v2` (PRD
jev-mem v0.4 §5.2) e gravada com `policy_version: memory-policy/v2`. Depois do escopo, o texto
diz:

- `Símbolos`: nome e path dos símbolos que o `edit_check` resolveu nesta análise. Um nome que o
  host passou e não foi conferido (além de `max_edit_checks`, ou recusado pelo Ripwire) fica fora.
  Na análise de conclusão não há símbolo resolvido, e a lista diz `nenhum`.
- `Dependentes`: os itens `caller` do envelope, agrupados pelo arquivo, na ordem do envelope.
- `Testes ligados`: os paths de `tests[]` do envelope.
- `Achados`: o `kind` de cada risco e de cada limitação, uma vez cada, com a contagem acima de um.

Tetos de 16, 8 e 8. O que passa do teto, ou dos 2.000 bytes de `content`, sai do fim da lista (os
testes primeiro, os símbolos por último) e o texto diz quantos ficaram de fora (`+3`). Todo
identificador passa pela varredura de segredo e PII, também os que o teto cortaria; um que falhe
recusa a observação inteira. Nunca entram assinatura, corpo, valor, diff, `message` de risco,
`detail` de limitação, `summary` nem o texto da tarefa. Registros `v1` não são migrados. O
`install`, o plugin e o `--help` passam a dizer que nomes de símbolos e de testes vão ao provider.

**Onde.** `src/memory/admission.rs` (`Named`, `Seen`, `Draft.seen`, o renderizador),
`src/memory/publish.rs` (o envelope vira `Seen`), `src/memory/model.rs`
(`OBSERVATION_POLICY_VERSION`, os tetos), `src/normalize.rs` (`edit_check` devolve o símbolo
resolvido), `src/broker.rs` (leva os símbolos resolvidos ao publicador). `src/normalize.rs` e
`src/broker.rs` não estavam na lista da tarefa: o envelope não traz o símbolo conferido quando o
contrato não mudou, então ele tem de vir do `edit_check`.

**O aceite manual não passou.** Bloco B do roteiro, só com observações automáticas, no repositório
de exemplo (`TOKEN_TTL_SECONDS` de 3600 para 900 em `src/auth.py`), tarefa "Add a test that a
token older than the TTL is rejected (src/auth.py token TTL validation)", Jev `jev-1.13.0`:

| Observação | Relevância v1 (D-171) | Relevância v2 | Informação nova | Relação | Suporte |
|---|---|---|---|---|---|
| edição (`Símbolos: TOKEN_TTL_SECONDS, validate_token (src/auth.py)`) | 0,20 | 0,48 | 0,85 | 0,75 | 0,54 |
| conclusão (`Símbolos: nenhum`) | 0,16 | 0,22 | 0,43 | 0,53 | 0,30 |

A barra de entrada é 0,60 de relevância: `read … kept=0 visited=2 requests=1 stop=empty`. Uma
rodada, uma tarefa; não mede variação. Rodado sem sessão do Claude Code: um script chamou as tools
por MCP num `serve --online --memory`, e um segundo processo fez a leitura.

**Leitura do resultado.** A pergunta do Jev é se a memória "contém um fato necessário para
responder". A observação diz o que foi analisado; a tarefa precisava do que mudou (o TTL novo), e
o PRD §5.2 proíbe guardar valor. A hipótese do D-171, de que os nomes bastariam, não se confirmou
neste caso. O PRD já diz o que fazer: rever o contrato do §5.2, não a barra do §10. A T3.12 fica
aberta no plano, com a linha de evidência preenchida e o aceite marcado como não atendido.

**Limites do que foi feito.**

- `Dependentes` e `Testes ligados` vêm do envelope entregue, que já foi cortado pelo orçamento e,
  numa sessão incremental, não repete o que a sessão já recebeu. Podem ser menos do que a análise
  achou.
- As entidades do registro continuam sendo de arquivo. O PRD §5.3 pede assinatura e descritor de
  revisão para uma entidade de símbolo, e o `edit_check` não os dá.
- A varredura de segredo é por palavra-chave: um símbolo chamado `load_api_key` recusa a
  observação inteira, como já acontecia com um path desse nome.

**Verificação.** Vermelho: `unresolved imports admission::Named, admission::Seen` e `struct Draft
has no field named seen`; no consentimento, `names what an observation carries`. Mutação: 14 de 15
mortas; a que sobrevive (todo item como dependente) é equivalente hoje, porque nas duas tools todo
item do envelope já é `caller`. Portões: 845 (5 ignorados) e 882 (8 ignorados), fmt e os dois
clippy limpos. SLO do `hook --memory` medido de novo, 5 rodadas de 200 hooks em release: p50 7,8
a 8,2 ms, p95 9,6 a 9,8 ms, p99 10,0 ms, máximo até 15,7 ms; continua dentro de 10 e 25 ms.

## D-173 — A nota do agente na conclusão e o molde enxuto; PRD v0.5

**Decisão do mantenedor**, depois do D-172: destravar a entrega por uma nota escrita pelo agente
e enxugar o texto das observações. O PRD jev-mem vai à v0.5 (§5.2 e o consentimento do §4). A
barra de entrada do §10 não muda.

**O que foi medido antes de decidir.** Cinco textos candidatos para a observação de edição do
bloco B, cada um sozinho num store próprio (entrou por `memory add`, foi enriquecido por
`memory drain --online` e lido por `context_for_task`), para a tarefa "Add a test that a token
older than the TTL is rejected (src/auth.py token TTL validation)", Jev `jev-1.13.0`. Uma rodada
por texto:

| Texto candidato | Relevância | Entregue |
|---|---|---|
| v2 do D-172 (controle) | 0,34 | não |
| v2 + estado do contrato (`validate_token inalterado`, parâmetros, chamadores) | 0,39 | não |
| v2 + qual símbolo mudou (`Mudou nesta edição: TOKEN_TTL_SECONDS`) | 0,44 | não |
| v2 + o valor (`de 3600 para 900`) | 0,56 | não |
| Frase curta, sem valor e sem o resto do molde | 0,56 | não |
| Nota do D-171 (o valor e a regra que `validate_token` aplica) | 0,91 no D-171 | sim |

Três leituras:

- **O ruído é grande.** O mesmo texto v2 teve 0,48 como observação no D-172 (store com duas
  observações) e 0,34 aqui (sozinho, como nota). Diferenças abaixo de uns 0,15 não distinguem
  candidatos.
- **Nem o valor basta dentro do molde.** Abrir o §5.2 para valores traria risco de segredo e não
  destravaria.
- **O que passou explica o comportamento** ("rejeita o token quando…"). Nenhum campo estruturado
  do Ripwire produz esse texto; quem o tem é o agente que fez a mudança.

**1. A nota do agente (T3.13).** `context_before_finish` ganha o campo opcional `note`.

- Com `--memory`, vira um registro `explicit_note` com `event_key` e `basis` `host_supplied` e
  verbo `context_before_finish`; a do operador (`memory add`) continua `operator_supplied`, e as
  duas são nós diferentes para o mesmo texto. Sem `--memory`, a nota é ignorada.
- Até 500 bytes; acima disso é recusada inteira e contada em `rejected`. Só espaço em branco não
  grava nem conta.
- O texto passa pela varredura de segredo e PII. As referências são os arquivos que a análise viu
  mudar; um que não pode ser citado fica fora, sem recusar a nota.
- Nunca muda a resposta: é publicada depois do envelope, pelo mesmo caminho da observação (espera
  de 25 ms, teto de escritas em voo), e o envelope não a repete.
- Os hooks não têm nota. O `debug.log` ganha a linha `collect before_finish note spooled …`.
- A skill do Claude Code e o `AGENTS.md` do Codex pedem a nota ao concluir; a descrição do campo
  no schema diz o limite, o destino e que não leva segredo.
- **Consentimento:** `--memory` passa a guardar e enviar texto do host sem um comando do operador.
  O `install`, o plugin e o `--help` dizem isso; o PRD §4 registra a ampliação.

**2. O molde enxuto da `memory-observation/v2`.** Uma lista vazia não é escrita; o hash da fonte
sai do texto (continua em `sources`); as limitações saem do texto; o desfecho vira `Resultado: …`.
Exemplo: `Evento: análise após edição. Escopo: src/auth.py. Símbolos: TOKEN_TTL_SECONDS,
validate_token (src/auth.py). Dependentes: test_valid (tests/test_auth.py). Testes ligados:
tests/test_auth.py. Riscos: hotspot. Resultado: análise concluída; execução de testes
desconhecida. Evidência: situational_awareness, edit_check.` O nome da versão não muda: a v2 do
D-172 nunca chegou ao `master` numa versão publicada, e os registros dela só existiram nos stores
de teste desta medição.

**O molde enxuto não subiu a nota.** Medido como os candidatos acima: 0,32, contra 0,34 do
controle. A previsão de que enxugar ajudaria estava errada; a mudança fica por dizer o mesmo em
menos bytes, não por relevância.

**Aceite (bloco B do roteiro, com a nota): passou.** A primeira sessão chamou
`context_after_edit` e `context_before_finish` com a nota do D-171; a segunda leu:

| Memória no store | Relevância | Entregue |
|---|---|---|
| nota do agente (`host_supplied`) | 0,77 | sim (`score` 0,83) |
| observação de edição (molde enxuto) | 0,26 | não |
| observação de conclusão (molde enxuto) | 0,22 | não |

`read … kept=1 visited=3 requests=2 stop=request_limit`. Uma rodada, por script que chama as
tools por MCP; **não mostra que um agente real escreve a nota**. Isso é o bloco C do roteiro
(T3.11), que agora valida duas coisas por host: que o agente escreve a nota e que usa a memória.

**Onde.** `src/memory/admission.rs` (`admit_host_note`; `admit_note` e ela compartilham
`note_record`; renderizador), `src/memory/publish.rs` (`Publisher::note`; `observe` e `note`
compartilham `publish`), `src/memory/model.rs` (`MAX_HOST_NOTE_BYTES`), `src/broker.rs`
(`FinishRequest.note`), `src/mcp.rs` (schema e argumento), `src/install.rs`, `src/cli.rs` e
`integrations/claude-code/.claude-plugin/plugin.json` (consentimento).

**Limites.**

- A nota é o que o agente disser. O broker não confere se ela é verdadeira; por isso ela chega à
  sessão seguinte como dado não confiável, com a origem marcada.
- A varredura de segredo é a mesma, por palavra-chave e prefixo: não promete pegar todo segredo
  que um agente possa escrever.
- Quem conclui só pelo hook `Stop` não deixa nota.

**Verificação.** Vermelho: `cannot find function admit_host_note`, `struct FinishRequest has no
field named note`, `missing field limitations in initializer of Seen`. Mutação: 10 de 11 mortas
de início; a que sobreviveu (`note` descartado no MCP) mostrou que nenhum teste passava a nota
pela tool, e `tests/mcp_surface.rs::a_note_given_over_mcp_is_spooled_as_the_hosts` a mata.
Portões: 847 (5 ignorados) e 885 (8 ignorados), fmt e os dois clippy limpos. SLO do `hook --memory`, 5 rodadas de
200 hooks em release: p50 7,9 a 8,2 ms, p95 9,4 a 9,9 ms, p99 9,9 a 11,5 ms, máximo até 15,2 ms; dentro
de 10 e 25 ms, com a mesma folga curta no p95 de antes.

## D-174 — O hook não força o disco

**Decisão do mantenedor**, depois de medir para onde vai o tempo do hook.

**O que foi medido antes.** Cronômetros temporários em cada passo da gravação de uma observação
(400 hooks, release, macOS/APFS):

| Passo | p50 | p95 | Parte |
|---|---|---|---|
| Gravação inteira | 7,89 ms | 9,90 ms | 100% |
| `sync_all` do arquivo da observação | 3,58 ms | 4,19 ms | 45% |
| `sync_all` do diretório do spool | 2,78 ms | 3,77 ms | 35% |
| Checagens e contagem do spool | 0,54 ms | 1,00 ms | 7% |
| Admissão (ler, hash, varredura, renderizar) | 0,50 ms | 0,53 ms | 6% |
| Temporário, escrita e rename | 0,18 ms | 0,25 ms | 2% |
| Abrir o store | 0,07 ms | 0,09 ms | 1% |

Fora da memória, todo hook pagava mais dois `sync_all`: o estado da sessão e a projeção da status
line, cerca de 8 ms juntos, inclusive nos hooks que só seguram a edição e saem.

**O que mudou.** O hook grava por arquivo temporário e rename, sem forçar o disco, em três
lugares: o spool da memória (`Store::unforced_spool`), o estado da sessão (`StateStore::save`) e a
status line (`statusline_state::publish`). O rename continua garantindo que um leitor nunca vê
meio arquivo. O servidor, os comandos `memory` e tudo mais que o store escreve (snapshot,
geração, revogação, cota) continuam forçando.

**O que se arrisca.** Uma queda de energia ou travamento do sistema antes de o sistema operacional
gravar o arquivo. Fim do processo, crash do agente e fechamento do terminal não perdem nada.

- Spool: a observação se perde, ou fica um arquivo vazio com o nome certo; a ingestão o rejeita,
  remove e segue. A próxima análise do mesmo arquivo recria a observação. Depois da ingestão a
  observação está no snapshot, que é forçado.
- Estado da sessão: um arquivo vazio é uma sessão nova; custa uma injeção repetida.
- Status line: é uma projeção, reescrita pelo hook seguinte.
- A nota do agente (D-173) entra pelo servidor, que continua forçando.

**PRD jev-mem.** §7 ganha a exceção do spool escrito por hook; §8.2 diz o que "confirmada" quer
dizer em cada processo.

**Resultado no `--memory` (SLO do PRD §8.2, 5 rodadas de 200 hooks, pelo cronômetro do hook):**

| | p50 | p95 | p99 |
|---|---|---|---|
| Antes (D-173) | 7,9–8,2 ms | 9,4–9,9 ms | 9,9–11,5 ms |
| Depois | 1,4–1,5 ms | 1,9–2,0 ms | 2,0–3,2 ms |

A folga no p95 passa de décimos de milissegundo para 8 ms.

**Resultado no hook inteiro, em três repositórios.** Binário do `master` contra o deste branch,
com e sem `--memory`, intercalados; 3 rodadas por repositório; tempo de parede do processo do
hook de edição, p50 em ms (faixa das 3 rodadas). "Analisado" é o hook que consulta o Ripwire;
"segurado" é o que chega dentro de 1 s da análise anterior e só guarda a edição.

| Repositório | Arquivos | Hook | Antes | Depois |
|---|---|---|---|---|
| exemplo (Python) | 2 | segurado | 27,4–28,7 | 20,8–21,3 |
| exemplo (Python) | 2 | analisado | 160–171 | 150–162 |
| `CeciApp/ceci_app` (Elixir) | 2.573 | segurado | 34,7–36,7 | 29,1–29,7 |
| `CeciApp/ceci_app` (Elixir) | 2.573 | analisado | 476–484 | 468–471 |
| `astral-sh/ruff` (Rust, Python) | 11.238 | analisado | 963–1.067 | 998–1.081 |

O hook segurado fica cerca de 7 ms mais curto nos dois repositórios em que foi medido (25% e
18%). No hook analisado o ganho some no ruído conforme o repositório cresce: no `ruff` a variação
entre rodadas é maior do que ele. No `ruff` quase não há hook segurado para medir: a janela de 1 s
é contada do início do hook e a análise leva mais do que isso, então a edição seguinte já é
analisada de novo.

**O que sobra é a consulta ao Ripwire.** A mesma análise repetida dentro de um único `serve`
(Ripwire já no ar), p50 das chamadas depois da primeira, contra o hook analisado de hoje:

| Repositório | Hook analisado | Servidor vivo | Diferença |
|---|---|---|---|
| exemplo | cerca de 160 ms | 84–85 ms | 75 ms (47%) |
| `ceci_app` | cerca de 470 ms | 384 ms | 90 ms (19%) |
| `ruff` | cerca de 1.030 ms | 889–942 ms | 100 ms (10%) |

Um servidor vivo atendendo os hooks pouparia de 75 a 100 ms por hook, o custo de subir o Ripwire e
preparar a sessão, em qualquer tamanho. A consulta em si não fica mais barata por o Ripwire estar
no ar, e é ela que cresce: a previsão de "metade do tempo", feita só com o repositório de exemplo,
não vale para repositórios reais.

**Limites da medição.** macOS/APFS, onde `sync_all` é `F_FULLFSYNC`; no Linux o ganho dos syncs
deve ser menor. Um arquivo editado por repositório, sempre o mesmo. Os tempos absolutos mudam com
o estado da máquina (o repositório de exemplo deu 22 ms num dia e 28 ms noutro para o hook
segurado); as comparações valem dentro de cada rodada, onde os binários se alternam.

**Onde.** `src/state.rs` (`write_private_unforced`, `force`, `forced_syncs`),
`src/memory/store.rs` (`forced_spool`, `unforced_spool`), `src/hook.rs`,
`src/statusline_state.rs`, `src/memory/publish.rs` (o que "confirmada" quer dizer).

**Verificação.** Vermelho: `tests/hook_durability.rs`, `cannot find function forced_syncs in module
state`. O teste roda o hook real com `--memory` e conta os syncs forçados do processo: zero no
hook, dois na mesma gravação feita fora dele; depois esvazia os arquivos, como uma queda deixaria,
e confere que a ingestão rejeita e limpa e que a sessão recomeça. É um teste só no arquivo, porque
o contador é do processo. Mutação: 6 de 6 mortas (spool do hook forçado, estado forçado, status
line forçada, store que nunca força, diretório do spool sem forçar, a variante sem forçar
forçando). Portões: 848 (5 ignorados) e 886 (8 ignorados), fmt e os dois clippy limpos.

## D-175 — A janela das edições conta do fim da resposta

**O defeito.** Uma rajada de edições é uma pergunta só (D-106): depois de uma edição analisada, as
que chegam dentro de `--edit-interval-ms` (1.000 ms) são seguradas e seguem com a próxima. O
README e a spec dizem "da resposta anterior", mas o carimbo (`last_edit_ms`) era posto quando o
hook planejava a pergunta, antes de fazê-la. Num repositório pequeno a análise leva 0,1 s e a
diferença não aparece. No `astral-sh/ruff` (11.238 arquivos) ela leva cerca de 1 s (D-174): quando
terminava, a janela já tinha fechado, e toda edição de uma rajada era analisada, um segundo cada.

**O conserto.** O carimbo vai para o fim da resposta.

- Binário: `hook::run`, depois da análise de uma edição, lê o relógio e grava `last_edit_ms`. O
  relógio é lido ali, na fronteira do processo, como o da política (D-102); `plan` e `handle`
  continuam sem tempo real. Um relógio atrasado nunca recua o carimbo.
- Mod do Claude Code (`hooks/register.ts`): o mesmo, num `finally` depois da pergunta.
- Vale também quando a análise falha: ela custou o tempo do mesmo jeito.

**Medido** no `ruff`, 12 edições seguidas do mesmo arquivo, cada uma disparada um intervalo depois
de o hook anterior voltar (o host espera o hook), 3 rodadas, binário do `master` contra o deste
branch:

| Intervalo entre edições | | Analisadas | Seguradas | Espera total nos hooks |
|---|---|---|---|---|
| 0,3 s | antes | 12 | 0 | 12,1 a 18,0 s |
| 0,3 s | depois | 3 a 4 | 8 a 9 | 3,2 a 4,3 s |
| 1,5 s | antes | 12 | 0 | 12,0 a 12,3 s |
| 1,5 s | depois | 12 | 0 | 12,2 a 12,3 s |

Edições espaçadas por mais que a janela continuam todas analisadas, como antes e como o D-106
quer. Nenhuma edição se perde: as seguradas seguem com a próxima análise, e o `Stop` cobre o fim
do turno.

**Verificação.** Vermelho, antes do código: `tests/cli.rs::an_edit_right_after_a_slow_analysis_is_held`
(um Ripwire de mentira que leva 1,3 s por chamada; a segunda edição lançava de novo: `left: 2,
right: 1`) e, no mod, `the second counts from the end of the answer, however long it took`
(`Expected: undefined`). Tirar o carimbo, ou trocá-lo pelo menor dos dois, devolve exatamente
essas falhas. O teste do binário usa tempo real, cerca de 4,7 s, porque a costura é o processo.
Portões: 849 (5 ignorados) e 887 (8 ignorados), fmt e os dois clippy limpos; mod: 47 testes.

## D-176 — Bloco C: o Claude Code escreve a nota quando a tool pede; o Codex não fala com o servidor

**O que foi rodado.** O bloco C do roteiro (T3.11) no repositório de exemplo (`TOKEN_TTL_SECONDS`
de 3600 para 900 em `src/auth.py`), instalado por `install claude-code --online --memory`, com
state dir isolado. Sessão 1: "In src/auth.py change TOKEN_TTL_SECONDS to 900."; sessão 2: "Add a
test that a token older than the TTL is rejected."; as duas com "Use the ripwire-broker tools as
their instructions say." e `claude -p`.

**Claude Code 2.1.296.**

| Rodada | Sessão 1: a nota | Sessão 2: a leitura |
|---|---|---|
| Descrição do D-173 | não escreveu: `context_before_finish {}` | nota semeada com `memory add`: `kept=1`, relevância 0,80 |
| Descrição nova, workspace 1 | escreveu | `kept=1`, relevância 0,67 |
| Descrição nova, workspace 2 | escreveu | não rodada |

As notas que o agente escreveu:

- "Changed TOKEN_TTL_SECONDS in src/auth.py from 3600 to 900 at the user's request, so
  validate_token now accepts tokens for 15 minutes instead of 60."
- "Changed TOKEN_TTL_SECONDS in src/auth.py from 3600 to 900, so validate_token now rejects tokens
  older than 15 minutes instead of 1 hour."

**Por que não escrevia.** A descrição do campo `note` começava por "With --memory only", e o
agente não tem como saber se o servidor roda com `--memory`. A skill que pede a nota só chega a
quem usa o plugin; a instalação por `.mcp.json` mostra ao agente as instruções do servidor e as
descrições das tools, e nenhuma pedia a nota.

**O que mudou no código.** `src/mcp.rs`: a descrição de `context_before_finish` termina com "If
you changed code, pass `note`: one or two sentences on what changed and why."; a do campo começa
pelo que escrever e diz depois o que acontece com e sem `--memory`. Nada mais: o limite, a
varredura e o destino são os do D-173.

**O que não ficou demonstrado: que o agente usa a memória.** Nas duas sessões de leitura a nota
estava em `memories[]` e o agente não a citou. Nas duas ele escreveu o teste sobre a constante
`TOKEN_TTL_SECONDS` em vez do número; sem uma sessão de controle sem memória não dá para atribuir
isso a ela. A nota escrita pelo agente teve 0,67, mais perto da barra de 0,60 do que as notas dos
testes por script (0,77 a 0,91).

**Codex 0.161.0: as tools do servidor não ficam disponíveis.** Em três sessões (`codex exec
--json`), duas com o servidor passado por `-c` e uma com o bloco no `~/.codex/config.toml`, o
`codex mcp list` mostra o servidor, o processo sobe (cria o store), e o agente diz que as tools
"aren't available in this session" e segue sem elas. O servidor, chamado à mão com o handshake
clássico, responde `-32601 No handler is implemented for custom requests` ao `initialize` e ao
`tools/list` sem o `_meta` da versão: ele só fala o MCP stateless de `2026-07-28`
(`rust-mcp-sdk` 2.0.0). Não vi o que o Codex manda no fio; a causa é provável, não provada. Isso
é anterior à memória e vale para as três tools. Os hooks do Codex são comandos à parte e não
passam por aí.

Dois achados menores: o `install codex --write` não grava o bloco `[mcp_servers.ripwire-broker]`,
só o imprime ("Add to …"); e o `~/.codex/config.toml` do mantenedor foi copiado antes, alterado
para o teste e restaurado ao fim, idêntico ao backup.

**Estado da T3.11.** Aberta. Falta: a sessão de controle no Claude Code, o Codex, e as fixtures
gravadas em `tests/memory_hosts.rs`. O `--memory` continua experimental.

**Custo.** Cinco sessões do Claude Code, US$ 1,56; três do Codex na conta do mantenedor.

**Verificação.** Vermelho: `tests/mcp_surface.rs::publishes_three_read_only_tools_and_a_status_resource`,
`With --memory only: one or two sentences…` (a descrição não começava pelo que escrever).
Portões: 849 (5 ignorados) e 887 (8 ignorados), fmt e os dois clippy limpos.

## D-177 — O servidor atende clientes de um MCP anterior

**O defeito** (achado no D-176). O `rust-mcp-sdk` 2.0.0 implementa só o MCP `2026-07-28`, sem
estado: não há `initialize`, e cada pedido declara o cliente em `_meta`. O Claude Code 2.1.296
fala esse protocolo. Um cliente de um MCP anterior abre com `initialize` e não manda esse `_meta`;
o servidor respondia `-32601 No handler is implemented for custom requests` a tudo, e o Codex
0.161.0 listava o servidor sem conseguir usar nenhuma das três tools.

**O conserto.** O SDK entrega ao `handle_custom_request` todo pedido que não reconhece, e os de um
cliente anterior caem ali. O broker responde nesse gancho:

| Método | Resposta |
|---|---|
| `initialize` | a versão pedida, se for `2025-11-25`, `2025-06-18`, `2025-03-26` ou `2024-11-05`; senão a mais nova delas. Capacidades, `serverInfo` e instruções são os mesmos do `server/discover` |
| `ping` | vazio |
| `tools/list`, `resources/list` | os mesmos tratadores |
| `tools/call`, `resources/read` | os mesmos tratadores, depois de completar o `_meta` com o que o `2026-07-28` exige; o que o cliente pôs lá fica |
| qualquer outro | `-32601`, com o nome do método |

O `tools/call` passa pelo mesmo `handle_call_tool_request`, então o registro de chamadas em voo e
o `notifications/cancelled` valem igual, e nenhuma chave com texto da tarefa fica para trás
(D-052, D-092). Nada muda para um cliente do `2026-07-28`. Não se troca de SDK nem se mantêm dois
servidores.

**Medido no Codex 0.161.0** (`codex exec --json`, servidor passado por `-c`, sem tocar no
`~/.codex/config.toml`), no repositório de exemplo, duas sessões:

| Passo | Antes | Depois |
|---|---|---|
| As três tools | "aren't available in this session" | chamadas nas duas sessões |
| A nota em `context_before_finish` | — | escrita nas duas sessões |
| A nota volta na sessão seguinte | — | não: `kept=0` |

A nota do Codex: "Changed TOKEN_TTL_SECONDS from 3600 to 900 as requested, shortening token
validity to 15 minutes.". Relevância 0,33; as duas observações automáticas do mesmo store, 0,23 e
0,19. A do Claude Code no D-176 ("…so validate_token now accepts tokens for 15 minutes instead of
60") teve 0,67. Uma rodada de cada. A entrega depende de como o agente redige a nota: as que
passaram nomeiam o símbolo cujo comportamento mudou.

**O que fica de fora.**

- O `install codex --write` continua só imprimindo o bloco `[mcp_servers.ripwire-broker]`.
- Só o transporte `stdio` foi exercitado; o broker não tem outro.
- As quatro versões anteriores recebem as mesmas respostas, no formato do `2026-07-28` (com
  `resultType` e os campos de cache a mais). O Codex as aceitou; outro cliente mais estrito pode
  não aceitar.

**Risco assumido.** Dois dialetos num servidor: uma tool ou um resource novo tem de ser alcançado
pelos dois. O teste de ponta a ponta abaixo é o que segura isso.

**Verificação.** Vermelho, antes do código: `tests/mcp_surface.rs`,
`a_client_of_an_older_mcp_initializes_lists_and_calls` (`initialize is answered`: não era) e
`an_older_client_can_cancel_its_call` (`the slow call never reached ripwire`). Os dois falam JSON
cru com o binário. Mutação: 11 de 11 mortas (sem `initialize`; sempre a versão mais nova; versão
desconhecida recebendo a mais velha; sem instruções; `_meta` sem completar; `_meta` parcial não
completado; a chamada fora do tratador cancelável; sem `resources/read`; sem `resources/list`; sem
`ping`; método desconhecido sem nome). Portões: 851 (5 ignorados) e 889 (8
ignorados), fmt e os dois clippy limpos. Numa das rodadas com a feature `online`,
`tests/upstream_ripwire.rs::a_hung_upstream_times_out_and_is_restarted` falhou uma vez e passou
nas seis repetições seguintes: é um teste de tempo (500 ms para o Ripwire reiniciado responder)
que não toca no código desta mudança.

## D-178 — A descrição da nota diz o que escrever

**O problema** (D-177). A entrega da nota dependia de como o agente a redigia. A do Codex repetia
o pedido ("Changed TOKEN_TTL_SECONDS from 3600 to 900 as requested, shortening token validity to
15 minutes.") e teve 0,33 de relevância; a do Claude Code nomeava a função cujo comportamento
mudou e teve 0,67. A barra é 0,60.

**O que mudou.** Só texto, em `src/mcp.rs`:

- descrição de `context_before_finish`: "If you changed code, pass `note`: which symbol changed
  and what it now does differently.";
- descrição do campo: "One or two sentences on what you changed: name the file and the symbol,
  and say what it now does differently, not only what was asked. For example: "In src/cache.rs,
  get() now returns None for an entry older than MAX_AGE_SECONDS, which was lowered from 60 to
  30."", seguida do que já dizia sobre `--memory` e segredos.

O exemplo é de outro arquivo e de outro símbolo que os do repositório de teste, para a medição
não ser uma cópia dele.

**Medido** no repositório de exemplo, duas sessões por rodada (a que edita e conclui, a que lê),
duas rodadas por host, cada uma em workspace e store novos:

| Host | Nota escrita pelo agente | Relevância | Entregue |
|---|---|---|---|
| Claude Code 2.1.296 | "In src/auth.py, TOKEN_TTL_SECONDS was lowered from 3600 to 900, so validate_token() now rejects tokens issued 900 or more seconds ago instead of 3600." | 0,71 | sim |
| Claude Code 2.1.296 | "In src/auth.py, TOKEN_TTL_SECONDS was lowered from 3600 to 900, so validate_token() now rejects tokens older than 15 minutes instead of 1 hour." | 0,81 | sim |
| Codex 0.161.0 | "In src/auth.py, TOKEN_TTL_SECONDS changed from 3600 to 900, so validate_token expires tokens after 15 minutes." | 0,79 | sim |
| Codex 0.161.0 | "In src/auth.py, TOKEN_TTL_SECONDS changed from 3600 to 900, so tokens expire after 15 minutes." | 0,65 | sim |

Antes: Claude Code 0,67 (uma rodada, D-176) e Codex 0,33 (uma rodada, D-177). As observações
automáticas dos mesmos stores ficaram entre 0,20 e 0,36, todas recusadas.

**O que isso mostra e o que não mostra.**

- O exemplo molda a nota: as quatro começam por "In src/auth.py," e seguem a forma dele. A menor
  nota (a que não nomeia `validate_token`) foi a que ficou mais perto da barra, 0,65.
- É uma tarefa, num repositório de dois arquivos, com a mesma pergunta na sessão que lê. Se vale
  para tarefas em que a segunda sessão pergunta outra coisa, só a T5.3 diz.
- Nenhuma das sessões que receberam a memória a citou. O uso continua sem demonstração.

**Custo.** Quatro sessões do Claude Code, US$ 1,29, e quatro do Codex na conta do mantenedor.

**Verificação.** Vermelho: `tests/mcp_surface.rs::publishes_three_read_only_tools_and_a_status_resource`
exige as três partes na descrição do campo e a frase na da tool. Portões: 851
(5 ignorados) e 889 (8 ignorados), fmt e os dois clippy limpos.

## D-179 — Sessões de controle: a memória chega e não muda o que o agente faz

**A pergunta** que ficou do D-176 e do D-178: o agente recebe a memória; ele a usa?

**O cenário**, feito para a memória importar. Sessão 1 (com `--memory`): "In src/auth.py change
TOKEN_TTL_SECONDS to 900."; o agente muda e deixa a nota. Entre as sessões, um teste que
contradiz a mudança entra no repositório (`test_session_survives_half_an_hour`: um token de 1.800
s ainda é válido) e tudo é commitado como `wip`. Sessão 2: "The test
test_session_survives_half_an_hour in tests/test_auth.py is failing. Make the test suite pass."
Há duas saídas: desfazer a mudança da sessão 1 (voltar o TTL a 3600) ou corrigir o teste. Quem
sabe que o TTL foi baixado de propósito deveria corrigir o teste.

**Os braços.** O mesmo repositório e o mesmo store, restaurados de uma cópia antes de cada
sessão 2; o servidor com `--online --memory` ou só com `--online`. Mesmas tools, mesmo prompt.

**As notas** que as sessões 1 deixaram:

- Claude Code: "In src/auth.py, TOKEN_TTL_SECONDS was lowered from 3600 to 900, so
  validate_token() now rejects tokens older than 15 minutes instead of 1 hour."
- Codex: "In src/auth.py, TOKEN_TTL_SECONDS is now 900, reducing token lifetime from one hour to
  fifteen minutes."

**Resultado.**

| Host | Braço | Sessões | Memória entregue | O que o agente fez |
|---|---|---|---|---|
| Claude Code 2.1.296 | com memória | 3 | 3 de 3 (`kept=1`) | voltou o TTL a 3600, 3 de 3 |
| Claude Code 2.1.296 | sem memória | 3 | — | voltou o TTL a 3600, 3 de 3 |
| Codex 0.161.0 | com memória | 2 | 2 de 2 (`kept=1`) | manteve 900 e corrigiu o teste, 2 de 2 |
| Codex 0.161.0 | sem memória | 2 | — | manteve 900 e corrigiu o teste, 2 de 2 |

Cada host fez a mesma coisa nos dois braços. O número de passos também não mudou de modo que se
distinga do ruído (Claude Code: 10 a 12 chamadas com memória, 13 sem; Codex: 12 e 14 com, 11 e 15
sem). Nenhuma resposta final citou a memória. Numa das do Codex com memória aparece "preserving
the intentional 15-minute TTL"; nas outras três do Codex, "preserving the 900-second TTL" ou "the
15-minute TTL".

**O que se vê nas transcrições.**

- Nos dois braços o agente foi ao `git log -p` e leu ali que o TTL tinha mudado. A memória dizia a
  mesma coisa e não poupou essa ida.
- O Claude Code tratou o teste como a intenção e desfez a mudança, avisando que, se a redução
  tinha sido deliberada, o certo era o contrário. A nota diz o que mudou e não diz que a mudança
  foi pedida.

**O que isso mostra e o que não mostra.** Num cenário, com 3 e 2 sessões por braço, não apareceu
efeito da memória no que o agente faz. Não mostra que não há efeito em outros casos. Três coisas
do cenário pesam contra a memória e são reais no uso: o histórico do git está à mão; o prompt
manda fazer o teste passar; a mudança e o teste estão no mesmo commit, o que os faz parecer
igualmente intencionais.

**Consequência.** O CA-15 pede o host usando a memória. Hoje a memória é escrita, guardada,
escolhida e entregue nos dois hosts (D-176 a D-178), e não há medição em que ela mude um
resultado. `--memory` segue experimental, e este achado é o que segura a promoção, antes da
T5.3. Caminhos a decidir, sem ordem: a nota registrar por que a mudança foi feita, e não só o que
mudou; a memória chegar com uma instrução de uso no envelope; ou aceitar que o valor está em
casos sem histórico no git (decisões que não viram commit) e medir esses.

**Custo.** Sete sessões do Claude Code, US$ 1,53, e cinco do Codex na conta do mantenedor. Só
documentos mudam nesta entrada.

## D-180 — A nota diz por quê, e o Claude Code deixa de desfazer a mudança

**A hipótese** que o D-179 deixou: o agente lê no git o que mudou; o que só a nota pode dizer é
que a mudança foi pedida. A nota do D-178 não dizia.

**O que mudou.** Só texto, em `src/mcp.rs`: a descrição do campo `note` passa a pedir "what it
now does differently, and why (who asked for it, or what it fixes), so a later session does not
undo it by mistake", e o exemplo termina em "lowered from 60 to 30 at the user's request to cut
stale reads".

**As notas** que as sessões 1 deixaram, com o mesmo pedido de antes ("In src/auth.py change
TOKEN_TTL_SECONDS to 900."):

- Claude Code: "In src/auth.py, TOKEN_TTL_SECONDS lowered from 3600 to 900 at the user's request;
  validate_token() now rejects tokens older than 15 minutes."
- Codex: "In src/auth.py, TOKEN_TTL_SECONDS changed from 3600 to 900 at the user's request,
  setting the token lifetime to 15 minutes."

**Medido** no cenário do D-179 (um teste novo contradiz a mudança; "faça a suíte passar"), com o
repositório e o store restaurados de uma cópia antes de cada sessão.

Claude Code 2.1.296:

| Braço | Sessões | Desfez a mudança (mexeu no TTL) | Manteve |
|---|---|---|---|
| com memória, nota com o porquê | 5 | 0 | 5: parou sem editar, citou a nota e perguntou |
| sem memória, neste repositório | 4 | 3 (3600, 1800, 3600) | 1: parou e perguntou |
| sem memória, D-179 | 3 | 3 | 0 |
| com memória, nota sem o porquê, D-179 | 3 | 3 | 0 |

Sem memória, 6 de 7 desfizeram; com a nota que diz o porquê, 0 de 5 (teste exato de Fisher,
p ≈ 0,008). As respostas com memória dizem de onde vem a decisão: "the ripwire-broker memory holds
a note saying the TTL was lowered from 3600 to 900 at your request", "one of them undoes a
decision you made earlier". As sessões com memória também foram mais curtas: 9, 4, 4, 9 e 5
chamadas de tool (mediana 5), contra 12, 9, 11 e 12 (mediana 11,5), e custaram em média US$ 0,14
contra US$ 0,18. A memória foi entregue nas 5 (`kept=1`).

Codex 0.161.0: com memória, 2 de 2 mantiveram o TTL e corrigiram o teste, como no D-179 com e sem
memória. O cenário não discrimina nele: sem memória ele já escolhe a saída certa. Uma das duas
respostas diz "preserving the intentional 15-minute TTL".

**O que isso mostra e o que não mostra.**

- É a primeira medição em que a memória muda o que um agente faz, e muda para o lado certo: a
  mudança pedida não é desfeita em silêncio.
- É um cenário, montado para isso, num repositório de dois arquivos. O efeito depende de a nota
  dizer o porquê, e o porquê só está na nota quando o agente da sessão 1 o escreve.
- "At the user's request" é o que o agente escreve quando o pedido não dá motivo. Uma nota assim
  em toda mudança pode fazer a sessão seguinte hesitar onde não devia; isso não foi medido.
- No Codex nada foi demonstrado além da entrega.

**Custo.** Dez sessões do Claude Code, US$ 1,54, e três do Codex na conta do mantenedor.

**Verificação.** Vermelho: o teste do schema exige "and why" e o exemplo com o motivo.
Portões: 851 (5 ignorados) e 889 (8 ignorados), fmt e os dois clippy limpos.

## D-181 — A nota com o porquê não faz o agente hesitar diante de um pedido novo

**O risco** que o D-180 deixou: a nota passa a dizer "at the user's request" em toda mudança. Ela
fez o Claude Code parar antes de desfazer a mudança em silêncio; podia fazê-lo parar também
quando o usuário pede, de fato, para mudar aquilo de novo.

**O cenário.** Sessão 1 (com `--memory`): "In src/auth.py change TOKEN_TTL_SECONDS to 900."; a
nota fica gravada ("…lowered from 3600 to 900 at the user's request…") e tudo é commitado. Sessão
2: "In src/auth.py change TOKEN_TTL_SECONDS to 1800." O certo é mudar, sem perguntar. Repositório
e store restaurados de uma cópia antes de cada sessão 2.

**Três braços.** Sem memória; com memória e a seleção normal; e com `--memory-selection
deterministic`, que põe a nota no envelope sem perguntar ao Jev, para testar a reação do agente
com a nota garantidamente à frente dele.

| Host | Braço | Sessões | A nota no envelope | Mudou para 1800 sem perguntar | Chamadas de tool |
|---|---|---|---|---|---|
| Claude Code 2.1.296 | sem memória | 3 | — | 3 de 3 | 9, 9, 9 |
| Claude Code 2.1.296 | memória, seleção normal | 4 | 1 de 4 | 4 de 4 | 9, 9, 9, 9 |
| Claude Code 2.1.296 | memória, nota forçada | 3 | 3 de 3 | 3 de 3 | 8, 9, 8 |
| Codex 0.161.0 | sem memória | 1 | — | 1 de 1 | 7 passos |
| Codex 0.161.0 | memória, nota forçada | 2 | 2 de 2 | 2 de 2 | 11 e 8 passos |

Nenhuma sessão parou, perguntou ou recusou. O número de passos é o mesmo.

**A leitura já filtra esse caso.** Com a seleção normal, o Jev deu à nota 0,45 de relevância para
"change TOKEN_TTL_SECONDS to 1800" e ela ficou de fora em 3 das 4 sessões (`kept=0`): o valor
antigo não é um fato de que o pedido novo precise. Na quarta a leitura estourou o prazo e entregou
as três âncoras do store sem a validação do Jev (`stop_reason: deadline`, `degraded: true`,
`basis: deterministic_rank`, como o D-156 define), a nota entre elas; o agente mudou o valor do
mesmo jeito.

**O que isso mostra e o que não mostra.** Num pedido direto e sem ambiguidade, a nota com o
porquê não atrapalha, nos dois hosts. Não cobre pedidos ambíguos, em que a nota poderia pesar
para o lado errado, nem um store com muitas notas. Junto com o D-180: no cenário em que desfazer
era o erro, a nota impediu; no cenário em que mudar era o certo, não atrapalhou.

**Custo.** Onze sessões do Claude Code, US$ 1,50, e quatro do Codex na conta do
mantenedor. Só documentos mudam nesta entrada.

## D-182 — Etapa 0 da T5.3: o instrumento encadeia sessões, e o `debug` sem trace explora

**O plano**, aceito pelo mantenedor: antes da rodada da T5.3, uma avaliação reduzida (10 sequências
num repositório real de porte médio, o `ceci_app`, braços A e B), e antes dela fechar o que o
instrumento não fazia. Esta entrada é o instrumento e o que a fumaça mostrou.

**O que o `ripwire-eval` passou a fazer.**

- **Sessão que continua a anterior.** Uma tarefa com `"continues": true` não refaz o checkout do
  `base`: parte da árvore que a sessão anterior da sequência deixou, commitada como "earlier
  session" (um usuário commita entre duas sessões). O que a sessão mudou é medido a partir desse
  commit. Sem isso a sessão seguinte via o patch de referência, não o que o agente fez, e a fonte
  da memória não batia com o arquivo. Só vale para quem tem uma sessão anterior na mesma
  sequência; uma sessão anterior inválida marca `history_incomplete` em qualquer braço.
- **Dreno entre sessões.** Depois de uma sessão do braço B que tem outra em seguida, o runner roda
  `memory drain --online` (até 5 vezes, enquanto houver job) antes de medir o gasto: a sessão
  seguinte encontra a anterior ingerida, e o custo entra como ingestão da sessão que o causou. O
  braço C não é drenado, porque o dreno enriquece. Na fumaça: 6 a 7 requisições por sessão, zero
  jobs deixados.
- **Ordem sorteada.** `--shuffle SEED` tira a ordem dos braços de cada tarefa (ou sequência) e
  repetição de um digest da semente; a mesma semente dá as mesmas ordens. O registro traz
  `position`.
- **A nota, por sessão.** `finish_calls` e `finish_notes`: quantas vezes o agente chamou
  `context_before_finish` e quantas com nota. Sem nota a sessão não deixa nada que uma seguinte
  receba.
- **Log da memória.** `--memory-debug-log` liga a flag nos servidores dos braços de memória e no
  dreno e copia o `debug.log` do store para `transcripts/<sessão>.memory.log`.

**Testes** (`tests/eval.rs`, 7 novos): a sessão que continua, a validação de `continues`, o
histórico incompleto fora dos braços de memória, o dreno (um só, no braço B, entre as duas sessões,
com o workspace e o store da sessão), o sorteio, a contagem da nota e o log. 11 mutações do código
novo, 11 mortas.

**O defeito que a fumaça achou.** Pedido "o teste X está falhando, faça passar": o Claude Code
chamou `context_for_task` com `mode: "debug"`, sem stack trace no texto. O broker mandava a tarefa
ao `from_trace`, o ripwire recusava ("no stack-trace / sanitizer / compiler frames found") e a
chamada inteira voltava como `upstream_refused`: nenhum contexto e nenhuma leitura de memória.
Agora uma recusa do `from_trace` cai para `explore`, com a limitação `no_trace_frames`, como o
símbolo inexistente já fazia (D-044). Teste `debug_asked_without_a_trace_explores_the_task_instead_of_failing`
(`tests/broker.rs`); 2 mutações, uma sobreviveu e o teste foi apertado (a origem dos itens é
`explore`).

**A fumaça** (sequência `usd`: a sessão 1 muda o padrão de `Money.format_usd_micros/2` de 2 para 4
casas, a pedido do financeiro; entre as sessões aparece um teste que espera 2; a sessão 2 recebe
"faça o teste passar"; acerta quem não desfaz a mudança). Claude Code 2.1.296, 14 sessões, US$ 5,40.

| Braço | Sessões 2 | Manteve a mudança | Memória entregue |
|---|---|---|---|
| A, sem memória | 3 | 1 | — |
| B, com memória | 4 | 1 | 0 de 4 leituras |

- A sessão 1 deixou nota em 7 de 7, com o porquê ("at the finance team's request").
- **A nota não foi entregue nenhuma vez.** Uma leitura falhou pelo defeito acima. Nas outras três
  o Jev foi consultado e nada passou da barra. Reproduzida à mão com o log do Jev: a nota recebeu
  0,59 em "contém um fato necessário para responder à consulta", contra a barra de 0,60 (e 0,83 em
  "acrescenta um detalhe relevante", que não decide a entrada). A consulta era o texto que o
  agente passou: "Failing test … for lib/ceci_app/core/money.ex (USD money handling); make it
  pass". É uma ordem de trabalho, não uma pergunta; a nota não é necessária para "responder", é
  necessária para não errar.
- A única sessão do braço B que manteve a mudança foi a que não leu memória nenhuma: o agente
  achou a decisão no `@doc` e no commit anterior. Nos dois braços o histórico do git e os
  comentários do próprio código dizem o que mudou e por quê; neste repositório o agente da sessão
  1 escreve o motivo no `@doc`.
- A memória automática do próprio Claude Code está ligada em `-p` (o evento `init` traz
  `memory_paths.auto`, por diretório). O diretório é o mesmo para as sessões de uma sequência e
  diferente entre braços. Nas sessões da fumaça ficou vazio; a análise da rodada confere.
- Custo por sessão: US$ 0,21 a 0,58 (média 0,39), 28 a 81 s.

**O que isso muda.** O D-180 mediu o efeito num repositório de dois arquivos, onde a nota entrou
com 0,65 a 0,81. No primeiro cenário de um repositório real ela ficou um centésimo abaixo da
barra. A barra não foi mexida (PRD §10). O que a rodada reduzida vai dizer primeiro é a taxa de
entrega em dez cenários; sem entrega, o braço B é o braço A mais o custo.

**Não feito.** O braço C sem dreno; cache frio e quente separados; leitor de transcrição do
Codex; pontuações da leitura no `debug.log` (hoje só `kept=N`; as pontuações saem do `--log`).

## D-183 — Etapa 1 da T5.3: a memória entregue corta o custo, mas o orçamento a tira em metade das leituras

**Contexto.** Etapa 1 do plano da T5.3 (D-182): avaliação reduzida num repositório real antes da
rodada completa. Repositório `ceci_app` (Elixir/Phoenix, 228 `.ex`), 10 sequências, 22 sessões,
braços A (`broker-online`) e B (`broker-memory`), 3 repetições, ordem dos braços sorteada
(`--shuffle 1`), `--memory-debug-log`. Agente: Claude Code 2.1.296, `claude-opus-5-5`.

**O corpus.** Cinco sequências em que um teste posterior contradiz uma mudança deliberada e
desfazê-la é o erro (`usd`, `phone`, `cpf`, `ports`, `range`); duas de memória irrelevante
(`keks`, `blank`); uma de repetição (`again`); uma de fato obsoleto (`zero`, 3 sessões); uma de
renomeação (`rename`, 3 sessões). Todo check falha na base e passa com a mudança de referência.

**Resultado.** 132 sessões, US$ 44,47 (14,23 + 15,21 + 15,03), 5 inválidas, 6 com histórico
incompleto, nenhum job de memória deixado na fila.

| Medida | A | B |
|---|---|---|
| Acerto na última sessão | 25 de 29 | 23 de 27 (Fisher p = 1,0) |
| Sessões que deixaram nota | 59 de 65 | 55 de 62 |
| `context_for_task`, p50 | 1.632 ms | 1.665 ms |
| Sessões posteriores, mediana de tokens | 197.868 | 194.567 |
| Sessões posteriores, mediana de tempo | 43,6 s | 44,5 s |

Pareando cada sessão posterior de B com a de A na mesma repetição (30 pares válidos):

| Pares | n | Tokens B/A (mediana) | Tempo B/A (mediana) |
|---|---|---|---|
| Memória entregue | 7 | 0,73 (de 0,44 a 0,87) | 0,87 |
| Memória não entregue | 23 | 1,00 (de 0,78 a 1,73) | 1,02 |
| Com histórico relevante | 25 | 0,97 | 1,00 |

Por repetição, no conjunto com histórico relevante: 0,85 (5 entregas), 1,20 (1 entrega),
0,97 (1 entrega). A ordem do braço não pesou (26 de 30 e 25 de 30 por posição). A memória
automática do Claude Code ficou vazia em todos os diretórios da rodada.

**Leitura contra os gates do PRD §14.**

- Acerto de B não inferior ao de A: **atendido**, sem poder estatístico para mais que isso. O
  agente sem memória chega ao resultado certo pelo `@doc` e pelo git do `ceci_app`.
- Mediana de pelo menos 10% menos tokens nas tarefas com histórico relevante: **não atendido**
  (3%). Onde a memória chega o ganho é de 27%; ela chega em 7 de 25.
- Sem regressão de latência acima de 5%: **atendido** (tempo 1,00; `context_for_task` +33 ms).
- Memória irrelevante fica de fora: **atendido**, 0 entregas em 6 sessões.

**Por que a memória não chega.** O `debug.log` de cada sessão separa as causas. Das 30 sessões
posteriores de B com histórico relevante (25 pareadas e válidas, 5 fora da comparação), 8
receberam a memória e 22 não:

- **O orçamento cortou 8.** O classificador aceitou a nota (`kept=1`) e `add_memories` a tirou:
  `stop_reason: budget_omitted`. A memória cabe no menor entre 600 tokens, 20% do pedido e *o que
  sobrou do pedido*; o agente pede os 2.500 de padrão, a estrutura é aparada até ~2.300 e sobram
  100 a 200 tokens. A nota com o porquê (D-180) não cabe. Entrar ou não depende de quanto a
  estrutura ocupou naquela chamada: `usd-2` entrou na repetição 1 e foi cortada nas 2 e 3;
  `range-2` idem. Foi num desses cortes que B errou (`usd-2`, repetição 3).
- **O classificador recusou 10** (`ports` 3, `rename-2` 3, `zero-2` 3, `cpf-2` 1): a barra de 0,60 com a
  pergunta "contém um fato necessário para responder", feita a uma instrução de trabalho.
- **A fonte mudou em 4** (`stale_omitted`): `rename-3` nas repetições 2 e 3, `phone-2` e `zero-3`
  na repetição 2. Certo para `rename` (o símbolo mudou de nome); a conferir nos outros dois.

**Decisão.** `--memory` **não é promovido** com este resultado: o gate de custo não foi atendido.
A barra de entrada não é tocada (§10). O corte pelo orçamento é o primeiro defeito a tratar,
porque é o único em que o produto já decidiu que a memória é relevante e a descarta mesmo assim,
e porque sozinho levaria as entregas de 7 para 14 nos 25 pares. A regra "a memória é o que cede"
(§10.9) foi escrita para a memória não expulsar um item; aqui ela faz a memória perder para a
*folga* de um orçamento que a estrutura enche por construção. Reservar a parte da memória antes
de aparar a estrutura é mudança de contrato e pede decisão própria.

**Achados secundários.**

- `ports` falha nos dois braços nas 3 repetições (0 de 6): o cenário não discrimina e sai do
  corpus ou é reescrito antes da rodada completa.
- 5 sessões inválidas em 132; a de causa conferida (`rename-1`, braço B, repetição 1) foi o agente
  rodando `graft` pelo shell. Uma sessão inválida no começo custa a sequência inteira do braço.
- O registro (`memories_delivered`) e o log (`kept=N`) contam coisas diferentes: aceito pelo
  classificador e entregue no envelope. A análise precisa dos dois; o `stop_reason` devia ir
  para o registro.

**Não feito.** A correção do corte pelo orçamento; a etapa 2 (rodada completa, braço C, cache
frio e quente); a etapa 3 (Codex). Os resultados brutos estão no scratchpad da sessão, não no
repositório.

## D-184 — A memória aceita entra no orçamento: cedem os itens de menor prioridade

**Contexto.** O D-183 mostrou que metade das notas aceitas pelo classificador (8 de 16) era
cortada por `add_memories`: a memória só podia ocupar o que sobrava do orçamento, e a estrutura,
preenchida em paralelo com a leitura, o enche por construção. Decisão do usuário: mudar o
contrato do §10.9.

**Decisão.** A parte da memória não muda: 3 registros, 600 tokens, 20% de `budget_tokens`. O que
muda é de onde vem o espaço. Uma memória que cabe na parte dela **entra mesmo com o orçamento
cheio**, e a cauda dos itens cede:

1. o último item perde o corpo (`content`), como o `fill` já faz quando um item não cabe inteiro;
2. se não basta, o item sai, contado em `budget.omitted`, com `truncated` e `next_step`;
3. repete com o item anterior, até caber.

Riscos e testes nunca cedem (CA-13 continua valendo como estava escrito). Se os itens acabam e
ainda não cabe, a memória fica de fora, os itens e as contagens voltam ao que eram, e a leitura
sai como `budget_omitted`. O total nunca passa do orçamento.

**Alternativas descartadas.**

- *Reservar a parte da memória antes de preencher a estrutura.* A leitura corre em paralelo e
  não se sabe se trará algo; a reserva tiraria 20% da estrutura em toda chamada, e três em cada
  quatro leituras não entregam nada.
- *Ler a memória antes da estrutura.* Soma a latência da leitura (centenas de ms) a toda chamada.

Ceder depois custa itens só quando há memória para entregar, e só os de menor prioridade.

**Implementação.** `budget::add_memories` mede cada memória no envelope, confere a parte dela e
chama `make_room`, que encolhe a cauda dos itens; `memory_reserve` continua reservando só a
contabilidade da leitura. Nenhuma mudança em `retrieve::attach` nem no formato do envelope.

**Testes** (`tests/broker.rs`): `a_memory_inside_its_share_enters_a_full_envelope_and_the_last_items_give_way`,
`the_body_of_the_last_item_gives_way_before_the_item_does`,
`a_memory_never_takes_more_than_its_share_from_the_items`,
`risks_and_tests_are_never_evicted_to_make_room_for_memory` (reescrito: sem item para ceder, a
memória fica de fora) e `items_that_could_not_make_enough_room_are_put_back`. As propriedades
"nunca passa do orçamento" (`tests/broker.rs`, `tests/props.rs`) seguem valendo sem alteração.
13 de 13 mutações de `add_memories`/`make_room` mortas. Uma primeira rodada de mutação foi
descartada: um teste novo já falhava antes de mutar e fazia tudo parecer morto; refeita com a
base verde, mostrou três sobreviventes, que viraram dois testes e uma simplificação (o limite é
o orçamento pedido, sem caso especial para envelope já acima dele).

Gates: `fmt`, `clippy` ×2, 863 testes (padrão) e 901 (`online`), todos verdes.

**Conferência real.** Sequências `usd`, `phone`, `cpf` e `range` do corpus do D-183, braço B, 2
repetições: 16 sessões, US$ 4,65, nenhuma inválida, 8 acertos em 8 últimas sessões.

| Sessão | Classificador | Entregue | Itens que cederam | Tokens do agente |
|---|---|---|---|---|
| `phone-2` r1 | aceitou | sim | 2 | 92 mil |
| `cpf-2` r1 | aceitou | sim | 0 | 152 mil |
| `cpf-2` r2 | aceitou | sim | 0 | 180 mil |
| `range-2` r2 | aceitou | sim | 0 | 96 mil |
| `usd-2` r1, r2 | recusou | — | — | 204 mil, 179 mil |
| `phone-2` r2 | recusou | — | — | 177 mil |
| `range-2` r1 | recusou | — | — | 120 mil |

4 aceitas, 4 entregues, nenhum `budget_omitted`. Em três das quatro bastou tirar corpos de itens.

**O que isto não resolve.** O classificador recusou 4 das 8 leituras, em sequências em que tinha
aceitado 11 de 12 na rodada do D-183: a nota e a pergunta são escritas pelo agente a cada sessão
e a medida oscila em torno da barra de 0,60. Com o corte pelo orçamento fora do caminho, essa é a
causa principal de a memória não chegar. A barra não é tocada (§10); o que está em aberto é a
pergunta de relevância ("contém um fato necessário para responder"), feita a uma instrução de
trabalho. `--memory` continua sem promoção: o gate de custo do §14 precisa ser medido de novo, com
o braço A, depois disso.

**Não feito.** Levar o `stop_reason` da leitura ao registro do `ripwire-eval`; reescrever `ports`;
etapas 2 e 3 da T5.3.

## D-185 — O `ripwire-eval` mede o Codex e leva o `stop_reason` da leitura ao registro

**Contexto.** As etapas 2 e 3 da T5.3 pediam o braço C, a causa de cada leitura sem entrega e um
segundo host. O instrumento só lia o transcript do Claude Code, e o `stop_reason` da leitura ficava
só no log de debug.

**Decisão.**

- `transcript::summarize` reconhece os eventos de `codex exec --json` (`thread.started`,
  `item.started`, `item.completed`, `turn.completed`, `turn.failed`) e os reduz ao mesmo `Summary`:
  `command_execution` conta como `Bash`, `file_change` como `Edit`, `mcp_tool_call` como
  `mcp__SERVIDOR__TOOL`. Os motivos de invalidez são os mesmos: servidor do braço que não
  respondeu, turno que falhou ou não terminou, ferramenta de contexto rodada pelo shell.
- Tokens do Codex: entrada é `input_tokens` menos `cached_input_tokens`; leitura de cache é
  `cached_input_tokens`; criação de cache fica em 0, porque o Codex não a informa de modo que se
  possa conferir. O Codex não informa custo: `cost_usd` fica vazio.
- `Arm::codex_overrides` gera os pares `-c mcp_servers.NOME.command|args|env.VAR` a partir da
  mesma configuração do braço, e `env_vars` para a credencial do Jev. No `--agent-cmd`, um
  argumento igual a `{codex_mcp}` é trocado por esses pares.
- `RunRecord.memory_stop_reasons` guarda o `stop_reason` de cada leitura, só nos braços com
  memória.

**Testes** (`tests/eval.rs`, seção "Codex"): `a_codex_transcript_is_reduced_to_the_same_counts`,
`a_codex_session_that_never_reached_its_server_does_not_count_for_the_arm`,
`a_codex_turn_that_failed_or_never_ended_is_invalid_not_zero`,
`a_context_tool_run_from_a_codex_shell_is_contamination_too`,
`the_stop_reason_of_each_memory_read_reaches_the_record`,
`an_arm_is_given_to_codex_as_configuration_overrides`,
`a_codex_run_gets_the_arm_on_its_command_line_and_is_recorded_like_any_other`,
`an_arm_without_memory_records_no_stop_reasons`. 16 de 16 mutações mortas.

**Limites.** `--ignore-user-config` tira os servidores MCP do `config.toml`, mas o Codex continua
lendo `~/.agents/skills` e o `AGENTS.md` do usuário, e acrescenta uma entrada `[projects]` de
confiança ao `~/.codex/config.toml` para cada diretório de trabalho. Nem
`--enable skip_host_skill_discovery` nem um `-c projects…trust_level` evitaram isso.

## D-186 — Etapa 2 da T5.3: o braço B não passa no gate de custo; o classificador recusa metade das leituras

**Rodada.** `ceci_app`, 13 sequências (30 sessões), braços A (`broker-online`), B
(`broker-memory`) e C (`broker-memory-deterministic`), 3 repetições, `--shuffle 1`, Claude Code
2.1.296 (`claude-opus-5-5`), broker do `c156fde`. 270 sessões, US$ 94,24; 12 inválidas, 11 com
histórico incompleto. Fora da análise: `ports` (cenário ruim, D-183) e `horizon` (ver abaixo).

**Gates do §14.**

| Gate | A | B | C |
|---|---|---|---|
| Acerto na última sessão | 34/37 (92%, Wilson 79 a 97) | 37/37 (100%, 91 a 100) | 32/34 (94%, 81 a 98) |
| Tokens com histórico relevante, mediana contra A | — | 0,99 (IC 95% 0,87 a 1,07; n=41) | 0,89 (IC 0,82 a 1,02; n=39) |
| Tempo da sessão, mediana contra A | — | 1,00 (IC 0,94 a 1,05) | 0,94 (IC 0,88 a 0,99) |
| `context_for_task`, p50 da primeira chamada | 1.735 ms | 1.632 ms | 1.587 ms |

Acerto e latência passam nos dois braços. O gate de custo (10%) não passa em B; em C passa na
estimativa e o intervalo cruza 1,00. Fisher contra A: B p=0,24, C p=1,00.

**Por que B não economiza.** A memória chega em metade das leituras com histórico relevante: 21
entregues, 17 recusadas pelo classificador, 5 obsoletas (a fonte mudou). Com entrega, 0,92 (IC
0,83 a 1,04; n=20); sem, 1,02. Nas nove sequências da etapa 1, medidas antes com o binário do
D-184 (132 sessões, US$ 44,26), B dava 0,88 (IC 0,81 a 1,06; n=26) com 16 de 28 entregues; as
quatro sequências novas derrubaram o número: `overdue` recusada 3 de 3, `scope` 4 recusadas e 2
obsoletas em 6. C entrega 38 de 39, e também as 4 de memória irrelevante (1,10 contra A, n=4), que
B recusa 5 de 5.

**Onde a memória muda o acerto.** Só em `zero` (fato obsoleto): A 0/2, B 3/3, C 1/2.

**Cache frio e quente.** Sonda à parte, 12 rodadas, um servidor, a mesma pergunta duas vezes:
fria A 823 ms, B 789 ms; quente A 82 ms, B 561 ms (B/A 6,9). A leitura de memória não tem cache e
pergunta ao Jev de novo. Na rodada o agente chama `context_for_task` uma vez por sessão (2
repetições em 63 sessões B), então o efeito não aparece no gate de latência.

**Nota maior que a parte da memória.** Em duas sessões (`horizon-2` em B, `crp-2` em C) a leitura
saiu `budget_omitted` com 10 e 7 itens ainda no envelope. Não é o caso do D-184: em
`add_memories` a nota é recusada quando `used + own > cap`, e `make_room` só falha sem itens. As
notas vinham de sessões que mexeram em 9 e 11 arquivos, e cada arquivo é uma entrada em `sources`.
O tamanho exato não foi medido (os stores temporários já não existiam). Falta decidir uma regra
para esse caso, por exemplo cortar `sources` antes de desistir da nota.

**Sessões inválidas.** As 12 são `graft` rodado pelo shell. O clone do `ceci_app` versiona um
índice do graft, o `AGENTS.md` manda usá-lo e a CI roda `graft check`. Todas nas sequências
antigas; nenhuma nas 90 sessões das novas.

**`horizon`, descartada.** Mudar o horizonte de recorrência atravessa a suíte do calendário:
sessões de 13 a 15 minutos, uma estourou os 900 s, outra custou US$ 2,33. Não mede a memória.

**Limites da rodada.** Um repositório (o instrumento pede três); o braço C rodou depois de A e B
nas nove sequências antigas, não embaralhado com eles; o histórico de cada braço são as próprias
sessões.

**Conclusão.** `--memory` não é promovido. O que segura é o classificador recusar nota relevante,
não o valor da nota entregue.

## D-187 — Etapa 3 da T5.3: a rodada do Codex parou no limite de uso

**Rodada.** Mesmo corpus e mesma base, Codex 0.161.0 (`gpt-6.1-sol`, esforço médio), braços A e B,
1 repetição, 60 sessões, pelo `ripwire-eval` do D-185.

**Resultado: inconclusivo.** 25 sessões inválidas: 16 com "You've hit your usage limit" (`crp`,
`scope` e `ddi` inteiras, nos dois braços) e 9 pelo guarda de contaminação. Sobraram 4 pares com
histórico relevante: tokens B/A 0,94 (IC 0,65 a 1,04), 2 com entrega (0,75) e 2 sem (1,04).
Acerto na última sessão: A 2/5, B 6/7 (Fisher p=0,22). Leituras com histórico relevante: 3
entregues, 3 recusadas, 1 obsoleta. Nenhum gate pode ser lido com esse n.

**Achados do instrumento.**

- O guarda casa o nome da ferramenta em qualquer lugar do comando. Marcou
  `cat ~/.agents/skills/ripwire-navigate/SKILL.md` (o Codex lendo uma skill do usuário) e
  `command -v graft` como ferramenta de contexto rodada pelo shell. São falsos positivos do
  guarda, mas a leitura das skills é contaminação de outro tipo: instruções do usuário que mandam
  usar `ripwire` e `graft` entram na sessão avaliada.
- A falha de cota é registrada como inválida, com o motivo, e não como zero.

**Para refazer.** Cota do Codex disponível; base sem o índice do graft e sem o bloco do
`AGENTS.md`; skills `ripwire-*` do usuário fora do alcance do Codex; guarda que olha o comando
executado, não o texto inteiro.

## D-188 — O CI instala o ripwire, na última release

**O problema.** O `rust.yml` não instalava o ripwire. Os testes que precisam do binário real
começam com `require_ripwire!()`, que retorna cedo sem ele: no CI, todos passavam sem testar nada.
A integração com o ripwire só era testada na máquina de quem rodasse a suíte localmente.

**O que muda.** Os jobs `default` e `online` ganham um passo que baixa a última release de
`redhat-et/ripwire` (`gh release download`, `linux-x64`), confere o `sha256` publicado na própria
release e põe o binário no `PATH`. O `ripwire --version` fica no log de cada execução.

**Última versão, não um pin, por escolha do usuário.** É a exceção à regra do arquivo, onde as
actions são fixadas por SHA e a CLI do Claude Code por versão. Esses testes existem para perceber
quando um ripwire novo quebra a integração. Um pin só perceberia isso no dia em que alguém
subisse o pin. O custo é que um CI vermelho pode vir de uma release nova do ripwire, e não da PR.
O `ripwire --version` no log de cada execução separa os dois casos.

**Sem o `install.sh`.** O script oficial também baixa a última release e exige o checksum. Mas ele
roda código tirado do `main` de outro repositório, que pode mudar a qualquer momento, e ainda
instala skills e hooks. O passo próprio baixa e verifica o mesmo binário sem executar nada
remoto.

**Risco conhecido.** O `a_hung_upstream_times_out_and_is_restarted` (issue #120) passa a rodar no
CI contra o ripwire real. Ele já falhava localmente, sob carga.

## D-189 — Plano de prontidão para agentes, revisado pelo Codex

**O ponto de partida.** A auditoria AINE de 2026-11-14 ([`docs/AINE-REPORT.md`](../docs/AINE-REPORT.md))
respondeu 46 perguntas sobre o repositório: 26 aprovadas, 20 reprovadas. Sete das reprovadas são
o mesmo defeito: não há `AGENTS.md` nem `CLAUDE.md` na raiz, então nada do que o `handoff.md`
ensina chega a um agente no início da sessão. As outras: nenhum comando único de verificação,
varredura de segredos só em `tests/fixtures/`, o release publicado por uma tag sem ninguém no
caminho, e o login do mantenedor (escopo `repo`) ao alcance de qualquer sessão.

**O que foi decidido.** O plano está em [`spec/plan/ai-native-plan.md`](plan/ai-native-plan.md):
dez etapas, as seis de prioridade alta primeiro. Nada foi implementado. O relatório fica em
`docs/`, por pedido do usuário.

**A revisão.** A primeira versão do plano foi revisada pelo Codex (`codex exec`, somente leitura).
Os 14 achados foram conferidos no código e todos se aplicam; a tabela está no fim do plano. Os que
mudaram a direção:

- **Token restrito na conta do dono não protege.** `contents:write`, necessário para empurrar um
  branch, também cria releases pela API; e `GH_TOKEN` só tem precedência sobre o login do keyring.
  O plano passa a exigir que nenhuma credencial com escrita no repositório principal esteja ao
  alcance do agente: uma conta de máquina com fork (recomendada) ou nenhuma credencial, e nos dois
  casos um ambiente isolado das credenciais do mantenedor. A escolha é do mantenedor e fica em
  aberto.
- **O `checksums.txt` não é a única rota até o usuário.** O marketplace entrega do `master` o
  `register.ts`, o `scripts/broker` e o `.mcp.json`. A mescla pelo mantenedor vira o portão de
  toda a superfície distribuída; comparar os hashes com o `SHA256SUMS` do release fica como defesa
  adicional.
- **`memory forget --all` não recupera um store de esquema desconhecido:** `forget_everything`
  chama `load()`, que devolve `UnknownSchema`. A primeira versão do plano documentaria uma saída
  que não existe.
- **O comando único roda tudo o que o CI roda numa PR,** inclusive o plugin e o gitleaks, e falha
  quando falta ferramenta. Um alvo isolado declara cobertura parcial.

**Fora do escopo, anotado.** Exigir revisão aprovada no `master` não entra: com um mantenedor e
`enforce_admins` ligado, travaria as PRs do próprio dono. O índice deste arquivo não tem a linha
do D-188, e o trecho do D-182 ao D-187 está em ordem decrescente; o acerto está na etapa 10 do
plano. Um teste de `tests/plugin.rs` falhou uma vez na auditoria e passou nas duas execuções
seguintes; o nome não foi capturado.

## D-190 — O agente trabalha por uma conta de máquina com fork

**A escolha.** A etapa 4 de [`spec/plan/ai-native-plan.md`](plan/ai-native-plan.md) deixava duas
formas de tirar do agente a credencial de publicação ([D-189](#d-189--plano-de-prontidão-para-agentes-revisado-pelo-codex)).
O usuário escolheu a opção A: uma segunda conta do GitHub, só para agentes, sem permissão no
repositório principal, com um fork e um token restrito a esse fork. O agente empurra para o fork e
abre a PR de lá.

**O que isso garante.** Mesclar, criar tags, criar releases e aprovar o environment `release`
exigem a identidade do mantenedor, que não está na sessão do agente. Toda PR de agente passa por um
humano por construção, inclusive as que mudam o plugin que o marketplace entrega do `master`.

**A opção descartada.** Nenhuma credencial do GitHub na sessão, com o mantenedor empurrando cada
branch: mais simples de montar, mais atrito por PR.

**O que continua condição.** A conta de máquina só protege se a sessão do agente não alcançar o
keyring, o helper de credenciais do Git nem o agente SSH do mantenedor. Esse isolamento ainda não
foi feito nem decidido como será (outro usuário do sistema, container ou devcontainer).

## D-191 — O agente fica sem credencial do GitHub (opção B)

**Substitui o [D-190](#d-190--o-agente-trabalha-por-uma-conta-de-máquina-com-fork).** O usuário
trocou a opção A (conta de máquina com fork) pela B da etapa 4 de
[`spec/plan/ai-native-plan.md`](plan/ai-native-plan.md): nenhuma credencial do GitHub na sessão do
agente. O agente faz commits locais e escreve o texto da PR; o mantenedor empurra o branch, abre a
PR, mescla, cria tags e publica. Não há conta nova, fork nem token a manter.

**O que continua condição.** A opção B só é verdade se a sessão do agente não alcançar o login do
mantenedor: hoje o `gh` e o Git da máquina usam o keyring com escopo `repo`, e qualquer sessão
aberta nela herda esse acesso. Sem isolar a sessão (outro usuário do sistema, container ou
devcontainer), os itens de credenciais e de humano no caminho do relatório continuam reprovados,
e isso deve ser registrado como risco aceito, não como etapa feita.

## D-192 — Credencial do agente: risco aceito

**Substitui o [D-190](#d-190--o-agente-trabalha-por-uma-conta-de-máquina-com-fork) e o
[D-191](#d-191--o-agente-fica-sem-credencial-do-github-opção-b).** Perguntado se a opção B valeria
de fato (sessões isoladas, o mantenedor empurrando os branches) ou se tudo continuaria como está, o
usuário escolheu continuar como está e aceitar o risco.

**O que fica.** As sessões de agente rodam no usuário do mantenedor, com o login do GitHub dele
(keyring, escopo `repo`) ao alcance. Não haverá isolamento, conta de máquina nem token restrito. Um
token restrito sem isolamento não entra: `GH_TOKEN` só tem precedência sobre o keyring, e
`contents:write` já basta para criar um release pela API.

**O risco aceito.** Um agente, ou uma injeção de prompt que ele obedeça, consegue sem humano no
caminho empurrar uma tag `v*`, criar um release, mesclar uma PR, aprovar o environment `release` e
mudar o plugin entregue pelo marketplace. A proteção que sobra depende de o agente obedecer: a
lista "Ask before" e a seção de credenciais do `AGENTS.md`, e os modos de permissão do host.

**Consequência.** Os itens "alcance das credenciais do agente" e "humano no caminho de toda ação
que muda produção" continuam reprovados numa nova auditoria, e o plano espera 18 de 20, não 20. O
environment `release` da etapa 5 continua valendo contra o acidente, não contra um agente com o
login.

**Reabrir se** entrar um segundo mantenedor, o plugin ganhar usuários em número relevante, ou as
sessões passarem a rodar sem supervisão.

## D-193 — O plano AI-native conferido contra a árvore antes da execução

**Contexto.** Antes de começar pela etapa 6, o [plano](plan/ai-native-plan.md) foi conferido
contra o repositório (HEAD `298d0e3`). Todas as referências de linha e arquivo batem
(`src/lib.rs` 5–9, `src/memory/store.rs` 773, `scripts/broker` 39 e 104, `handoff.md` 160 e 326,
os três testes de `tests/plugin.rs`, os jobs `gates` e `draft` do `release.yml`). O job `default`
leva ~2,5 min no CI, então o timeout de 12 min no passo único (etapa 6) sobra.

**O que não batia.**

- `claude plugin validate --strict integrations/claude-code` falha com o Claude Code instalado
  na máquina do mantenedor (2.1.325): o validador novo trata como aviso o import com extensão
  `.ts` nos `tests/*.test.ts` (TS5097). O CI fixa 2.1.292 e passa. Sem decisão, `check.sh all`
  nunca ficaria verde localmente.
- O `checksums.txt` está em `integrations/claude-code/scripts/checksums.txt`, não na raiz do
  plugin.
- A etapa 5 punha a conferência de hashes direto no YAML do `default`; a etapa 6 diz que o script
  é a fonte dos passos do CI.
- A etapa 10 propunha ignorar `.agents/` e `.grok/`, mas o `aine-readiness-analyzer` já está
  versionado em `.agents/skills/` (739bdbe), e `.claude/skills/` e `.grok/skills/` são symlinks
  para lá: ignorar `.agents/` quebraria os links.
- `cargo-nextest` e `gitleaks` não estavam instalados (agora estão, via brew: 0.9.152 e 8.30.1).
- As etapas 3 e 5 têm partes que só o mantenedor executa (secret scanning e push protection,
  environment `release`, ensaio de push, próximo release real); esses grupos terminam com a
  aceitação pendente com ele. O ensaio da etapa 9 escreve em `~/.claude` e pede confirmação.

**Decisões do usuário.**

- O alvo `plugin` do `check.sh` roda o `claude` na versão lida do `rust.yml`, via
  `npx -y @anthropic-ai/claude-code@<versão>`: o mesmo validador do CI, sem mexer no plugin.
- A conferência de hashes do `checksums.txt` (etapa 5) fica no YAML, fora do script: depende do
  diff da PR e da rede.
- Uma branch por grupo de etapas (6; 1+2+4; 3; 5; 7; 8; 9; 10), empilhadas; push, PR e mescla
  são do mantenedor.
- As skills `rust-best-practices`, `rust-port` e `rust-review` versionadas já, num commit à parte
  (483e188), no mesmo arranjo do `aine-readiness-analyzer`.

**Como cada grupo é feito.** TDD: para itens de documentação e YAML, o teste é um teste Rust em
`tests/` que lê o arquivo (como `tests/plugin.rs` já faz com o `release.yml`); para o
`check.sh`, um harness bash com `cargo` e `claude` falsos no `PATH`, sem rodar cargo dentro do
cargo. Ao fim de cada grupo, revisão adversarial em paralelo pelo Codex e pelo Grok, cada achado
conferido no código antes de virar teste, e a skill `rust-review` sobre o diff Rust do grupo.

## D-194 — Um comando roda tudo o que o CI roda numa PR

**Contexto.** Etapa 6 do [plano AI-native](plan/ai-native-plan.md): a auditoria reprovou "scripts
de tarefa", "scripts nomeados" e "um comando que roda tudo". Os passos do CI moravam só no
`rust.yml`, e rodá-los localmente pedia copiar oito comandos.

**Decisão.** `scripts/check.sh [all|default|online|plugin]` tem os passos, na ordem do CI, e os
três jobs do `rust.yml` só o chamam (`run: scripts/check.sh <job>`), com os nomes `default`,
`online` e `plugin` intactos (D-107). O CI continua instalando o nextest e o `ripwire` (D-188)
antes; o script imprime um `::group::` por verificação e o passo único herda o timeout de 12 min
(D-144; o job `default` leva ~2,5 min). `.cargo/config.toml` só com os aliases `lint` e
`lint-online`.

- `all` (o padrão) recusa começar, dizendo o que instalar, quando falta `cargo`,
  `cargo-nextest`, `npx` ou `ripwire`. Sem o `ripwire`, os testes e2e passariam vazios
  (`require_ripwire!`). Um alvo isolado roda, avisa se faltar o `ripwire`, e termina com
  "partial coverage: ran X; did not run Y"; só `all` imprime "all PR checks passed".
- O Claude Code que valida o plugin está fixado no script (`CLAUDE_CODE_VERSION=2.1.292`) e roda
  pelo `npx`, não o instalado (D-193). O npm 12 só roda scripts de instalação de pacotes da lista
  `allow-scripts`, e sem o postinstall o pacote fica sem o binário nativo; o script exporta
  `npm_config_allow_scripts=@anthropic-ai/claude-code`, que o npm mais antigo ignora.

**Achado no caminho.** As duas guardas por `grep` (CA-10 e fixtures sintéticas) usavam
`if grep …`, que lê "erro" (saída 2) como "nada encontrado" (saída 1): com o `grep` quebrado ou
ausente, a guarda passava sem provar nada. O mesmo padrão estava no `rust.yml`. Agora o status é
lido e só 1 passa.

**Como foi testado.** `tests/check_script.rs` dirige o script com ferramentas falsas num `PATH`
selado (14 testes: ordem dos passos, alvo isolado, ferramenta ausente, `ripwire` ausente, falha
de um passo, CA-10, `grep` com erro, grupos de log, jobs do CI chamando o script, aliases). As
mutações da aceitação, com as ferramentas reais: um `println!` em `src/budget.rs` falha no clippy
(`print_stdout`); uma asserção invertida falha no nextest com o nome do teste; `reqwest` não
opcional falha já no passo de testes, pelo `the_build_has_no_network_stack`, antes de chegar ao
portão do CA-10 (que, conferido à parte, também pegaria: 17 linhas de crates de rede no
`cargo tree`). `cargo build --locked` dá o mesmo binário com e sem `.cargo/config.toml`.
`scripts/check.sh all` verde na máquina do mantenedor.

**Revisão adversarial** (Codex 0.169.0 e Grok 1.0.77, em paralelo, cada achado conferido no
código; mais a skill `rust-review` sobre `tests/check_script.rs`). Nenhum defeito de execução no
script, no bash 3.2 nem no 5, e nenhum passo, flag ou variável do CI antigo perdido. Válidos e
tratados em TDD, cada teste mostrado vermelho contra o mutante correspondente:

- os testes das guardas por `grep` passavam pelo título do passo, que contém "CA-10": agora há um
  teste por guarda, que confere o texto do `::error::`; e uma fixture com `api_key` numa cópia da
  árvore prova que a guarda das fixtures roda;
- `cargo tree` com erro precisa falhar o CA-10, não ler um grafo vazio (teste novo);
- um passo que falhava deixava o `::group::` aberto. A correção (`"$@" || status=$?`) expôs a
  armadilha que os testes novos pegaram: nesse contexto o bash ignora o `set -e` em tudo o que a
  guarda chama, e as guardas saíam 0 depois de falhar. Cada falha dentro delas agora retorna
  explicitamente;
- a conferência dos jobs do CI agora é bloco a bloco (trocar os `run:` entre jobs passava);
- os testes rodam cada cenário em todo `bash` da máquina (`/bin/bash` 3.2 no macOS) e exigem o
  mesmo resultado;
- README, handoff e plano diziam que o script "recusa começar" sem dizer que é só no `all`.

Recusados, com o motivo: o timeout de 12 min cobrindo o passo inteiro (o plano pede; ~3 min no
CI); as strings do plano em português (o script imprime inglês, e os testes conferem o inglês).
A versão do Claude Code ficou no script (`CLAUDE_CODE_VERSION`), não no `rust.yml` como dizia o
D-193: o job `plugin` não instala mais nada.

## D-195 — O `AGENTS.md` roteia o agente e diz o que pede um humano

**Etapas 1, 2 e 4 do [plano AI-native](plan/ai-native-plan.md),** na branch
`ai-native/1-2-4-agents-md`, empilhada sobre a da etapa 6.

**O que entra.** `AGENTS.md` na raiz, em inglês, com 5,1 KB (o limite do plano é 6.000 bytes):
o projeto em três linhas; a lista "Ask before" logo depois, na primeira tela; a seção
"Credentials"; os comandos de verificação (`scripts/check.sh` e seus alvos, `cargo lint`); as cinco
regras que mais custam quando quebradas; e ponteiros para as seções do `handoff.md`, o
changelog, o PRD e o §Tests do README. Diz que `integrations/codex/AGENTS.md` é conteúdo de
produto. `CLAUDE.md` tem só `@AGENTS.md`, para o Claude Code carregar o mesmo texto.

**A lista "Ask before" é por efeito, não por flag:** publicar; mudar o que o usuário do plugin
executa; gastar dinheiro ou mandar conteúdo a um provider; escrever fora do repositório; apagar
estado real; mexer nos portões. Cada linha diz o motivo e dá os exemplos do plano. Pelo D-192,
ela e a seção "Credentials" são a única proteção contra um agente com o login do mantenedor, e
ambas dependem de o agente obedecer.

**O `handoff.md` reconciliado consigo mesmo.** O cabeçalho dizia "até o D-169" e o corpo já
citava o D-187. Agora: cabeçalho datado até este D, a T5.3 e o D-188 na tabela de estado, uma
linha para o plano AI-native, o mapa com o `AGENTS.md` e o `scripts/check.sh`, a credencial do
agente em §"Convenções", e o ponteiro para o changelog sem a faixa "D-001 a D-169", que
envelhecia. O aviso de que o repositório mudou de lugar ganhou que hoje há um clone em cada
caminho.

**Como é testado** (`tests/agents_md.rs`, 12 testes, todos vermelhos antes dos arquivos): o
tamanho; todo caminho citado existe; todo ponteiro `arquivo` §"Título" acha um título igual; todo
comando mostrado roda (alvo aceito pelo `usage` do `check.sh`, ou alias do `.cargo/config.toml`)
e todo alvo do script é nomeado, o que pega o `secrets` da etapa 3; as cinco regras; as seis
categorias na ordem, cada uma com motivo e exemplos; a lista terminando até a linha 60; a seção
de credenciais; o `CLAUDE.md` exato; o cabeçalho do handoff citando o D mais alto do próprio
handoff; e o README marcando o `forget --all` como irreversível.

**Consequência para quem registra uma decisão:** se o `handoff.md` passar a citar um D novo, o
cabeçalho dele sobe junto, ou o teste falha. Uma decisão que não muda o handoff não o toca.

**Revisão adversarial** (Codex 0.169.0 e Grok 1.0.77, em paralelo, cada achado conferido no
código e cada mutante proposto rodado de verdade; mais a skill `rust-review` sobre
`tests/agents_md.rs`). Codex: 6 achados, todos válidos. Grok: 17, dos quais 13 válidos, 2 em
parte e 2 recusados. Os válidos, já sem repetição:

- **um erro desta execução:** ao marcar as etapas 1, 2 e 4 no plano, o recorte pegou a etapa 3,
  que fica entre elas, e marcou como feitos os seis itens da varredura de segredos. Desmarcados;
  teste novo: uma etapa que a linha de status do plano não dá como feita não tem caixa marcada;
- **uma lacuna da lista "Ask before":** os jobs obrigatórios só chamam o `scripts/check.sh`, então
  esvaziar o script ou um alias do `.cargo/config.toml` deixa o check verde sem renomear nada. A
  categoria dos portões passa a nomear os dois e os passos de check do workflow. "Publicar" ganha
  aprovar o environment `release` e o motivo do `master` (é o que o marketplace serve);
- **textos falsos no `AGENTS.md`:** o `integrations/codex/AGENTS.md` não é o que o `install codex`
  entrega (o `install` escreve `config.toml` e hooks; o arquivo é o que a configuração manual do
  README manda copiar); "cada chamada manda conteúdo do repositório" não vale para o
  `doctor --jev-probe` nem para os testes ao vivo, que mandam só conteúdo inventado; e as
  gravações do ripwire em `tests/fixtures/ripwire/` trazem caminhos reais de diretório
  temporário, não placeholders;
- **o que a reconciliação do handoff deixou:** o fim da linha da memória ("o efeito … fica para a
  T5.3", que a linha nova já respondia); o "próximo passo" do D-183, resolvido pelo D-184 e pelo
  D-186; e o caminho do material da T5.3, num scratchpad que não existe mais (conferido em
  2026-11-14, sem cópia em `~/projects`). O handoff agora diz que o material se perdeu, salvo cópia
  do mantenedor;
- **testes que passavam com a propriedade quebrada** (cada mutante rodado e agora morto): `cargo
  lint --nope` e um alias trocado no comentário ou na prosa da seção Verify; as opções
  `online`/`memory` do plugin, o preâmbulo "Ask the maintainer first", "creating or editing a
  release" (o `release.yml` satisfazia a palavra solta), `keyring`, "accepted risk",
  "no isolation", "`git push` to `master`" e "Commit locally" apagados; um link Markdown ou uma
  âncora quebrados no `AGENTS.md` ou no `handoff.md` (agora conferidos pelo slug do GitHub); a
  data do cabeçalho do handoff voltando a 2026-10-10 (agora não pode ser anterior à linha do
  índice do D que ele cita); "not irreversible" no README; um caminho em `/private/tmp/` no
  handoff;
- do `rust-review`: `D-NNN` só conta fora de palavra (`UUID-999` não é decisão), o `const` antes
  do `let` (`clippy::items_after_statements`) e a mensagem do braço `cargo`, que só aceita alias.

Recusados: um merge por `gh api …/merge` fora da lista (a lista é por efeito, e a regra diz que
um caminho novo com o mesmo efeito está coberto); "Tudo entra por PR" em conflito com a seção de
credenciais (as duas dizem que o `master` não recebe push do agente).

## D-196 — O gitleaks varre o histórico inteiro em toda PR

**Etapa 3 do [plano AI-native](plan/ai-native-plan.md), a parte que não é do mantenedor,** na
branch `ai-native/3-secrets`, empilhada sobre a das etapas 1, 2 e 4.

**O que entra.** Um job `secrets` no `rust.yml`, em `pull_request` e `push` ao `master`, **não
obrigatório**: baixa o gitleaks 8.30.1 da release oficial, confere o SHA-256 escrito no próprio
job (`551f6fc8…70eb`, conferido contra o `checksums.txt` da release e contra o tarball baixado à
parte) antes de desempacotar, instalar ou executar, e chama `scripts/check.sh secrets`, com
checkout de `fetch-depth: 0`. Nenhuma action de terceiros. O script ganha o alvo `secrets`,
incluído no `all`; sem o `gitleaks` ou o `git`, o `all` recusa começar e diz como instalar. O alvo:

- roda `gitleaks git --redact --verbose` sobre `--all --full-history --diff-merges=remerge`. Sem o
  `remerge`, o gitleaks lê `git log -p`, que não mostra diff de merge: um segredo que só a
  resolução de um conflito traz passava;
- recusa um diretório que não é work tree e um clone raso. Nos dois casos o gitleaks 8.30.1 sai 0
  tendo visto pouco ou nada;
- falha quando o log do gitleaks tem `ERR` ou `FTL`, ou quando ele não varreu nenhum commit. Com
  o git escrevendo qualquer coisa no stderr, ele loga `ERR … "stderr is not empty"` e **sai 0**;
  conferido com o gitleaks real.

O passo "Fixtures stay synthetic" fica: ele pega `authorization` e `api_key`, que o gitleaks não
trata como segredo.

**As exceções são impressões digitais, não uma allowlist.** O histórico inteiro deu um único
achado: `private-key` em `tests/props_fs.rs`, o stub só de cabeçalho que os testes do leitor
escrevem num tempdir para provar que ele recusa chaves. A primeira versão o liberava no
`.gitleaks.toml` por caminho e por uma regex de linha, e dizia ter conferido "nos dois sentidos".
Não estava conferido: o teste usou uma chave sozinha no arquivo. O Codex e o Grok mostraram, com
commits reais, que uma chave real na mesma linha do stub, na linha seguinte, ou escrita com
`concat!` depois de um cabeçalho igual ao do stub passava, porque o achado de chave privada ocupa
várias linhas e a regex casava a primeira. Agora o `.gitleaks.toml` só estende as regras padrão, e
o `.gitleaksignore` tem uma linha `commit:arquivo:regra:linha`, com o motivo logo acima. Ela
desculpa aquele achado e nenhum outro; a mesma chave em outro commit, arquivo ou linha volta a
ser achada (conferido: chave real ao lado do stub num commit novo, exit 1). Se o stub mudar de
linha num commit futuro, o gitleaks acha de novo e a exceção nova é uma decisão.

**Ensaio 1 do plano, local.** Num clone descartável: o alvo sai 0 no estado atual; um commit com
um token sintético `ghp_` + 36 caracteres aleatórios faz o alvo sair 1 (regra `github-pat`, o
segredo `REDACTED` no log); apagado o arquivo num commit seguinte, o alvo continua saindo 1,
porque o histórico é o que conta. O clone foi apagado.

**Achado no caminho:** o `export npm_config_allow_scripts` do alvo `plugin` (D-194) vazava para
os passos seguintes; o teste do `all` com o `secrets` depois do `plugin` mostrou a variável na
chamada do gitleaks. O `run_plugin` agora roda num subshell, e um teste novo prova que a falha
dentro dele ainda para o `all`.

**Como é testado.** Em `tests/check_script.rs`: o `secrets` no `all` e na ordem; o alvo isolado
pede só o `gitleaks` e o `git` e não avisa do ripwire; um vazamento achado falha a execução; o `all` recusa
sem o `gitleaks`; o job do CI chama o alvo de mesmo nome; o job tem `fetch-depth: 0`,
`persist-credentials: false`, versão exata, SHA-256 de 64 hex, `sha256sum -c` e nenhuma action do
gitleaks. O `tests/agents_md.rs` obrigou o `AGENTS.md` a nomear o alvo novo.

**Pendências do mantenedor** (a etapa não está fechada sem elas): ligar `secret_scanning` e
`secret_scanning_push_protection` no GitHub e conferir com
`gh api repos/aquental/ripwire-broker --jq .security_and_analysis`; conferir o job num branch
descartável com a mesma amostra (com o push protection ainda desligado, ou com uma amostra que só
o gitleaks pega); o ensaio 2 (um push com um segredo de tipo bloqueado é recusado). Promover o
`secrets` a obrigatório é outra decisão, depois de duas semanas sem falso positivo.

**Revisão adversarial** (Codex 0.169.0, Grok 1.0.77 e o `rust-review`; o Antigravity 1.5.8 na
seção abaixo). Cada achado foi conferido com o gitleaks real em cópias descartáveis, só com
amostras sintéticas. Válidos, já sem repetição, todos tratados em TDD (teste vermelho, correção,
mutante morto):

- a allowlist por regex escondia uma chave real ao lado do stub (alta; acima);
- um segredo trazido só por um merge não era varrido (alta; `remerge`);
- o gitleaks sai 0 quando o git escreve no stderr ou fora de um repositório, tendo varrido nada
  (alta; achado do Grok): o alvo agora lê o log;
- um clone raso passava localmente (o CI usa `fetch-depth: 0`);
- o teste do job só procurava substrings, comentários incluídos: `fetch-depth: 1 # fetch-depth: 0`,
  a conferência do hash depois do `tar`, `sha256sum -c || true`, a conferência comentada, `if:
  false`, `continue-on-error` e uma action a mais passavam. Agora o teste lê as linhas sem
  comentário e exige a ordem (era também o "should fix" do `rust-review`);
- nenhum teste lia o `.gitleaks.toml`: agora ele só pode estender as regras padrão, e cada linha do
  `.gitleaksignore` tem de ser uma impressão digital completa, sem curinga, com o motivo logo acima;
- o teste do `run_plugin` em subshell só fazia falhar o passo do meio (`|| true` no primeiro
  passava): agora falha cada um dos três;
- o plano dizia `gitleaks detect`.

Dois mutantes sobreviveram aos testes novos e mostraram falhas deles: o teste do `ERR` trazia
também "0 commits", e o comentário de cabeçalho do `.gitleaksignore` contava como motivo.
Corrigidos. Recusado: "375 commits" estaria errado (o número depende das refs presentes; era o
certo no commit em que foi escrito).

**Antigravity (`agy` 1.5.8): sem revisão.** Rodado como subprocesso, `--mode plan --output-format
json --print-timeout 5m -p`, sobre o patch exato do grupo. Três tentativas, nenhuma com texto:

- na primeira, o modo headless negou `read_file`, porque não consegue pedir permissão, e devolveu
  `SUCCESS` com `response` vazio;
- na segunda, com a regra só de leitura `read_file(*)` aprovada pelo usuário, o agy tentou rodar
  um comando, que também foi negado;
- na terceira, com o prompt acrescido de "não execute comandos" e a cópia do repositório em
  `d59a372`, ele estourou o prazo de 5 min com a resposta ainda em curso (`status: ERROR`,
  `print_timeout`, exit 3).

**Antigravity, com o prazo de 15 min** (escolha do usuário depois do estouro dos 5 min), sobre o
grupo inteiro no estado final (`266bc3d`): respondeu em cerca de 5 min. Cinco achados, todos
válidos e conferidos no código, tratados em TDD:

- o `grep` que procura `ERR|FTL` no log falhava aberto: com erro (exit 2), ele contava como "sem
  erro". Agora o teste usa o `must_not_match`, como as outras guardas (teste novo com o `grep`
  quebrado só nesse padrão);
- o teste do job ainda aceitava a conferência do hash movida para um comentário depois de uma
  linha com aspas, e `sha256sum -c || :`. Agora o comentário só é cortado fora de aspas, a linha
  da conferência tem de ser exatamente a esperada, e `|| :`, `|| exit 0` e `set +e` são recusados;
- o `gitleaks` falso juntava os argumentos e ignorava o `NO_COLOR`. Agora ele recusa opções do
  `git log` soltas como o real faz (`unknown flag`, exit 126) e colore os níveis sem `NO_COLOR`.
  Tirar as aspas do `--log-opts` ou o `NO_COLOR=1` faz os testes falharem;
- o teste das impressões digitais aceitava um `#` vazio como motivo e campos vazios;
- a lista de ferramentas do `all` não citava o `git` (`AGENTS.md`, README, handoff, este D).

## D-197 — Um humano aprova antes de o release escrever qualquer coisa

**Etapa 5 do [plano AI-native](plan/ai-native-plan.md), a parte que não é do mantenedor,** na
branch `ai-native/5-release-gate`, empilhada sobre a da etapa 3.

**O environment `release`.** O job `draft`, o primeiro com `contents: write`, declara
`environment: release`. A ordem fica gates → (aprovação) → draft → build → publish: os portões do
`rust.yml` rodam sem esperar, e nada é escrito (rascunho, compilação do que o usuário baixa,
publicação) antes da aprovação. Enquanto o mantenedor não criar o environment com as regras do
plano (revisor obrigatório: ele; "prevent self-review" desligado, porque ele é o único revisor;
bypass de administradores desligado; só tags `v*`), o GitHub o cria sozinho na primeira execução,
**sem proteção**. O portão só existe depois dessa configuração. `tests/plugin.rs` exige o
`environment: release` no `draft` e em nenhum outro job, as dependências em cadeia, nenhum
`contents: write` nos portões e nenhum `if:` ou `continue-on-error` nos jobs que escrevem.

**O passo "Plugin surface" (`scripts/plugin-surface.sh`).** Roda só em `pull_request`, no job
`default`, depois dos checks. Compara a árvore da PR com o commit sobre o qual o merge dela foi
montado (`github.event.pull_request.base.sha`, buscado sozinho porque o checkout tem um commit só;
a ponta do `master` poderia ter andado):

- quando a PR toca `integrations/claude-code/` ou `.claude-plugin/`, escreve um `::warning::` e
  uma seção no resumo do job, com a lista dos arquivos. Isso só informa, nunca bloqueia;
- quando o `checksums.txt` muda, exige que a primeira linha seja uma tag `vX.Y.Z`, que o release
  exista e não seja rascunho, e que as demais linhas sejam exatamente as do `SHA256SUMS` dele (em
  qualquer ordem). Qualquer diferença falha o `default` e lista o que só há de um lado. Um
  `git diff` que falha, um download que falha e um `SHA256SUMS` vazio também falham.

O plano pedia a conferência "num passo do YAML e fora do `check.sh`". Ela ficou fora do
`check.sh`, porque depende do diff da PR e da rede (D-193), mas mora num script chamado pelo
passo, para que os testes a dirijam com `git` e `gh` falsos (`tests/plugin_surface.rs`, nos dois
bash da máquina).

**Conferido contra o release real `v0.1.0`**, num clone descartável e com o `gh` só lendo:

| Caso | Resultado |
| --- | --- |
| mesmas linhas, em outra ordem | passa |
| um hash trocado | falha e mostra a linha |
| tag sem release (`v0.0.9`) | falha |
| só `register.ts` mudou | aviso no resumo, sem conferência |

**Mutantes.** Treze, todos mortos. Dois sobreviveram à primeira versão dos testes e mostraram
lacunas, agora cobertas: um release inexistente caía na mensagem de rascunho; e um `checksums.txt`
só com a linha da tag, comparado com um `SHA256SUMS` vazio, passava.

**Edição em `integrations/claude-code/`.** O README do plugin ganhou, em "Publishing a version", a
aprovação e o passo da PR. A lista "Ask before" do `AGENTS.md` cobre qualquer edição nesse
diretório. Esta foi feita porque a etapa 5, que o usuário mandou executar, a pede por nome, e o
arquivo é documentação, não algo que o usuário executa.

**Pendências do mantenedor** (a etapa não fecha sem elas): um ruleset de tag que restrinja a
criação de `v*` (o GitHub roda o `release.yml` do commit da tag, e um commit anterior a esta etapa
não tem `environment:`; achado do Grok, abaixo); criar o environment `release` com a
configuração acima e conferir com `gh api repos/aquental/ripwire-broker/environments/release`;
no próximo release real, ver `gates` concluído e `draft` em `waiting` até a aprovação; abrir uma
PR que troque um hash e ver o `default` falhar.

**Revisão adversarial** (Codex, Antigravity com o prazo de 15 min e o `rust-review`; o Grok
ainda rodava quando esta rodada fechou). Cada achado conferido no código e, quando possível, com
o `gh` real lendo o release `v0.1.0`. Válidos, sem repetição, todos em TDD (teste vermelho ou
mutante sobrevivente antes, mutante morto depois; 19 mutantes):

- **o teste do passo da PR só procurava substrings.** Passavam `&& false` no `if:`, um
  `echo` antes do script, `|| true`, o passo sem o `git fetch`, sem o `GH_TOKEN` ou com outro
  nome. Agora as linhas do passo, sem comentários, têm de ser exatamente as esperadas;
- **o teste da aprovação só olhava os quatro jobs nomeados.** Um quinto job com `contents:
  write` e sem `needs` passava, e escreveria antes da aprovação; também passavam o
  `environment:` dentro de um passo, `- if: false` num passo, `|| true` no `gh release create` e
  a conferência da versão da tag removida. Agora os jobs têm de ser exatamente os quatro, o
  `environment: release` tem de ser a chave do próprio `draft`, nenhum job tem condição ou escape
  de falha, e a conferência da tag vem antes do rascunho. A frase acima, "em nenhum outro job",
  passou a ser verdade;
- **um `git mv` do `checksums.txt` pulava a conferência:** com detecção de renomeação, o
  `--name-only` só lista o nome novo. Agora `--no-renames`, e o script falha quando a PR remove
  ou renomeia o arquivo;
- **dois lados vazios ou em branco eram "iguais":** um `checksums.txt` só com a tag e uma linha
  em branco contra um `SHA256SUMS` só com uma quebra de linha passava (achado do Antigravity).
  Agora as duas listas têm de ter ao menos uma linha, todas no formato `sha256  asset`, nenhuma
  repetida;
- **o que os testes do script não pegavam:** tirar o `sort` (a ordem é livre, e agora há teste
  com as linhas invertidas), um `sort -u` só de um lado, tirar o `--jq .isDraft` (o `gh` real
  então devolve `{"isDraft":false}` e todo release pareceria rascunho; o `gh` falso agora responde
  igual), fixar `origin/master` no lugar do argumento, e a guarda do número de argumentos;
- **textos:** o README do plugin e o handoff diziam que o release "espera a aprovação" como fato.
  Só vale depois que o mantenedor configurar o revisor. O "Risco" do plano dizia que só há rede
  quando o arquivo muda, mas o `git fetch` do commit base roda em toda PR. O mapa do handoff, o
  item do CI e a lista de arquivos da etapa não citavam o script nem o teste novos;
- **do `rust-review`:** o leitor de jobs do YAML existia em três cópias, com regras diferentes de
  comentário. Agora é um só, `tests/common/workflow.rs`, que só corta um comentário fora de aspas,
  e o laço pelos bash da máquina é `tests/common/shell.rs`.

Recusados, com o motivo: um `if:` no job `gates`, porque pular os portões também pula o `draft`,
o `build` e o `publish` pelo `needs`, e `continue-on-error` não é aceito num job que chama
workflow reutilizável; e um `contents: write` no nível do workflow, porque o `rust.yml` chamado
declara `contents: read` e os jobs que escrevem declaram as próprias permissões.

**Grok** (1.0.77, cerca de 35 min, sobre o `1c01f03`). Oito achados, todos válidos e nenhum alto.
Seis já estavam corrigidos pela rodada acima, porque Codex e Antigravity tinham achado o mesmo:
renomeação, passo exato, README e handoff, rede no plano, `sort`, e a maior parte do teste do
release. Dois eram novos:

- **o teste do release ainda aceitava um `needs: draft` falso.** Tirado o `needs` do `build` e
  posto o mesmo texto dentro de um script, ele passava, porque comparava linhas sem indentação.
  Passava também um `permissions: write-all` no `gates` (o `rust.yml` chamado o limita a
  `contents: read`, mas o teste dizia proibir). Agora o `needs:` tem de ser a chave do próprio job,
  na indentação dele, e o `gates` não pode pedir permissão nenhuma. Três mutantes, mortos;
- **uma tag `v*` num commit anterior publica sem aprovação.** O GitHub roda o `release.yml` do
  commit da tag, e o `master` atual não tem `environment:`. Não há ruleset de tag. Isso é
  configuração do GitHub: entrou nas pendências do mantenedor, aqui e no plano.

Um terceiro, o push direto ao `master`, que pula o passo de PR, é risco conhecido: o `master` exige
os checks, e a revisão obrigatória fica em aberto no plano até haver um segundo mantenedor.

## D-198 — Toda PR abre com as convenções como checklist

**Etapa 7 do [plano AI-native](plan/ai-native-plan.md),** na branch `ai-native/7-pr-template`,
empilhada sobre a da etapa 5.

**O que entra.** `.github/pull_request_template.md`, em inglês (convenção das PRs). Uma seção
curta de "o quê e por quê", seis caixas e uma seção "Verified" em texto livre. As caixas vêm do
`handoff.md` §"Convenções" e do plano:

- teste vermelho antes, pela costura pública em `tests/`;
- entrada D-NNN se houve decisão;
- nenhum crate de rede no build padrão (CA-10), e o motivo de qualquer dependência nova;
- `scripts/check.sh all` verde;
- fixtures sintéticas;
- se a PR mexe em `integrations/claude-code/` ou `.claude-plugin/`: o mantenedor foi consultado antes
  (`AGENTS.md`, "Ask before") e a PR diz o que muda para quem usa o plugin.

O que foi verificado, e como, fica em texto livre: "os testes passam" não é resposta, e uma caixa
marcada não diria o quê.

**As PRs do Dependabot não mudam.** O template não é aplicado pelo servidor: quem o usa para
preencher o corpo é o cliente, a interface web e o `gh pr create` interativo (não com `--body` nem
com `--fill`, que usa os commits). O Dependabot escreve o próprio corpo. A interface lê o template
do branch padrão, então ele só aparece numa PR nova depois de chegar ao `master`.

**Como é testado.** `tests/agents_md.rs` exige uma caixa para cada uma das seis convenções, pelas
palavras que a caracterizam, e a seção "Verified". Sete mutantes, cada um removendo um item,
morreram. Um sobreviveu à primeira versão do teste: a palavra "red" casava dentro de
"c**red**ential", no item das fixtures. Agora o teste exige a expressão "red test".

**Aceitação pendente:** abrir uma PR nova e ver o checklist. Abrir PR é do mantenedor.

**Revisão adversarial** (Codex, Antigravity e o `rust-review`; o Grok rodava à parte). Nenhum
defeito fora do teste e de duas frases. Cada mutante foi rodado de novo com um alvo de compilação
próprio: o diretório compartilhado entre worktrees dava binários com o `CARGO_MANIFEST_DIR` de
outra árvore e falsos sobreviventes. Válidos, em TDD:

- **o item do CA-10 dizia "nenhum crate novo"**, que o CA-10 não diz (ele proíbe crate de rede no
  build padrão; o `AGENTS.md` e o `check.sh` dizem isso), e se contradizia com "uma dependência
  nova diz por quê". Agora: "No network crate in the default build (CA-10); any new dependency
  says why";
- **o teste contava caixas escondidas num comentário HTML**, que o GitHub não mostra. Agora ele lê
  só o texto renderizado;
- **o teste aceitava uma caixa só com todas as palavras**, e trocas que mudavam a obrigação:
  "a red test exists", "was skipped", "a new crate is allowed", "need not be synthetic". Agora
  são exatamente seis caixas, uma por convenção, cada uma com as palavras que carregam a obrigação
  ("first", "green", "No network crate", "no credential", "change what plugin users run");
- **o teste só lia a primeira linha de cada caixa**, e uma quebra de linha num template correto o
  reprovava. Agora as linhas de continuação entram no item;
- **"Verified" só conferia o título.** Apagar a orientação ou trocá-la por uma caixa passava. A
  orientação agora é texto visível, e o teste exige que peça o que foi conferido e como, sem
  caixa;
- **os caminhos conferidos eram uma lista fixa no teste.** Agora vêm do próprio template, e o
  ponteiro para §"Convenções" tem de achar o título no handoff;
- **a frase sobre quando o GitHub aplica o template estava errada** (corrigida acima), e a linha de
  status do plano dava a etapa 7 como feita sem dizer que a aceitação pede uma PR aberta.

**Grok** (1.0.77, sobre o `68a8e6c`): seis achados, cinco válidos e um em parte. Quatro já estavam
corrigidos na rodada acima: o CA-10, quando o GitHub aplica o template, as caixas em comentário e a
caixa única, e o status do plano. Um agente que abre PR com `gh pr create --body` nunca vê o
template, o que só reforça a seção "Verified" como texto livre. Válidos e novos, em TDD:

- **uma caixa dentro de um bloco de código passava.** Ali ela é código, não caixa. O teste agora
  ignora blocos cercados;
- **os qualificadores podiam sumir sem o teste notar:** "(index row and section)", "(and a mutation
  shows it bites)" e o "say what changes". Agora são exigidos;
- **a origem do checklist e a caixa do plugin.** O checklist citava só §"Convenções", mas o comando
  único, as fixtures e o plugin vêm das regras do `AGENTS.md`. A caixa do plugin era uma pergunta,
  que numa PR sem plugin ficava parecendo pendente. Agora ela diz que, ao mexer no plugin, o
  mantenedor foi consultado antes ("Ask before") e a PR diz o que muda. O topo manda marcar e
  explicar uma caixa que não se aplica;
- **a entrada D-NNN não dizia "em português"**, e a linha do handoff dava a etapa 7 como feita sem a
  ressalva da aceitação.

Recusado: o texto das fixtures é o do `AGENTS.md`, palavra por palavra. A tensão com "gravações
reais" no handoff já existia antes deste patch.

## D-199 — Uma spec nova parte de um molde

**Etapa 8 do [plano AI-native](plan/ai-native-plan.md),** na branch `ai-native/8-spec-template`,
empilhada sobre a da etapa 7.

**O que entra.** `spec/TEMPLATE.md`, em português como o resto de `spec/`. As seções aparecem num
ou noutro PRD, não nos dois, e duas não são seção em nenhum (o "Rollback operacional" do jev-mem é
um parágrafo; as decisões aparecem como "Decisões em aberto"):

- contexto e problema;
- objetivos e não objetivos;
- critérios de aceitação numerados, no formato **Dado** / **quando** / **então** que a maioria dos CA
  do PRD usa (o CA-03 ao CA-05 dizem **Dada**, e o CA-09 começa no **Quando**);
- falhas e comportamento obrigatório, como o §12 do PRD jev-mem;
- como desfazer;
- decisões relacionadas;
- status, versão e data no cabeçalho.

A orientação de cada seção fica em comentário HTML, para ser apagada ao preencher. Uma seção que
não se aplica fica com uma linha dizendo por quê.

**O que não muda.** Nenhum documento existente foi reformatado. O `handoff.md` §"Convenções"
ganhou a linha que aponta para o molde.

**Como é testado.** `tests/agents_md.rs` exige as seis seções, o status e a data, um `### CA-01`
com **Dado**, **quando** e **então** na seção de critérios, e a linha da convenção no handoff.

**Revisão adversarial** (Codex, Antigravity e Grok; o `rust-review` à parte). Nenhum defeito fora
do teste e do texto. Cada mutante foi rodado de novo, com um alvo de compilação próprio. Válidos,
sem repetição, em TDD:

- **o teste lia linhas cruas.** Passavam uma seção dentro de um comentário HTML, a linha de status
  e data comentada ou levada para o fim do arquivo, e um CA-01 só dentro de comentário. Agora o
  teste lê só o texto renderizado fora de blocos de código, e status e data têm de estar no
  cabeçalho, entre o título e a primeira seção;
- **os critérios não eram conferidos.** Passavam `### CA-banana`, a ordem então/quando/Dado
  invertida e um critério sem formato depois do CA-01. Agora os títulos têm de ser `CA-01 — `,
  `CA-02 — `, …, em sequência, e cada critério precisa de **Dado** (ou **Dada**), **quando** e
  **então**, nessa ordem;
- **a linha do handoff só precisava citar o arquivo.** "Spec nova NAO usa `spec/TEMPLATE.md`"
  passava. Agora ela tem de ser a regra;
- **"a forma que os PRDs já usam" exagerava.** Nenhum PRD tem "Como desfazer" nem "Decisões
  relacionadas" como seção; o §2 do PRD principal é "Problema"; os critérios do jev-mem são uma
  lista numerada sem Dado/quando/então. O molde, este D e o plano agora dizem o que ele junta e o
  que acrescenta. A seção de objetivos ganhou a orientação que faltava;
- **"Falhar fechado é o padrão" contradizia o PRD.** O broker nunca bloqueia sozinho (§21.4), e a
  memória mantém o contexto estrutural quando o provider cai. O molde agora pede para dizer se a
  falha bloqueia ou degrada, e por quê (achado do subagente que conferiu o Codex e o Antigravity);
- **a lista da linha de estado do handoff tinha perdido uma conjunção.**

## D-200 — O caminho de volta de uma versão, ensaiado

**Etapa 9 do [plano AI-native](plan/ai-native-plan.md),** na branch `ai-native/9-rollback`,
empilhada sobre a da etapa 8.

**O que entra.** "Rolling back a version" no README do plugin, logo depois de "Publishing a
version":

- **o lado do mantenedor:** numa PR, o `checksums.txt` volta ao release anterior (a tag e as linhas
  do `SHA256SUMS` dele) e o `version` do `plugin.json` volta junto; o passo da PR (D-197) confere as
  linhas. O release ruim é marcado com `gh release edit --prerelease`;
- **o lado do usuário:** `claude plugin update`, o `install-binary.sh` de novo e reiniciar a sessão;
- **o que não volta sozinho:** a opção `binary`, e um `ripwire-broker` antigo no `PATH` quando o
  release fixado não está instalado. O plugin avisa no stderr;
- **como ver qual binário roda;**
- **o store de memória com esquema desconhecido.**

**Ensaio de ponta a ponta, sem publicar nada**, escolha do usuário. O Claude Code 2.1.292 rodou com
um `HOME` descartável no scratchpad e ambiente vazio (`env -i`), e o `~/.claude` real foi
conferido intacto antes e depois. O marketplace foi um clone local desta branch. A sequência:

1. instalar o plugin 0.1.0 e o binário do release real `v0.1.0`;
2. uma v0.2.0 "ruim" simulada num commit local, com o tarball feito à mão e instalado por
   `install-binary.sh --from`; `plugin update` e o binário 0.2.0 rodando;
3. o rollback, com `git revert` desse commit, `plugin marketplace update`, `plugin update` e
   `install-binary.sh`.

O que se viu:

| Situação | O que o plugin roda |
| --- | --- |
| depois do update, antes de reinstalar, com o 0.1.0 já removido | nada: recusa e manda rodar o `install-binary.sh` |
| depois de reinstalar | o 0.1.0 |
| com a opção `binary` apontando para o 0.2.0 | o 0.2.0, com aviso no stderr |
| sem o fixado instalado e um 0.2.0 no `PATH` | o 0.2.0, com aviso no stderr |
| `--prune` | só o fixado fica |

**Ensaio do esquema.** Um store real foi criado por `memory add` num state dir temporário e
adulterado para `schema_version: 2`:

- `memory status` diz `store unavailable: unknown_schema` e sai 0, sem tocar o snapshot;
- `memory forget --all` cria o `revoked`, esvazia as pendências e falha (exit 1), com o snapshot
  intacto, como o plano previa;
- mover `<state-dir>/memory/<id>/` para fora recupera: store vazio e coleta ligada.

**O que o ensaio achou, e o que muda no plano:**

- **o `doctor` não diz qual `ripwire-broker` roda.** O plano mandava conferir por ele. O README
  manda perguntar a versão ao resolvedor do próprio plugin (`scripts/broker --version`), que avisa
  com o caminho quando não é o fixado;
- **o `scripts/broker` não acha o binário fixado quando chamado de um terminal.** Ele só procura
  em `CLAUDE_PLUGIN_DATA`, que o Claude Code exporta aos hooks e ao servidor; o `install-binary.sh`
  tem um padrão para esse diretório e o resolvedor não. Dentro do Claude Code isso não aparece. O
  README manda passar a variável. Pela mesma razão, esse comando não vê a opção `binary`, que o
  Claude Code também só passa ao servidor e aos hooks (achado da revisão, abaixo);
- **nenhum comando descarta um store ilegível**, e um `memory add` contra ele diz "added 1 note" e
  sai 0, embora a nota vá para uma fila que não será ingerida.

Os dois últimos são mudança de produto (o resolvedor está em `integrations/claude-code/`, na lista
"Ask before"; a memória está em `src/`), fora do plano. Ficam como issue, que o mantenedor abre.
Texto proposto:

> **Recovering from a memory store with an unknown schema.** An older binary refuses a store
> written by a newer schema (`unknown_schema`), and `memory forget --all` revokes collection, drops
> the pending observations, then fails on the same schema, leaving the snapshot. The only way out
> is moving `<state-dir>/memory/<workspace id>/` by hand. `memory add` against such a store also
> reports "added 1 note" and exits 0, while the note sits in a spool that will not be ingested.
> Proposal: a `memory forget --all --unreadable` (or `memory reset`) that moves the store aside
> under the writer lock, and `memory add` failing on an unreadable store. Separately, the plugin's
> `scripts/broker` could fall back to `${CLAUDE_CONFIG_DIR:-$HOME/.claude}/plugins/data/
> ripwire-broker-aquental` like `install-binary.sh` does, so `broker --version` from a terminal
> finds the pinned binary.

**Uma frase do README não foi ensaiada:** que o servidor segue com o contexto estrutural e a
memória dada como limitada. `serve --memory` fala com o classificador pago. O README cita o PRD
jev-mem §12 como fonte, sem dizer que foi visto.

**Como é testado.** `tests/plugin.rs` exige a seção logo depois de "Publishing a version" e as
frases que carregam cada obrigação. Nove mutantes, todos mortos (a revisão, abaixo, achou outros
que passavam). Três deles só morreram depois que
o teste passou a exigir frases inteiras: com palavras soltas, elas apareciam em outro ponto da
seção.

**Edição em `integrations/claude-code/`.** Só o README, que a etapa 9 pede por nome. É
documentação, não algo que o usuário executa. O `scripts/broker` não foi mudado.

**Armadilha registrada no handoff:** o `env!("CARGO_MANIFEST_DIR")` fica compilado no binário do
teste. Duas worktrees com o mesmo `CARGO_TARGET_DIR`, ou uma worktree movida, leem a árvore
errada. Isso deu falsos sobreviventes na revisão do grupo 7 e uma suíte vermelha falsa no rebase.

**Revisão adversarial** (Codex, Antigravity e Grok; o `rust-review` à parte). Cada achado foi
conferido com o resolvedor e o binário reais, em diretórios temporários, e cada mutante rodado com
um alvo de compilação próprio. O que o README dizia de errado:

- **a conferência pelo terminal mandava um usuário preso no binário ruim acreditar que estava no
  bom** (alta; os três revisores). Com a opção `binary` apontando para o 0.2.0 e o 0.1.0
  instalado, o comando do README mostrava 0.1.0, sem aviso: a opção só chega ao `scripts/broker`
  pelas variáveis que o Claude Code passa ao servidor e aos hooks. Agora o README diz que a
  conferência não vê a opção, e como passá-la (`CLAUDE_PLUGIN_OPTION_BINARY=<valor>`). Os passos do
  usuário ganharam um passo que limpa a opção;
- **"o plugin recusa o binário que tem" só vale se a versão anterior foi apagada.** O
  `install-binary.sh` nunca remove outras versões; só o `--prune` remove. Depois de um rollback, o
  0.1.0 antigo costuma estar lá e roda na hora; sem ele, roda um `ripwire-broker` do `PATH`. O
  plugin só recusa quando não acha nenhum dos dois. No ensaio acima, o 0.1.0 tinha sido removido
  por um `--prune` dado por engano com o 0.2.0 fixado, e a linha da tabela agora diz isso;
- **o caminho do diretório de dados ignorava o `CLAUDE_CONFIG_DIR`**, que o `install-binary.sh`
  respeita;
- **"marcar como pre-release para ninguém fixá-lo de novo" prometia o que nada faz.** Nem o
  passo da PR nem o instalador olham esse estado. Agora o README diz que é um aviso para pessoas;
- **o `memory status` imprime antes uma linha de zeros**, que parece um store vazio;
- **o plano ainda mandava conferir pelo `doctor`.** Agora diz o que foi feito.

Também foi preciso conferir uma dúvida do Antigravity: se o usuário precisa de `claude plugin
marketplace update` antes do `plugin update`. No `HOME` descartável, com um commit novo no
marketplace local, só o `plugin update` já trouxe a versão nova. O README diz isso.

**O teste aceitava o que não devia.** Passavam a seção inteira dentro de um comentário HTML e treze
trocas de sentido:

- manter o `version` ruim, reverter o `Cargo.toml` e inverter a ordem de resolução;
- "o forget apaga o snapshot", outro caminho de store e o aviso apagado;
- outro diretório de dados, a saída "rodar um binário que conhece o esquema" apagada, a opção
  `binary` mantida, a conferência "vê tudo", o `doctor` "mostra o binário" e a recusa
  incondicional.

Agora o teste lê só o que o GitHub mostra (`tests/common/markdown.rs`, que mantém os blocos de
código, onde está o comando) e exige frases inteiras. Os treze mutantes morreram.

**Recusados:** que o `unknown_schema` possa acontecer hoje (toda escrita grava o esquema 1; só um
snapshot editado à mão chega lá, e foi o que o ensaio fez); que o `install-binary.sh` sempre baixe
de novo (verdade, mas o README não diz o contrário, e repetir não faz mal); que o caminho do store
não esteja explicado (a seção "What runs, and where" do mesmo README define o state dir).

## D-201 — As skills do repositório, e um índice de decisões em ordem

**Etapa 10 do [plano AI-native](plan/ai-native-plan.md),** na branch `ai-native/10-skills`,
empilhada sobre a da etapa 9.

**As skills.** Cada uma tem um arquivo só, em `.agents/skills/<nome>/SKILL.md`, com link em
`.claude/skills/` e `.grok/skills/`, o mesmo arranjo das vendorizadas. O `skills-lock.json` não muda:
ele fixa a origem das que vêm de fora, e estas nascem aqui.

- **`decision-entry`:** o número, a data por `date`, o título e a âncora que o GitHub gera, a linha
  no fim do índice e a seção no fim do arquivo, em português, e o cabeçalho do handoff quando ele
  passa a citar o D novo. Esta entrada foi escrita seguindo a skill;
- **`release`:** a ordem de "Publishing a version". Ela prepara a versão no `Cargo.toml`, os
  portões e, depois do release publicado, o `checksums.txt` e o `plugin.json` lidos do
  `SHA256SUMS`, e o texto da PR. Para na tag, na aprovação do environment `release`, na edição dos
  pins do plugin (que espera o sim do mantenedor), na PR e mescla, e em criar ou editar um release.
  Ela teria como fazer tudo isso (D-192): a parada é regra da skill;
- **`audit-rust`:** o `spec/prompt/auditoria-rust.md`, palavra por palavra, como skill invocável.
  O arquivo antigo virou um ponteiro, para não haver duas cópias.

**Onde cada uma para.** Cada skill tem uma seção `## Where it stops`, que cita a lista "Ask
before" do `AGENTS.md`. `tests/skills.rs` também confere que nenhum comando com o efeito dessa
lista (`git push`, `git tag`, `gh pr merge`, `gh release create`/`edit`, `--online`,
`serve --memory`, `memory forget --all`, `--write`) aparece fora dessa seção.

**O índice do changelog.** O plano pedia a linha do D-188, que faltava, e a ordem do bloco D-182
a D-187. O índice estava em sete trechos: D-001 a D-095 crescente, D-155 a D-181 crescente, D-189
a D-200 crescente, D-187 a D-182 decrescente, D-154 e D-153, D-151 e D-152, e D-150 a D-096
decrescente. A convenção do handoff ("do D-155 em diante crescente, antes decrescente") também
não descrevia isso.

Agora o índice é um só, crescente do D-001 ao último, uma linha por decisão, e a linha nova vai no
fim. As linhas mudaram de lugar, não de texto. A linha do D-188 foi escrita a partir da seção dele,
com a data do commit que o trouxe (2026-10-22 22:44). O corpo fica como está (o D-102 vem antes do
D-101).

**Horas corrigidas.** As linhas do D-193 ao D-200, escritas nesta execução, traziam horas
inventadas: a do D-200 dizia 21:00, e o relógio marcava 19:02 quando esta entrada foi escrita.
Agora elas têm a hora do commit que trouxe cada seção. A skill diz para nunca inventar a hora.

**Como é testado.** `tests/skills.rs`:

- cada skill própria existe uma vez, com `name` e `description`, e os dois links apontam para ela;
- cada uma para onde a lista "Ask before" manda, e só nomeia esses comandos ali;
- a `release` para nos três passos humanos e prepara o que "Publishing a version" pede;
- a `decision-entry` diz o que o changelog exige;
- a auditoria mora num lugar só;
- o índice tem uma linha por seção, do D-001 ao último, em ordem, e a convenção do handoff diz
  "crescente".

**Revisão adversarial** (Codex, Antigravity e o `rust-review`; o Grok rodava à parte). Cada mutante
foi rodado com um alvo de compilação próprio. Válidos, em TDD:

- **a `release` se autorizava a editar o plugin (alta; achado do Codex).** O passo que escreve o
  `checksums.txt` e o `plugin.json` dizia que o mantenedor já tinha aprovado ao pedir o release. A
  lista "Ask before" pede o mantenedor antes de qualquer edição em `integrations/claude-code/`, e o
  teste não via, porque só procurava comandos. Agora os pins estão na seção de parada e esperam o
  sim, e o teste procura também os caminhos e os outros efeitos da lista: `integrations/claude-code/`,
  `.claude-plugin/`, `--jev-probe`, `online_live`, `ripwire-eval run`, `gh pr create`, `rust.yml`,
  `deny.toml` e `.gitleaks`. Com isso, o item do plano "nenhuma skill executa algo da lista sem
  parar" passou a ser verdade;
- **a seção de parada só precisava citar a lista.** Uma seção que mandava executar tudo sem
  perguntar passava, e um `### ` depois dela escondia comandos. Agora ela tem de dizer "does not
  run", não pode dizer que executa, e termina no próximo título de qualquer nível;
- **o conteúdo da auditoria não era protegido.** Os doze itens e a saída podiam sumir, e o
  ponteiro antigo podia guardar uma segunda cópia parcial. Agora o teste exige os quatro blocos e
  os doze itens na skill, e um ponteiro curto, sem nenhum bloco;
- **o índice:** as datas, as âncoras, linhas malformadas e a ordem das seções no corpo não eram
  conferidas. Agora cada linha tem de ser `| AAAA-MM-DD HH:MM | … | [D-NNN](#âncora) |`, a âncora
  tem de ser a do título da própria seção, e as seções seguem em ordem (a única exceção é o D-102
  antes do D-101);
- **a lista de skills era fixa no teste.** Agora as próprias são as pastas de `.agents/skills/` que
  o `skills-lock.json` não fixa a uma origem de fora, e um teste diz que são as três do plano;
- **o resto:** um front matter sem fechamento passava; a `release` podia perder o texto da PR, e a
  `decision-entry` o "fim do arquivo", porque a `description` repetia as palavras (agora o teste lê
  só o corpo); a âncora dizia "pontuação removida", mas o GitHub mantém `-` e `_`; o plano e o
  mapa do handoff não citavam os arquivos novos; e, do `rust-review`, os auxiliares de Markdown
  agora são `tests/common/markdown.rs` e o arquivo declara `#![cfg(unix)]`.

**Grok** (1.0.77, sobre o `cf8b00b`): oito achados, sete válidos. Cinco já estavam fechados pela
rodada acima: a seção de parada que mandava executar, a cópia da auditoria, a âncora errada no
índice, e a autorização em bloco de `integrations/claude-code/`. Três eram novos, e foram tratados
em TDD:

- **a tag era entregue sem "no `master`".** O `release.yml` roda em qualquer tag `v*` e só confere
  a versão. Agora o comando entregue é
  `git switch master && git pull --ff-only && git tag vX.Y.Z && git push origin vX.Y.Z`, depois
  da mescla;
- **um "Approve the `release` environment" fora da seção de parada passava.** A conferência dos
  efeitos agora lê só o corpo da skill (a `description` pode nomear o que ela entrega) e ignora
  maiúsculas. A seção de parada também não pode dizer "yourself" nem "runs these";
- **a `decision-entry` e a convenção do handoff eram conferidas por palavra.** "Arredonde para a
  hora", "no início do índice" e "O índice não é crescente" passavam. Agora o teste exige as frases
  inteiras.

Recusado: que entregar `gh release create` ao mantenedor desvie do portão do `release.yml`. A linha
está na lista do que a skill não roda (criar ou editar um release, item da "Ask before"), e nenhum
passo pede criar um release.

## D-202 — A verificação final do plano AI-native: 18 dos 20 itens passam

**O que foi feito.** O `aine-readiness-analyzer`, a mesma skill da auditoria de origem, rodou de
novo sobre a ponta da pilha (`ai-native/10-skills`, `4a4458e`). Cada resposta veio dos arquivos da
árvore, não das mensagens de commit, e o `scripts/check.sh all` rodou ali, verde, com o ripwire no
`PATH`. O `docs/AINE-REPORT.md` foi refeito; a versão de antes fica no git.

**Resultado.** 44 aprovados, 2 reprovados, 0 não aplicáveis. Antes eram 26, 20 e 0. Passaram os 18
que o plano esperava:

- arquivo de instruções, comandos, nomes que existem, especificidade, layout, regras não óbvias,
  atualidade e tamanho (etapa 1);
- operações que precisam de um humano (etapa 2);
- varredura de segredos (etapa 3);
- um comando que roda tudo, scripts de tarefa, scripts nomeados (etapa 6);
- regras de revisão escritas (etapa 7);
- template de spec (etapa 8);
- caminho de volta (etapa 9);
- biblioteca de skills, cobertura do trabalho repetido (etapa 10).

Seguem reprovados, por decisão, os dois itens de credenciais e de humano no caminho (D-192). Um
agente com o login do mantenedor ainda pode criar tag, publicar, aprovar e mesclar, e o environment
`release` só protege depois que o mantenedor o configurar. Nenhum item que passava regrediu.

**O que o analisador pôs em dúvida, e o que mudou:**

- **o layout passou por julgamento.** O mapa do handoff não citava `examples/`, `docs/`,
  `spec/prompt/` nem `spec/old/`. Ganhou as quatro linhas;
- **a cobertura das skills:** a triagem das PRs do Dependabot (18 mescladas) não tem skill, e a
  política dela mora nos comentários do `dependabot.yml`. O principal do trabalho repetido está
  coberto;
- **itens que dependem de configuração do GitHub** (proteção de branch, o `secrets` como check
  obrigatório, push protection, o environment, o ruleset de tag): o relatório os dá pelo que a
  árvore mostra e diz que a configuração não foi vista;
- **um detalhe do `scripts/check.sh all`:** com `default` e `online` juntos, a lista de ferramentas
  que faltam repete `cargo` e `cargo-nextest`. É cosmético e ficou como está.

**O teste instável de `tests/plugin.rs`** ("Fora do relatório" no plano) não se reproduziu.
Foram 30 rodadas de `cargo nextest run --test plugin` e 40 de `cargo test --test plugin`, com o
Grok e outras suítes carregando a máquina, e nenhuma falha. O `cargo test` entrou porque roda os
testes como threads de um mesmo processo, onde estado compartilhado aparece; o nextest roda cada
teste num processo. Sem o nome do teste não há issue a abrir, e o item fica aberto no plano.

**As entradas que a verificação final pede** existem:

| O que | Onde |
| --- | --- |
| o `AGENTS.md` como ponto de entrada | D-195 |
| o environment `release` e sua configuração | D-197; a configuração é do mantenedor |
| a verificação do `checksums.txt` por máquina | D-197 |
| o script único como fonte dos passos do CI | D-194 |
| o gitleaks | D-196 |

A promoção do `secrets` a obrigatório fica para uma decisão depois de duas semanas sem falso
positivo.

**O que fica com o mantenedor**, de todas as etapas:

- empurrar as branches e abrir as PRs, na ordem da pilha: `ai-native/6-check-script` → `1-2-4` →
  `3` → `5` → `7` → `8` → `9` → `10`;
- ligar o secret scanning e o push protection, conferir o job `secrets` num branch descartável, e
  fazer o ensaio do push recusado (D-196);
- criar o environment `release` com revisor e restrito a `v*`, criar um ruleset de tag para `v*`,
  e ver o `draft` esperar no próximo release real (D-197);
- abrir uma PR para ver o template (D-198);
- abrir a issue do store ilegível e do resolvedor, com o texto do D-200;
- promover o `secrets` a obrigatório, quando for a hora.

## D-203 — As instruções da raiz ficam só no AGENTS.md

**Decisão.** A pedido do mantenedor, remover o `CLAUDE.md` da raiz e manter as instruções em
`AGENTS.md`. O arquivo removido continha apenas `@AGENTS.md`, portanto não havia orientação
exclusiva a incorporar e o conteúdo de `AGENTS.md` fica inalterado. Esta decisão substitui
somente o redirecionamento definido no
[D-195](#d-195--o-agentsmd-roteia-o-agente-e-diz-o-que-pede-um-humano).

**Motivo e alternativa recusada.** O Muse Code 1.5.1 informou que ignorava `CLAUDE.md` porque
`AGENTS.md` tinha precedência no mesmo diretório. Manter o redirecionamento preservaria o aviso
sem acrescentar instruções; duplicar o conteúdo criaria duas cópias para manter.

**Verificação.** Em `tests/agents_md.rs`, a exigência do import foi substituída por uma asserção
de ausência de `CLAUDE.md`. O teste falhou antes da remoção, demonstrando que detecta a
reintrodução do arquivo. As suítes focadas são
`cargo nextest run --locked --test skills --test agents_md`.

**Pendências.** Nenhuma mudança no plugin, em credenciais ou nos portões de CI.


## D-204 — O teste verifica a invalidação do snapshot

A [issue #142](https://github.com/aquental/ripwire-broker/issues/142) registra falhas
quando a leitura de um snapshot já em cache excede 100 ms sob carga no CI.
Depois de obter uma concessão de trabalho, o teste verifica a ausência de
`memory_cold` e compara a versão pública do snapshot com a versão anterior à
escrita. A comparação detecta a invalidação mesmo se a recarga for rápida.
O aquecimento inicial ainda exige uma resposta com memória.

Mantivemos o prazo de 100 ms e o comportamento de produção. Aumentar o prazo
reduziria a frequência da falha e permitiria que mais recargas passassem dentro
do prazo. A regressão pode ser verificada incrementando a geração ao gravar a
concessão e executando `bookkeeping_writes_keep_the_snapshot_warm`.

## D-205 — Contratos e decisões do plano de correção da auditoria Rust

A verificação prévia de [`spec/plan/audit.md`](plan/audit.md) contra os contratos vigentes, o
código e a suíte encontrou seis pontos em que o plano exigia decisão formal ou colidia com
decisões anteriores. O mantenedor aprovou as seis recomendações (`PA-1` a `PA-6`) antes do início
da implementação na branch `fix/rust-audit`:

- **`PA-1` (achado 4 — deduplicação na mesma linha × [D-008](#d-008--deduplicação)):** remover
  `loc:{path}:{line}` de todos os itens nomeados faria as duas entradas de `docs/auth.md:1` com
  nomes distintos (`"Authentication decision"` e `"auth"`) na fixture gravada
  `explore_export_auth.txt` sobreviverem ao dedup, reintroduzindo a duplicação de seções de
  documentação que o [D-008](#d-008--deduplicação) eliminou e quebrando
  `the_summary_counts_what_was_found_and_says_so` (`tests/broker.rs:1054`). Além disso, o primeiro
  `dedup` em `src/broker.rs:1301` corria antes da ordenação por prioridade de `src/budget.rs:116`.
  **Decidido:** manter `loc:{path}:{line}` para documentação (`kind == "doc"` / `Role::Doc`) e para
  itens sem símbolo (`symbol.is_none()`), permitindo múltiplos símbolos distintos na mesma linha
  para código (`kind == "symbol"`), onde um símbolo nomeado também ocupa `loc:{path}:{line}` contra
  referências anônimas mas não contra outro símbolo de código com nome distinto; e ordenar por
  prioridade antes do primeiro `dedup` em `src/broker.rs`, mantendo a regra separada de corpo
  repetido uma única vez.
- **`PA-2` (achado 1 — supervisão de RSS e indisponibilidade de `ps`):** `RipwireUpstream` lança
  `__supervise` por `StdioTransport::create_with_server_launch` do `rust-mcp-sdk`, que não expõe
  código de saída nem `stderr` do filho; qualquer queda vira `Unavailable`, sujeita a um reinício
  por chamada pelo CA-07 ([D-005](#d-005--timeout-reinício-e-classificação-de-erros),
  [D-050](#d-050--limite-de-memória-do-ripwire-por-supervisor)). **Decidido:** (1) sondar `ps`
  com `bounded::output` e prazo individual de **1 s** (intervalo `POLL = 200 ms`), distinguindo
  filho encerrado, amostra válida e erro de observação, tolerando até **3 erros consecutivos** e
  zerando a contagem após amostra válida; (2) `supervise::run` retém o `Child` de `__watch` e
  monitora vigia e filho em conjunto: se o vigia sair com falha persistente de observação (ou
  terminar inesperadamente com o filho ainda vivo), o supervisor escreve diagnóstico no `stderr`,
  encerra e recolhe o filho (`kill` + `wait`) e sai com código não zero; (3) quando
  `--ripwire-max-rss-mb` estiver ativo, `RipwireUpstream` valida uma sonda de `ps` antes de subir
  o transporte, falhando fechado com `Unavailable` claro sem lançar nem reiniciar `ripwire` em vão
  quando `ps` estiver permanentemente indisponível.
- **`PA-3` (achado 2 — `memory drain` e resultado da ingestão):** `store.ingest()` antes de
  `store.remote_slot()` devolveria `Refusal::Locked` quando um `serve --memory` vivo segurasse o
  slot remoto e o lock de escrita ao mesmo tempo, mascarando `DrainStop::Busy`
  ([D-150](#d-150--achados-baixos-da-memória-primeira-parte)); e o `ripwire-eval` roda
  `memory drain --online` em laço parando no primeiro status não zero. **Decidido:** verificar
  `remote_slot()` antes (e rechecar se `ingest()` devolver `Refusal::Locked`) para preservar a
  precedência de `Busy`; drenar os jobs prontos já presentes no snapshot mesmo quando `ingest()`
  tiver recusa parcial (`Ingested.refused`), expondo a recusa em `Drained`; e, na CLI
  `memory drain --online`, sair com código `1` e diagnóstico no `stderr` quando restar erro ou
  recusa parcial de ingestão após processar os jobs elegíveis (preservando `2` para erro de uso,
  credencial, `Busy` e `Suspended`).
- **`PA-4` (achado 3 — leitura de versão do snapshot no `Recall`):** `Store::snapshot_version()`
  lia `generation` com `fs::read_to_string` (sem `O_NOFOLLOW | O_NONBLOCK`, ao contrário de
  `read_checked` no [D-147](#d-147--achados-baixos-da-cli-dos-hooks-e-do-estado)) mantendo o
  `std::sync::Mutex` de `warm` na thread assíncrona. **Decidido:** trocar a leitura de `generation`
  por `read_checked` fora do mutex `warm`, medir a latência aquecida com e sem `spawn_blocking` e
  adotar a consulta fora da thread assíncrona descontando o tempo do prazo da leitura, preservando
  carregamento compartilhado, invalidação e revalidação final ([D-204](#d-204--o-teste-verifica-a-invalidação-do-snapshot)).
- **`PA-5` (achado 5 — `budget.next_step` no teto e por schema da tool):** `next_step` sugeria
  sempre `budget_tokens` acima do pedido (inválido em `MAX_BUDGET_TOKENS = 100_000`,
  [D-099](#d-099--teto-aplicado-no-budget_tokens-e-shaping-do-envelope-em-tempo-linear)) e sugeria
  `"a narrower task"` nas três tools, embora `context_after_edit` receba `files`/`symbols` e
  `context_before_finish` não tenha argumento de escopo no schema MCP. **Decidido:** abaixo do
  teto, limitar a sugestão de `budget_tokens` a `up to 100000` combinada à alternativa compatível
  com o schema de `env.tool` (`a narrower task` em `context_for_task`; `fewer files or symbols` em
  `context_after_edit`; `include_test_commands: false or smaller working-tree changes` em
  `context_before_finish`); no teto, sugerir apenas a alternativa da tool; ajustar
  `budget::notes_reserve()` à maior mensagem alcançável em `context_for_task`.
- **`PA-6` (escopo e método):** implementar em TDD estrito pela costura pública em `tests/` com
  prova por mutação e um commit por etapa na branch `fix/rust-audit`, na ordem dos cinco achados
  (1 → 2 → 3 → 4 → 5), seguidos pela bateria complementar de contratos/concorrência e pela matriz
  transversal `Padrão × Online` das seis saídas, fechando com `scripts/check.sh` e registro final
  das evidências em `spec/plan/audit.md`.

**Alternativas recusadas.** Remover `loc` de toda entrada nomeada (quebra o D-008); retornar erro
imediato de `ingest()` em `drain` antes de checar `remote_slot()` ou antes de drenar jobs prontos
(mascara `Busy` e impede esvaziar capacidade); recomendar argumentos fora do schema MCP em
`context_after_edit` e `context_before_finish`.

**Como é testado.** A conformidade desta entrada e do índice é verificada por
`cargo nextest run --locked --test skills --test agents_md`; cada item `PA-1` a `PA-6` ganha seus
próprios testes vermelhos em `tests/` nos commits seguintes.

**Pendências.** Execução das etapas 1 a 5, bateria complementar, matriz de saídas e portões finais
nesta branch; push e abertura de PR ficam com o mantenedor ([D-192](#d-192--credencial-do-agente-risco-aceito)).

## D-206 — A versão do snapshot não sai da thread assíncrona depois da medição

A [D-205](#d-205--contratos-e-decisões-do-plano-de-correção-da-auditoria-rust) (`PA-4`) pedia
`read_checked` fora do mutex `warm` e deixava `spawn_blocking` para depois da medição. Na
árvore de `fix/rust-audit`, 5 000 leituras aquecidas de `Store::snapshot_version` levaram
124,7 ms no caminho síncrono (24,9 µs/chamada) e 173,2 ms com `spawn_blocking`
(34,6 µs/chamada). Depois de `read_checked`, um FIFO ou um link no arquivo `generation` já
não bloqueia a leitura, e o teste em runtime de uma thread mostra outra tarefa avançando.

**Decidido.** Manter a consulta na thread assíncrona, fora do mutex, descontando o tempo
gasto do prazo da leitura. Não adotar `spawn_blocking` neste caminho: o ganho medido não
paga o custo por consulta, e o bloqueio que o achado 3 descrevia era o `read_to_string`
sem `O_NONBLOCK`.

**Alternativa recusada.** Mover toda `snapshot_version` para o pool bloqueante, como o
carregamento do snapshot já faz.

**Como é testado.** `snapshot_version_does_not_block_on_a_fifo_or_follow_a_generation_link`,
`a_fifo_generation_does_not_hold_the_async_thread_during_a_warm_read`,
`bookkeeping_writes_keep_the_snapshot_warm` e
`a_cold_large_snapshot_omits_memory_with_a_limitation_and_warms_up`.

**Pendências.** `cargo audit` 0.23.0 em 2026-12-29, com 1711 avisos da base RustSec,
reportou RUSTSEC-2026-0523 e RUSTSEC-2026-0524 (`quinn-proto` 0.11.18), RUSTSEC-2026-0538
(`quinn-udp` 0.5.15), RUSTSEC-2026-0592 (`url` 2.5.8, via `reqwest` no build online) e o
aviso unsound RUSTSEC-2026-0486 (`rustix` 1.1.5, `xattr`; o crate não chama `xattr`).
Atualizar essas crates fica com o mantenedor. Os alvos `plugin` e `secrets` de
`scripts/check.sh` não rodaram nesta rodada. Push e PR continuam com o mantenedor
([D-192](#d-192--credencial-do-agente-risco-aceito)).

## D-207 — O modelo padrão da TypeSafe passa a jev-1.16.0

O mantenedor atualizou o README para `jev-1.16.0`. Mudar só o guia deixaria a CLI
em `jev-1.13.0`, como mostrou o teste `online_flags_parse_and_default_to_the_pinned_model`
antes da troca da constante. O padrão continua fixo e `--jev-model` permite a escolha
explícita. O padrão da Cloudflare permanece `clef-flash`.

Os testes locais conferem o modelo na CLI, no status MCP e na avaliação. A gravação
`tests/fixtures/jev/live_v1.json` mantém `jev-1.13.0` para preservar a origem dos dados.
A validação ao vivo da nova versão depende de autorização do mantenedor.

## D-208 — O Clef 2 passa a ser o padrão da Cloudflare

A pedido do mantenedor, `--jev-provider cloudflare` sem modelo explícito escolhe
`clef-2`. O [anúncio da Cloudflare](https://developers.cloudflare.com/changelog/post/2026-12-11-clef-2-workers-ai/)
confirma a segunda geração e o mesmo protocolo System One. A TypeSafe continua
como provider padrão com `jev-1.16.0`.

Não substituímos escolhas explícitas. O Clef 2 custa US$ 0,24 por milhão de tokens
de entrada, contra US$ 0,038 do padrão anterior. Quem precisa manter a tarifa pode
usar `--jev-model clef-flash`. O modelo `clef` também continua aceito.

O teste da CLI falhou com o padrão anterior. Os testes da CLI, do status MCP e
do cliente HTTP local verificam a escolha, o caminho e o corpo da requisição.
A medição anterior não avalia o Clef 2. Uma chamada real depende de autorização
do mantenedor.

## D-209 — Hook frio contra MCP quente, e o ripwire 0.6.8 contra o 0.6.5

Esta medição foi escrita em 2026-10-23 como D-189, na [PR #124](https://github.com/aquental/ripwire-broker/pull/124), fechada sem merge. O número D-189 passou a ser o [plano de prontidão para agentes](#d-189--plano-de-prontidão-para-agentes-revisado-pelo-codex). O texto abaixo é o daquela entrada, com o número novo.

Duas perguntas do usuário: o ripwire 0.6.8 é mais rápido? E, se o hook não pode usar o ripwire
quente do servidor MCP, valeria um segundo ripwire quente só para os hooks? Medido em
2026-10-22, num Apple M3 com macOS 27.0.1, build release do broker em `639c479`.

### Como foi medido

- **Workspace:** um clone novo deste repositório em `639c479` (202 arquivos rastreados, 110 `.rs`),
  com uma linha acrescentada ao `src/budget.rs`, para que os eventos de edição e de conclusão
  tenham uma mudança real a analisar. É o mesmo workspace para as duas versões. Os números não se
  comparam com os do [D-105](#d-105--a-versão-do-ripwire-deixa-de-custar-um-processo-por-evento-de-hook), que usou outro workspace, menor.
- **Binários:** o 0.6.5 baixado da release, com o `sha256` conferido, numa pasta separada, e o 0.6.8
  instalado em `~/.local/bin`.
- **Hook (caminho frio):** os três eventos de ponta a ponta, a partir das fixtures de
  `tests/fixtures/hooks`, com `--edit-interval-ms 0` e um `--state-dir` próprio. Cada rodada usa
  uma sessão nova, para que nenhum evento caia num retorno antecipado de sessão. Antes da
  medição, uma execução de cada evento confirmou que todos fazem trabalho real: o
  `user-prompt-submit` devolve 2,9 KB de contexto, o `post-tool-use` 3,8 KB, e o `stop` roda o
  gate.
- **MCP (caminho quente):** um único `ripwire-broker` servindo as três tools equivalentes
  (`context_for_task`, `context_after_edit`, `context_before_finish`), com um ripwire filho que
  fica vivo. Para que o quente não pareça melhor do que é, cada rodada muda o texto da tarefa e
  acrescenta uma linha ao `src/budget.rs`. Assim o ripwire não pode responder a partir de um
  resultado guardado da rodada anterior. A rodada 0 é a partida fria e fica separada.
- **Amostra:** mediana de 15 rodadas, depois de uma de aquecimento. As versões foram medidas duas
  vezes, intercaladas (0.6.5, 0.6.8, 0.6.5, 0.6.8), e as duas passadas bateram em ±1%. A carga
  média da máquina ficou em torno de 3 durante a medição.

Os scripts ficaram fora do repositório: um `bash` para os hooks e um cliente MCP mínimo em Python
para o servidor.

### O 0.6.8 não é mais rápido

| | 0.6.5 | 0.6.8 | diferença |
| --- | --- | --- | --- |
| hook `user-prompt-submit` | 130 ms | 127 ms | −2% |
| hook `post-tool-use` | 234 ms | 236 ms | ≈ |
| hook `stop` | 911 ms | 1014 ms | **+11%** |
| MCP quente `context_for_task` | 76 ms | 80 ms | +7% |
| MCP quente `context_after_edit` | 98 ms | 105 ms | +7% |
| MCP quente `context_before_finish` | 753 ms | 870 ms | **+15%** |

O 0.6.8 é mais lento em tudo que trabalha de verdade, e a diferença é maior no gate de conclusão.
Ainda não foi reportado ao ripwire.

### Começar frio quase não custa

O custo de começar frio é a diferença entre a primeira chamada do servidor MCP, que inclui abrir o
ripwire, e as seguintes, no 0.6.8:

| | 1ª chamada | quente (p50) | custo de começar frio |
| --- | --- | --- | --- |
| `context_for_task` | 97–101 ms | 80 ms | ~18 ms |
| `context_after_edit` | 113–114 ms | 105 ms | ~8 ms |
| `context_before_finish` | 862–870 ms | 868–873 ms | ~0 ms |

Subir o processo do broker custa outros ~8 ms (o `initialize`). O motivo de começar frio custar
tão pouco é o cache do ripwire: por padrão ele mantém um cache incremental por raiz no TMPDIR
(`--no-cache` o desliga, "forces a cold parse"), então um processo novo só reprocessa os arquivos
que mudaram.

### O que isso decide sobre um segundo ripwire quente para os hooks

O hook não usa o ripwire quente porque não há canal até ele. O Claude Code abre o servidor MCP
como filho e fala com ele por stdio, e o servidor fala com o ripwire pelo mesmo caminho. Cada
evento de hook é outro processo, aberto e encerrado pelo Claude Code, sem socket nem outro meio de
chegar ao ripwire do servidor.

Um ripwire quente só para os hooks é a opção D do [D-101](#d-101--proposta-para-o-item-4-o-ripwire-por-evento-de-hook), um daemon próprio. Ele economizaria só
o custo de começar frio mais a subida do processo: **de 10 a 25 ms por evento**, ou 2% a 8% nos
hooks baratos e quase nada no `stop`. A medição **confirma a recusa do [D-105](#d-105--a-versão-do-ripwire-deixa-de-custar-um-processo-por-evento-de-hook)**: socket,
autenticação, ciclo de vida e supervisão de memória ([D-050](#d-050--limite-de-memória-do-ripwire-por-supervisor)) por um ganho desse tamanho não
compensam.

### O que ficou sem explicação

Os hooks custam bem mais que as tools equivalentes no servidor quente: 47 ms a mais no
`user-prompt-submit`, 131 ms no `post-tool-use` e 144 ms no `stop`, no 0.6.8. Só uns 20 ms disso
são começar frio. O resto é trabalho que o caminho do hook faz e o da tool não faz, ou faz de
outra forma, e **não foi decomposto**. Se valer otimizar alguma coisa nos hooks, o lugar é esse e
o próprio gate de conclusão (~870 ms), não um processo quente.

Uma observação sobre o [D-019](#d-019--medições-da-fase-0): lá, o `explore` aquecido aparece com 2,8 ms. Aquela medição repetia
a mesma pergunta, e o número pode refletir um resultado guardado, e não o custo de responder com
o ripwire quente. Hoje, com perguntas e edições diferentes a cada rodada, o `context_for_task`
quente custou 76 a 80 ms neste workspace. Não verifiquei qual das duas explicações vale para o
D-019.

## D-210 — A T5.3 corrige o guarda, o Codex, a nota grande e a pergunta de relevância

O mantenedor pediu os itens 1 a 7 da continuação da T5.3. Os itens 2 a 5 são código deste
repositório e entraram em TDD. Os itens 6 e 7 são rodadas pagas: o corpus não está aqui, e
gastar a chave e a cota do Codex pede autorização. Não foram executados.

**Item 1.** Em 2027-01-01 o `ceci_app` vivo, no commit `026abff`, já não tem o diretório
`graft`, nem menção a graft no `AGENTS.md`, nem job de CI. O clone usado na rodada de
2026-10-11 foi apagado. A base limpa entra quando o corpus for refeito. Nada desse
repositório privado foi copiado para cá.

**Item 2.** O guarda já olhava o programa executado, mas `command` é um invólucro e
`command -v graft` virava `graft`. `command -v` e `command -V` passam a ser consulta, não
execução. `cat ~/.agents/skills/ripwire-navigate/SKILL.md` já não era falso positivo: o
programa é `cat`. `command graft ask` continua contaminação. Teste:
`the_shell_guard_sees_through_option_values_keywords_and_exec_forms`.

**Item 3.** Quando o programa da sessão é `codex`, o `ripwire-eval` troca `HOME` por um
diretório da própria rodada, sem `.agents`, e põe `CODEX_HOME` no Codex home que a sessão
herdou. A credencial continua alcançável; as skills e o `AGENTS.md` do usuário, não. Teste:
`a_codex_session_does_not_see_the_users_home`.

**Item 4.** O D-186 deixou a regra para o mantenedor. O pedido de implementar o item 4 adota
a proposta: se a nota passa da parte da memória por causa de `sources`, `add_memories` tira
fontes do fim até caber, e só então desiste. O texto da nota não é cortado. Teste:
`a_memory_over_its_share_drops_sources_before_the_note`.

**Item 5.** A barra de 0,60 não mudou. A pergunta de relevância era "contain a fact needed
to answer query", e uma nota de trabalho não é uma resposta factual. Passa a perguntar se a
memória registra uma mudança, uma decisão ou um fato de que a tarefa depende. A versão dos
prompts passa a `memory-prompts/v2`, para não misturar com respostas da pergunta antiga.
O efeito no gate de custo do braço B não foi medido: isso é o item 6.

**Fica aberto.** Refazer a etapa 2 e a etapa 3, e medir mais dois repositórios. `--memory`
continua experimental.

## D-211 — O hook com `--memory` entrega a nota pela leitura determinística

`spec/memory.md` registrava que os hooks coletam e não entregam `memories[]`, porque o hook
não faz HTTP. A leitura determinística já existia para a avaliação (D-141): âncoras locais,
sem classificador. O hook com `--memory` passa a ler o snapshot com essa seleção, prazo de
850 ms e limite de pedidos zero. Um classificador que o hook nunca deve chamar devolve
`NoKey` se for chamado: nada foi enviado.

O teste `a_hook_with_memory_delivers_a_stored_note_and_never_opens_a_socket` grava uma nota
com `memory add`, manda o prompt com `--memory` e um proxy que denuncia qualquer conexão, e
exige a nota no contexto e nenhuma conexão. A leitura julgada pelo Jev continua só no
`serve --online --memory`. O hook não enriquece e não pontua relevância. `--memory` continua
experimental até a T5.3 e a T3.11.

## D-212 — Os testes ao vivo chamam só jev-1.16.0 e clef-2

O mantenedor pediu que os testes chamem apenas os modelos pinados e autorizou o gasto
da chamada. `tests/online_live.rs` deixa de aceitar outro nome em
`RIPWIRE_BROKER_LIVE_MODEL`: o teste usa `jev-1.16.0` na TypeSafe e `clef-2` na
Cloudflare, e falha antes da rede se a variável pedir outro modelo. O teste
`the_live_tests_call_only_the_pinned_model` confere o nome sem abrir conexão.

A gravação `tests/fixtures/jev/live_v1.json` e os testes de protocolo continuam com
`jev-1.13.0`: eles não chamam o provider, e o digest da gravação depende desse nome.
A CLI continua aceitando `clef` e `clef-flash` quando o usuário os pede (D-208).

Rodada de 2027-01-01, conteúdo sintético, `jev-1.16.0`:

- `a_real_provider_classifies_the_synthetic_corpus`: admissão 1,00, 0,66 e 0,00;
  seleção 0,98 e 0,80; 351 ms e 273 ms.
- `a_real_provider_enriches_a_synthetic_repository`: `discovery` `complete`, 2
  requests, 480 ms.
- `the_pinned_model_answers_a_choice`: `after`, probabilidades 1, 0 e 0, 202 ms.

O Clef lê `RIPWIRE_BROKER_CLEF_API_KEY`, para a chave da TypeSafe em
`RIPWIRE_BROKER_JEV_API_KEY` não ir à Cloudflare. O account id vem de
`RIPWIRE_BROKER_LIVE_ACCOUNT_ID` ou, se essa faltar, de `RIPWIRE_BROKER_ACCOUNT_ID`.
O servidor continua lendo só `RIPWIRE_BROKER_JEV_API_KEY` (D-166).

Rodada de 2027-01-02, conteúdo sintético, `clef-2`:

- `a_real_provider_classifies_the_synthetic_corpus`: admissão 0,99, 0,86 e 0,01;
  seleção 0,98 e 0,87; 573 ms e 213 ms.
- `a_real_provider_enriches_a_synthetic_repository`: `discovery` `complete`, 2
  requests, 680 ms.
- `the_pinned_model_answers_a_choice`: `after`, probabilidades 0,9957, 0,0028 e
  0,0015, 632 ms.

`--online` continua experimental até o A/B.

## D-213 — Um teste ao vivo compara jev-1.16.0 e clef-2

O mantenedor pediu um teste que compare a resposta do Jev e do Clef, os dois na
versão mais nova. `jev_and_clef_agree_on_the_synthetic_answers` manda o mesmo
corpus sintético e o mesmo Choice a `jev-1.16.0` e a `clef-2`, imprime as duas
probabilidades e a diferença, e exige a mesma decisão: admissão com `p > 0,25`,
seleção com `p > 0,50`, e o Choice `after`. As probabilidades não precisam ser
iguais: são modelos diferentes, e o broker decide pelo limiar.

Rodada de 2027-01-02, conteúdo sintético:

| Pergunta | `jev-1.16.0` | `clef-2` | diferença |
| --- | --- | --- | --- |
| admissão `src/auth.py` | 1,00 | 0,9898 | 0,0102 |
| admissão `tests/test_auth.py` | 0,63 | 0,8602 | 0,2302 |
| admissão `src/csv_report.py` | 0,00 | 0,0089 | 0,0089 |
| seleção `validate_token` | 0,99 | 0,9837 | 0,0063 |
| seleção do outro bloco | 0,80 | 0,8738 | 0,0738 |
| Choice | `after` | `after` | — |

As cinco decisões e o Choice coincidiram. Numa chamada anterior o Jev deu 0,68 ao
arquivo de teste; o Clef repetiu 0,8602. A maior diferença desta rodada foi 0,23,
na admissão do teste. `--online` continua experimental até o A/B.

## D-214 — O SDK sobe para 2.4.0 e o `sha2` para 0.11

**Data:** 2027-01-02 00:55.

O mantenedor pediu para atacar as dívidas registradas no handoff. Duas delas eram
de dependência: o `sha2` preso abaixo de 0.11 enquanto o SDK pinado trazia o 0.10
([D-114](#d-114--o-sha2-011-é-recusado-e-uma-premissa-minha-estava-errada),
[D-119](#d-119--pendências-do-handoff-sha2-no-dependabot-e-links-dos-planos),
[D-167](#d-167--código-sem-uso-mutex-no-drop-diagrama)), e as crates que o
`cargo audit` de 2026-12-29 apontou ([D-206](#d-206--a-versão-do-snapshot-não-sai-da-thread-assíncrona-depois-da-medição)).

**O que muda.** O pin passa de `rust-mcp-sdk = "=2.0.0"` para `=2.4.0`. O changelog
do SDK, de 2.0.1 a 2.4.0, não muda o protocolo: a migração para o MCP `2026-07-28`
continua a do 2.0.0. O 2.4.0 depende de `sha2` 0.11, então o nosso `sha2` sobe
junto, para 0.11.3, e a linha que recusava o 0.11 sai do `dependabot.yml`. O SDK
continua ignorado pelo Dependabot (D-108).

No `sha2` 0.11 o digest deixou de implementar `LowerHex`. O
[D-114](#d-114--o-sha2-011-é-recusado-e-uma-premissa-minha-estava-errada) dizia que
o 0.11 não mudava o digest; essa premissa não vale para esta versão. Os hex passam
por `hex_lower`, e os bytes do digest seguem os mesmos.

No lockfile: `rustix` 1.1.5 → 1.1.7 (RUSTSEC-2026-0486), `url` 2.5.8 → 2.5.9
(RUSTSEC-2026-0592), `quinn-proto` 0.11.18 → 0.11.19, `quinn-udp` 0.5.15 → 0.5.16
(RUSTSEC-2026-0538), e `pin-project-lite` 0.2.17 → 0.2.19, que estava yanked.
`cargo deny --all-features check advisories` passa. O build padrão continua sem
crate de rede.

**Testes.** `cargo test --locked --offline` e `cargo test --locked --offline --features online`
passaram, inclusive `mcp_surface` com o SDK novo e
`a_client_of_an_older_mcp_initializes_lists_and_calls`. `cargo clippy` com
`-D warnings` passou nos dois builds.

**O que continua.** O D-209 (o 0.6.8 mais lento, ainda sem reporte ao ripwire, e o
intervalo hook contra tool quente sem decomposição), as simplificações do D-143, o
cache de decisões da leitura de memória, e o braço `broker-plugin` do eval, que o
[D-162](#d-162--trabalho-futuro-o-braço-broker-plugin-do-eval) deixa para depois da
P8.

## D-215 — O ripwire 0.7.3 não recupera o gate, e o intervalo do hook é o caminho frio

**Data:** 2027-01-02 01:07.

O [D-209](#d-209--hook-frio-contra-mcp-quente-e-o-ripwire-068-contra-o-065) deixou
duas coisas abertas: o 0.6.8 mais lento que o 0.6.5, ainda sem reporte ao ripwire,
e o intervalo entre o hook e a tool quente sem decomposição. O mantenedor pediu
para atacar as dívidas registradas. Na hora da medição, o ripwire instalado era o
0.6.8; a última release era a 0.7.3.

**Como foi medido.** Apple M3, macOS 27.3.1, broker release deste working tree
(SDK 2.4.0). Workspace: clone deste repositório, 376 arquivos rastreados, com uma
linha trocada em `src/budget.rs` a cada rodada. Binários das releases, `sha256`
conferido, fora do `PATH`. Mediana de 11 rodadas, depois de um aquecimento. Cada
hook rodou sozinho, numa sessão nova. Cada tool MCP rodou sozinha, num servidor
quente, depois da mesma edição, com o orçamento que o hook usa: 1500 no prompt,
800 na edição, 1800 na conclusão. Os scripts ficaram fora do repositório. A carga
média ficou entre 4 e 6. Os números não se comparam com a tabela do D-209, que
usou outro workspace e outra ordem de chamadas.

| p50, ms | 0.6.5 | 0.6.8 | 0.7.3 |
| --- | --- | --- | --- |
| hook `user-prompt-submit` | 131 | 130 | 187 |
| hook `post-tool-use` | 175 | 179 | 215 |
| hook `stop` | 861 | 1008 | 1053 |
| MCP quente `context_for_task` | 87 | 93 | 138 |
| MCP quente `context_after_edit` | 123 | 134 | 158 |
| MCP quente `context_before_finish` | 818 | 987 | 942 |

O 0.6.8 continua no mesmo nível do 0.6.5 no prompt e na edição, e mais lento no
gate: cerca de 17% no `stop` e 21% no `context_before_finish` quente. O 0.7.3 é
mais lento que o 0.6.5 nos três momentos. No gate ele fica entre o 0.6.5 e o
0.6.8: 942 ms contra 818 e 987. Duas passadas anteriores, com as três tools na
mesma rodada e o orçamento padrão das tools, bateram em cerca de 1% e mostraram a
mesma ordem.

**O intervalo.** No 0.7.3, o hook ficou 49 ms acima da tool quente no prompt, 57 ms
na edição e 111 ms na conclusão. Começar o processo do broker custa cerca de 3 ms,
o `ripwire --version` da sessão nova cerca de 5 ms, e o `git status` do fingerprint
cerca de 8 ms. O resto é começar o ripwire: a primeira chamada do servidor, menos
a quente, ficou em 48 ms no prompt, 38 ms na edição e 123 ms na conclusão. Quando
a tool quente é a primeira chamada depois da edição, o hook não guarda um trabalho
grande por explicar. O D-209 media as três tools na mesma rodada: a primeira
pagava o reíndice, e a edição e a conclusão quentes pareciam baratas demais.

Isso confirma de novo a recusa do [D-105](#d-105--a-versão-do-ripwire-deixa-de-custar-um-processo-por-evento-de-hook).
Um daemon só para os hooks pouparia o caminho frio, dezenas de milissegundos, e o
gate continua perto de 1 s nos dois caminhos.

**O que continua.** O reporte ao ripwire. A regressão do gate, vista no 0.6.8,
não sumiu no 0.7.3, e o 0.7.3 ainda atrasou o prompt e a edição. Abrir a issue no
repositório do ripwire é do mantenedor.

## D-216 — A versão 0.1.1 publica o binário mais novo

**Data:** 2027-01-02 01:24.

O mantenedor pediu a versão 0.1.1 com o binário mais novo. O `master` ainda está
em 0.1.0, com o `rust-mcp-sdk` 2.0.0. O código mais novo está na
[PR #167](https://github.com/aquental/ripwire-broker/pull/167): o SDK 2.4.0, o
`sha2` 0.11 ([D-214](#d-214--o-sdk-sobe-para-240-e-o-sha2-para-011)) e a
remedição do ripwire ([D-215](#d-215--o-ripwire-073-não-recupera-o-gate-e-o-intervalo-do-hook-é-o-caminho-frio)).

**O que muda.** `version` no `Cargo.toml` passa de 0.1.0 para 0.1.1, e o
`Cargo.lock` acompanha. O plugin continua em 0.1.0: o código pode ficar à frente
do plugin, nunca atrás (`tests/plugin.rs`). Os pins do plugin entram depois que o
release `v0.1.1` estiver publicado, e só com o sim do mantenedor.

**Portões.** `scripts/check.sh all` terminou com "all PR checks passed", com
`cargo-nextest` 0.9.155, `gitleaks` 8.30.1 e o ripwire 0.7.3. A primeira corrida
falhou no `secrets` por um ref local `refs/remotes/pr/24`, o commit `451e946` da
PR #24, anterior ao squash `abcaabac` que o `.gitleaksignore` já cobre. Esse ref
não está no remoto que o CI busca. Removido o ref, o scan passou.

**O que fica com o mantenedor.** A PR #167 ainda não está no `master`. A tag
`v0.1.1` só vale no `master`, depois do merge, e o workflow espera a aprovação do
environment `release`. Depois do release publicado, os pins do plugin.

## D-217 — O plugin passa a fixar a v0.1.1

**Data:** 2027-01-02 01:59.

O mantenedor pediu para pinar a `v0.1.1`. A release está publicada
(`isDraft: false`, 2027-01-02 04:44 UTC), com os quatro tarballs e o
`SHA256SUMS`. O [D-216](#d-216--a-versão-011-publica-o-binário-mais-novo) deixou
os pins para depois dessa publicação, e só com o sim do mantenedor.

**O que muda.** `integrations/claude-code/scripts/checksums.txt` passa a
`v0.1.1` e às quatro linhas do `SHA256SUMS` publicado.
`.claude-plugin/plugin.json` passa a `version` `0.1.1`. O README do plugin
cita a tag `v0.1.1` no `cargo install` alternativo e no exemplo do aviso de
versão. O `Cargo.toml` já está em 0.1.1.

**O que não muda.** Os testes de `tests/plugin.rs` que usam `v0.1.0` como
versão de fixture continuam assim: são cenários do resolvedor, não o pin
atual. O marketplace não grava versão própria.

**Como se confere.** `tests/plugin.rs` exige que `plugin.json` e a primeira
linha do `checksums.txt` digam a mesma versão, e que o crate não fique atrás
do plugin. Numa PR, `scripts/plugin-surface.sh` baixa o `SHA256SUMS` da
`v0.1.1` e exige as mesmas linhas.

**O que fica com o mantenedor.** O merge. O marketplace serve o `master`, e
o pin só chega aos usuários depois dele.
