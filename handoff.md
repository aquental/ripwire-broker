# Handoff — ripwire-broker

Estado em 2027-01-02, até o
[D-217](spec/changelog.md#d-217--o-plugin-passa-a-fixar-a-v011).
Quem é agente começa pelo [`AGENTS.md`](AGENTS.md): comandos, regras e o que pede o mantenedor.
O passo a passo de cada teste que falta está em
[`spec/plan/roteiro-testes-pendentes.md`](spec/plan/roteiro-testes-pendentes.md).
Para quem pega o projeto agora: o que existe, o que está no meio, o que falta e onde já se tropeçou.

## O que é

Um servidor MCP em Rust entre um agente de código (Claude Code, Codex, Grok) e o
[ripwire](https://github.com/redhat-et/ripwire). Expõe três tools (`context_for_task`,
`context_after_edit`, `context_before_finish`) e um resource de status, e devolve contexto estrutural
dentro de um orçamento, sem repetir o que a sessão já recebeu e sem nunca escrever no workspace.
Também funciona por hooks (o contexto entra sozinho no prompt) e tem um modo opcional `--online`
que consulta um classificador remoto (o Jev da TypeSafe ou, com `--jev-provider cloudflare`, o Clef
da Cloudflare). O PRD vigente é
[`spec/ripwire-broker-mcp.md`](spec/ripwire-broker-mcp.md).

## Estado

| fase | estado |
| --- | --- |
| 0–1 · spike e MVP | feitas |
| 2 · hooks, contexto incremental, `install`, `doctor` | feita. O Grok descarta o stdout do `UserPromptSubmit`; o `install` do Claude Code também registra `PreToolUse`, sem matcher, e esse evento entrega uma vez o contexto do primeiro prompt (PR #162). No Claude Code o `PreToolUse` fica calado. O Codex não instala esse evento |
| 3 · notas por modelo local | feita; o cache é em memória e, com `--summarizer-cache`, também em disco, no state dir (S3.15, D-168, [plano](spec/plan/xtd/plan-s3-15-cache-de-notas.md)) |
| 4–5 · `--online` | feitas, atrás da feature Cargo `online`; **experimental** até o A/B. O modelo padrão da TypeSafe é `jev-1.16.0` (D-207); os testes ao vivo passaram contra ele em 2027-01-01 (D-212) |
| `--jev-provider cloudflare` (D-166, #89) | feito em TDD e rodado contra a Cloudflare real: o Clef (Workers AI) pelo mesmo protocolo do Jev. O provider decide a URL (nenhuma vem da configuração), abre o envelope `{success, errors, messages, result}` e limita o pedido a 64 perguntas; `--jev-account-id` é obrigatório com ele e redigido no `jev.log`; a credencial vem da mesma `RIPWIRE_BROKER_JEV_API_KEY`. O padrão segue `typesafe`, e **o provider em uso é o Jev**. Com Cloudflare o padrão é `clef-2` (D-208); os testes ao vivo passaram contra ele em 2027-01-02 (D-212). Para manter a tarifa anterior, use `--jev-model clef-flash`. A Cloudflare não será o provider (D-167), então não há limiares por provider nem planos de tê-los |
| barra de status do Claude Code (§24) | feita (D-123); validada à mão numa sessão real do Claude Code 2.1.285, com fixture de payload real (D-128); as seis divergências da validação fechadas (D-129 a D-131); `hooks sem sessão` quando a entrada não traz `session_id` (D-163, #82) |
| 6 · times e CI (HTTP autenticado, multi-workspace, políticas) | **não começada** |
| CI com o ripwire real (D-188) | os jobs `default` e `online` instalam a última release do ripwire; os testes e2e deixaram de passar vazios no CI |
| prontidão para agentes ([plano](spec/plan/ai-native-plan.md), D-189 a D-202) | em execução, uma branch por grupo. Feitas: a etapa 6 (`scripts/check.sh`, D-194), as 1, 2 e 4 (`AGENTS.md`, a lista "Ask before" e a credencial do agente como risco aceito, D-192 e D-195; o `CLAUDE.md` da raiz saiu no D-203), a parte de código da 3 (gitleaks no CI e no script, D-196; ligar o secret scanning e o push protection no GitHub é do mantenedor), a parte de código da 5 (aprovação do environment `release` antes do rascunho; numa PR, aviso no resumo quando o plugin muda e o `checksums.txt` conferido contra o `SHA256SUMS` do release, D-197; o environment existe desde 2027-01-02, criado sem regras de proteção, e configurá-lo é do mantenedor), a 7 (`.github/pull_request_template.md`, D-198; a aceitação pede uma PR aberta) a 8 (`spec/TEMPLATE.md`, D-199), a 9 ("Rolling back a version" no README do plugin, ensaiada, D-200; a issue que o ensaio pede fica com o mantenedor) e a 10 (as skills `decision-entry`, `release` e `audit-rust` e o índice do changelog em ordem, D-201). Verificação final feita: 44 de 46 itens aprovados no relatório AINE (D-202). Faltam as partes do mantenedor das etapas 3, 5, 7 e 9 |
| auditoria de 2026-10-04 (D-143, D-144) | os cinco defeitos mais graves e os achados médios corrigidos em TDD; ficam os baixos, o código morto e as simplificações (lista abaixo) |
| achados baixos, área da CLI e dos hooks (D-147) | corrigidos em TDD, com o código morto e as simplificações da área; as outras áreas seguem |
| achados baixos, núcleo MCP (D-148) | corrigidos em TDD, com as simplificações da área; seguem online, memória e eval |
| achados baixos, modo online (D-149) | corrigidos em TDD, com as simplificações da área; o `openat` do leitor veio no D-152 |
| achados baixos, memória, primeira parte (D-150) | sete corrigidos em TDD, entre eles o worker esperando o store no pool bloqueante (grupo 3) |
| achados baixos, memória (segunda parte) e eval (D-151) | corrigidos em TDD, com o pânico do worker, o `is_error` de infraestrutura e o prompt que segurava o timeout (grupo 3); o `connected` conferido num init real |
| leitor do workspace por `openat` (D-152) | cada componente aberto relativo ao anterior, sem seguir link, pela crate `rustix`: um diretório trocado por link depois das conferências não leva mais para fora do workspace |
| auditoria Rust (D-205, D-206, [plano](spec/plan/audit.md)) | os cinco achados corrigidos em TDD e mesclados na PR #158: o vigia distingue falha de `ps` de filho ausente, `memory drain` sai 1 quando a ingestão fica incompleta, a versão do snapshot usa `read_checked` fora do mutex, símbolos de código distintos na mesma linha não se anulam, e `next_step` respeita o teto de 100.000 e o schema de cada tool. `spawn_blocking` na leitura da versão foi medido e recusado (D-206). As crates do `cargo audit` de 2026-12-29 foram atualizadas no D-214; `cargo deny check advisories` passa |
| revisão de 2026-10-04 (D-146) | os cinco achados de maior impacto em produção corrigidos em TDD (leitura do online fora da thread assíncrona, TOCTOU do leitor, chave fora dos processos filhos, prazo no `ripwire --version`, erros do worker de memória no stderr); os demais ficam na lista abaixo |
| plugin do Claude Code ([plano](spec/plan/mod-plan.md), §25 do PRD) | Etapas 1 e 2 implementadas (D-158, D-159): `integrations/claude-code/` é o plugin e o mod (`hooks/register.ts`, testes em `integrations/claude-code/tests/`, `claude plugin test integrations/claude-code`, Claude Code 2.1.292), a raiz é o marketplace `aquental`. A release `v0.1.1` foi publicada pelo `release.yml` em 2027-01-02, e o plugin a fixa no `plugin.json` e no `checksums.txt` (D-217). Mods sem variável de early access desde o 2.1.292 (D-161); o `register.ts` e o kit tipados com as declarações do host, e `MultiEdit` como `/^MultiEdit$/` no matcher, porque o literal quebrava a inferência nos tipos do 2.1.295 (#83); o braço `broker-plugin` do eval é trabalho futuro (D-162). O que falta é do mantenedor, listado no §5a do plano: verificações numa sessão real (P1, P2, P6, P7), instalar pelo marketplace (P3), medir (P8); depois a T3.4 e a T6.1 |
| `--memory` · memória persistente ([PRD](docs/jev-mem-prd.md), [plano](spec/plan/jev-mem-plan.md)) | Fases 0 a 5 feitas (D-136 a D-142): store, coleta pelas tools e pelos hooks, comandos locais, worker de enriquecimento no `serve --memory`, `memory drain --online`, a leitura em `context_for_task` (`memories[]`, `provenance.memory`, seção legível no texto MCP), a consolidação (cadência de 20 enriquecimentos ou 24 h, decisões e ligações por par, nota derivada pelo `--summarizer-cmd` só com o gate de 0,85) e o instrumento da avaliação (`--memory-selection deterministic`, braços `broker-memory` e `broker-memory-deterministic`, sequências no corpus, custo da memória no relatório). A T2.0 (Choice no modelo pinado) rodou com a chave real. A T3.12, o texto enriquecido das observações (`memory-observation/v2`, PRD v0.4 §5.2, D-171), está implementada e sozinha não é entregue (D-172). A entrega vem da T3.13 (D-173, PRD v0.5): `context_before_finish` aceita `note`, uma ou duas frases do agente, guardadas como nota `host_supplied`; no cenário do roteiro ela teve 0,77 e foi entregue. Pendente: a T3.11, validar num Claude Code e num Codex reais que os hosts usam as memórias. Os hooks com `--memory` leem o snapshot local pela seleção determinística e podem trazer a nota, sem HTTP (D-211); a leitura julgada pelo Jev continua só no `serve`. A T5.3, a rodada da avaliação, teve as etapas 0 a 3 (D-182 a D-187): `--memory` **não é promovido** (o braço B não passa no gate de custo) e a rodada do Codex ficou inconclusiva. O instrumento foi corrigido (D-210); as rodadas pagas dos itens 6 e 7 não foram refeitas. Como continuar está [abaixo](#em-andamento-a-rodada-da-memória-t53-como-continuar). Fase 6 (fechamento) não começada; **experimental**. Para acompanhar ao vivo: `--memory-debug-log` (D-164), uma linha por evento em `debug.log` ao lado do store, escrita pelo servidor, pelos hooks e pelos comandos, para `tail -F`. A leitura faz o routing junto com o primeiro scoring e não pergunta se deve parar sem evidência (D-165): 1–2 requests, cabendo nos 850 ms. Num A/B da leitura com store sintético a seleção não mudou e a mediana caiu de 782 para 524 ms |

O código não tem `TODO`/`FIXME`. As pendências moram no PRD (§19, §21, §23.17) e no
[changelog de decisões](spec/changelog.md), que é a fonte da verdade sobre o porquê de cada coisa.

## Como verificar

```sh
scripts/check.sh            # tudo o que o CI roda numa PR: default, online, plugin e secrets
scripts/check.sh default    # um alvo só (também online, plugin, secrets): termina com "partial coverage"
cargo lint                  # o clippy do job default (alias em .cargo/config.toml); também lint-online
```

- Sem alvo (`all`), o script recusa começar se faltar ferramenta (`cargo`, `cargo-nextest`,
  `npx`, `git`, `gitleaks`, `ripwire`) e diz o que instalar. Um alvo isolado confere só as ferramentas dele. Sem o
  `ripwire` no `PATH`, os testes e2e retornam cedo e passam sem testar nada
  (`require_ripwire!`): em `all` isso é falha; num alvo isolado, aviso e cobertura parcial.
- O alvo `plugin` roda o Claude Code fixado no script (`CLAUDE_CODE_VERSION`, 2.1.292) pelo `npx`,
  não o instalado: o validador mais novo reprova o plugin com avisos que o fixado não emite (D-193).
- **CI** (`.github/workflows/rust.yml`): os jobs `default`, `online`, `plugin` e `secrets` chamam
  `scripts/check.sh` com o alvo de mesmo nome; os passos moram no script, salvo o "Plugin
  surface" do `default`, só em PR: avisa no resumo quando a PR muda o plugin e confere o
  `checksums.txt` contra o release (`scripts/plugin-surface.sh`, D-197). `default` e `online` são
  obrigatórios no `master`; `plugin` e `secrets` não (o `secrets` vira obrigatório por decisão,
  depois de duas semanas sem falso positivo, D-196). O `secrets` roda o gitleaks fixado (versão e
  SHA-256 no job) sobre o histórico inteiro, resoluções de merge incluídas; as exceções são
  impressões digitais no `.gitleaksignore`, cada uma com o motivo (D-196). O alvo recusa um clone
  raso e falha quando o gitleaks loga erro ou não varre nenhum commit. Nos jobs `default` e `online`, o CI instala o
  `ripwire` (última release, D-188) e o nextest antes de chamar o script.
- **Release** (`.github/workflows/release.yml`, D-160): só numa tag `v*` igual à versão do
  `Cargo.toml`. Chama o `rust.yml` e declara o environment `release` no primeiro job que
  escreve (D-197). Em 2027-01-02 o environment existe, criado pelo próprio workflow, sem
  regras de proteção: o job `draft` da `v0.1.1` não esperou aprovação. Configurar o revisor
  obrigatório, restringir a tags `v*` e desligar o bypass de administrador continua com o
  mantenedor. Compila os quatro alvos e publica tarballs e `SHA256SUMS`. A `v0.1.1` está
  publicada. A ordem de publicar uma versão está no README do plugin ("Publishing a version"):
  os hashes entram em `integrations/claude-code/scripts/checksums.txt` depois do release, num PR.
- **`cargo-deny`:** agendado às segundas no `master` (`supply-chain.yml`), nunca em PR (D-108).
- **Ignorados:** precisam de algo externo — modelo local (`RIPWIRE_BROKER_TEST_MODEL`), chave do
  provider (`RIPWIRE_BROKER_JEV_API_KEY`) ou um benchmark. O SLO do `hook --memory` também é medição manual em
  release (`the_hook_overhead_meets_the_slo`). Ele lê o tempo que o hook mede em si mesmo, nas linhas
  `collect` do `debug.log` (D-170).
- **Ao vivo** (`tests/online_live.rs`, com `--ignored`): perguntam ao Jev, ou à Cloudflare com
  `RIPWIRE_BROKER_LIVE_PROVIDER=cloudflare` e `RIPWIRE_BROKER_LIVE_ACCOUNT_ID`. O teste chama só
  o modelo pinado do provider: `jev-1.16.0` na TypeSafe e `clef-2` na Cloudflare (D-212).
  `RIPWIRE_BROKER_LIVE_MODEL`, se estiver definido, tem de ser esse mesmo nome. O Clef lê
  `RIPWIRE_BROKER_CLEF_API_KEY`; o Jev continua em `RIPWIRE_BROKER_JEV_API_KEY`. Em 2027-01-01 os
  três testes passaram contra `jev-1.16.0`, e em 2027-01-02 contra `clef-2`. A medição anterior
  com `clef-flash` reprovava `a_real_provider_classifies_the_synthetic_corpus` (D-166); o
  `clef-2` admitiu o arquivo de teste (0,86).
  `jev_and_clef_agree_on_the_synthetic_answers` compara os dois no mesmo corpus: em
  2027-01-02 as decisões e o Choice coincidiram, e a maior diferença de probabilidade foi
  0,23 (D-213).

## Onde está o quê

- **`src/broker.rs`:** o núcleo (roteamento, orçamento, deduplicação, sessão).
- **`src/mcp.rs`:** a fachada MCP.
- **`src/upstream.rs` e `src/supervise.rs`:** o cliente do ripwire e o limite de memória.
- **`src/hook.rs` e `src/state.rs`:** os hooks e o estado de sessão em disco. O `PreToolUse`
  devolve uma vez o contexto que o Grok não entregou no prompt. Com `--memory`, o prompt lê o
  snapshot local pela seleção determinística (D-211).
- **`src/worktree.rs`:** a impressão digital do `git status` que diz ao hook se um comando do shell
  mudou arquivos (D-129). Com prazo, teto de entradas e desligamento pela sessão; o hook a dispensa
  quando o próprio Claude Code manda a lista de arquivos (`bashEditDiff`, D-131).
- **`src/online/`:** o adaptador `--online`. O `JevProvider` (`mod.rs`) é o único lugar que sabe
  host, caminho, modelo padrão e teto de perguntas de cada provider; o `JevClient` (`jev.rs`) abre o
  envelope da Cloudflare.
- **`src/memory/`:** a memória do `--memory` (registro, identidade, admissão, store, coleta, comandos
  `memory …`, e a leitura: `index.rs`, `retrieve.rs`, `recall.rs`). O controlador (`controller.rs`, `runtime.rs`) também compila no build padrão; só o
  `JevClient` exige a feature `online`.
- **`src/eval/` e `src/bin/ripwire-eval.rs`:** o instrumento do A/B, um segundo binário que o broker
  nunca chama.
- **`src/usage.rs`:** o `hook-stats`.
- **`src/statusline.rs` e `src/statusline_state.rs`:** a barra de status do Claude Code (§24). O primeiro
  lê o JSON do host, monta e ajusta a linha; o segundo é a projeção que os hooks publicam por sessão
  e workspace (`statusline/<hash>.json` no state-dir) e que o comando só lê. `src/hook.rs` publica,
  `src/install.rs` registra com `--statusline`.
- **`AGENTS.md`:** as instruções que o agente carrega ao abrir a sessão. O `CLAUDE.md` da
  raiz foi removido (D-203). `tests/agents_md.rs` confere tamanho, caminhos, seções
  e comandos citados.
- **`scripts/check.sh` e `.cargo/config.toml`:** o comando único dos checks de PR e os aliases
  `cargo lint`/`lint-online` (D-194); `tests/check_script.rs` o testa com ferramentas falsas.
- **`.agents/skills/`:** as skills do repositório (`decision-entry`, `release`, `audit-rust`) e as
  vendorizadas, com links em `.claude/skills/` e `.grok/skills/`; `tests/skills.rs` confere que
  cada skill própria para onde a lista "Ask before" manda, e o índice do changelog (D-201).
- **`scripts/plugin-surface.sh`:** o passo de PR que avisa quando o plugin muda e confere os
  hashes fixados contra o release (D-197); `tests/plugin_surface.rs` o testa com `git` e `gh`
  falsos. `tests/common/workflow.rs` lê os workflows por linha, sem comentários, para os testes.
- **`tests/`:** um arquivo por costura pública (`broker`, `mcp_surface`, `hooks`, `cli`, `statusline`,
  `notes`, `summarizer`, `worktree`, `upstream_ripwire`, `online*`, `memory_*`, `props*`, `eval`,
  `plugin`). As fixtures ficam sintéticas: as do ripwire vêm de um repositório de rascunho,
  e as dos hooks usam placeholders.
- **`spec/`:**
  - `ripwire-broker-mcp.md`: o PRD;
  - `changelog.md`: todas as decisões (D-NNN), a tabela de índice no topo;
  - `plan/`: os planos de cada fase;
  - `diagrams/`: arquitetura, mantida à mão;
  - `TEMPLATE.md`: o molde de uma spec nova (D-199);
  - `prompt/`: ponteiros para prompts que viraram skill (D-201);
  - `old/`: PRDs e notas anteriores, só para consulta.
- **`docs/`:** o PRD da memória (`jev-mem-prd.md`) e o estudo que o originou, e o relatório de
  prontidão para agentes (`AINE-REPORT.md`, refeito no D-202).
- **`examples/`:** `spike.rs` (as medições da Fase 0) e `jev_record.rs` (grava uma troca real com o
  Jev para as fixtures); o `cargo lint` os compila.
- **`integrations/`:** configuração e skill para Claude Code e Codex.
- **`integrations/claude-code/`:** também é o plugin do Claude Code (§25 do PRD): manifesto em
  `.claude-plugin/plugin.json`, servidor em `.mcp.json`, hooks em `hooks/hooks.json`, o mod em
  `hooks/register.ts` (testes em `tests/*.test.ts`, contrato do `$.state` em `types/index.d.ts`),
  o resolvedor `scripts/broker`, `scripts/install-binary.sh` e `scripts/checksums.txt` (o release
  fixado). A raiz do repositório é o marketplace `aquental` (`.claude-plugin/marketplace.json`).
  `tests/plugin.rs` testa os arquivos e scripts; `tests/hooks.rs` escreve o golden
  `integrations/claude-code/tests/parity.ts` com `RIPWIRE_BROKER_WRITE_PARITY=1`.

## Em andamento: as duas medições (D-116, D-117)

O plano está em [`spec/plan/plano-ab-e-session-hits.md`](spec/plan/plano-ab-e-session-hits.md).
Os instrumentos estão prontos; as medições, não.

### 1. A/B (PRD §16.2, §17, §23.15)

- **Instrumento:** `ripwire-eval` roda um corpus em seis braços (`none`, `ripwire`, `broker`,
  `broker-online` e, para a memória, `broker-memory` e `broker-memory-deterministic`, D-141) com
  Claude Code headless isolado, reduz cada transcript a contagens, pontua
  contra o commit de referência e julga as barras. Uso no [README](README.md#ab-evaluation).
- **Corpus:** 32 tarefas de commits reais em três repositórios (dois privados, A e B, e este). Mora
  **fora deste repositório**, em `~/projects/ai/CECI/ab-eval/` **noutra máquina** do mantenedor,
  com o próprio `README.md` e uma `SPEC.md` de como as tarefas foram escritas. Nunca versionar aqui:
  descreve código privado. Nesta máquina há só o corpus de diagnóstico do D-121, em
  `~/projects/ai/CECI/ab-eval-diag/`, que não serve ao A/B.
- **Validação:** 30 tarefas têm `check` validado (falha no base, passa no fix); 2 só medem custo.
- **Falta, nesta ordem:**
  1. o mantenedor revisar os enunciados (ressalvas no D-117: alguns nomeiam interfaces, um entrega
     o diagnóstico);
  2. dar a cada tarefa do repositório A uma porta própria e o relógio congelado no `env` (D-121), e
     revalidar (`ripwire-eval validate`). A porta vale para todas: a configuração de teste do A sobe
     o servidor em todo `mix test`. O relógio só importa nas tarefas cujos testes leem a data, mas
     congelá-lo nas outras é inofensivo e evita decidir tarefa por tarefa;
  3. **piloto pago**: 3 tarefas × 3 braços, teto de US$ 3 por execução, para medir custo real e
     gravar um transcript real (a fixture de `stream-json` dos testes é sintética);
  4. a rodada: 32 tarefas × 3 braços × 3 repetições. O braço `broker-online` só com a chave e
     consentimento para enviar trechos dos três repositórios ao provedor.
- **Se as barras passarem:** o `--online` deixa de ser experimental; atualizar o §23 do PRD.

### 2. `session_hits` em uso real (PRD §21.3)

- **O que existe:** `ripwire-broker hook-stats` soma as sessões salvas pelos hooks e mede a
  repetição dentro de cada sessão e **entre** sessões. A segunda é o que um cache persistente de
  notas (S3.15) acrescentaria.
- **Falta:** usar os hooks (`ripwire-broker install <host> --workspace … --hooks --write`) em
  trabalho real por alguns dias, ≥ 20 sessões, e rodar `hook-stats` (que ignora a sessão sem evento e sem fingerprint, só de falhas de launch). Nesta máquina,
  em 2026-10-10: 17 sessões, 852 eventos, 85,2% de acerto dentro da sessão e **44,6% de repetição
  entre sessões** (160 de 359 fingerprints). Faltam 3 sessões para as 20 da regra; o número já
  está acima dos 30%.
- **Decidido (D-168):** com 44,6% o mantenedor mandou implementar o S3.15 sem esperar as 20
  sessões. O cache persistente de notas existe, opt-in (`--summarizer-cache`). Ele só serve ao
  `serve`: os hooks continuam sem notas, porque um hook não roda modelo.

## Em andamento: a rodada da memória (T5.3), como continuar

Estado em 2026-10-11 ([D-185](spec/changelog.md#d-185--o-ripwire-eval-mede-o-codex-e-leva-o-stop_reason-da-leitura-ao-registro),
[D-186](spec/changelog.md#d-186--etapa-2-da-t53-o-braço-b-não-passa-no-gate-de-custo-o-classificador-recusa-metade-das-leituras),
[D-187](spec/changelog.md#d-187--etapa-3-da-t53-a-rodada-do-codex-parou-no-limite-de-uso)): a etapa 2
está feita e `--memory` não é promovido (braço B: tokens 0,99 de A, o gate pede 0,90). A etapa 3
(Codex) ficou inconclusiva. Os itens 2 a 5 do instrumento foram feitos no D-210. O item 1 já vale no `ceci_app` vivo (`026abff`: sem diretório `graft`, sem menção no `AGENTS.md` e sem job de CI); o clone da avaliação foi apagado e a base limpa entra quando o corpus for refeito. Os itens 6 e 7 são rodadas pagas e não foram executados. O item 8 continua aberto.

### Onde está o material

Ficava fora do repositório, no scratchpad de uma sessão de 2026-10-11, e **não existe mais**:
em 2026-11-14 o diretório tinha sido apagado e nenhuma cópia apareceu em `~/projects`. Se o
mantenedor não guardou uma, a etapa 3 recomeça refazendo o corpus e o gerador; o resumo das
etapas está no D-186 e no D-187. A tabela diz o que havia lá:

| Caminho | O que é |
|---|---|
| `corpus/corpus3.json` | o corpus da etapa 2: 30 sessões em 13 sequências |
| `corpus/gen2.py`, `corpus/fx/` | o gerador do corpus e os arquivos de apoio das tarefas |
| `corpus/analyse2.py` | a análise: `python3 corpus/analyse2.py SAIDA [--without ports,horizon]` |
| `corpus/coldwarm.py` | a sonda de cache frio e quente |
| `ceci_app/` | o clone usado como base (de `~/projects/ai/CECI/ceci_app`, commit `e685ac0`) |
| `eval3/out` | etapa 2 (Claude Code), 286 linhas; `eval3/analysis-stage2.txt` é a análise |
| `eval4/out` | etapa 3 (Codex), 60 linhas; `eval4/analysis.txt` |

Nos comandos abaixo, `$T53` é o diretório do material refeito. O corpus guarda o caminho absoluto do clone em `repo`. Se o material mudar de lugar, gere o
corpus de novo com `gen2.py` ou troque o caminho.

### O que fazer, em ordem

1. **Limpar a base do corpus.** Feito no `ceci_app` vivo em 2027-01-01 (`026abff`): não há
   `graft/`, o `AGENTS.md` não cita graft e a CI não roda `graft check`. O clone da rodada
   antiga não existe mais. Ao refazer o corpus, a `base` de cada tarefa tem de ser um commit
   sem esse índice.
2. **Guarda de contaminação.** Feito (D-210). `command -v graft` e
   `cat ~/.agents/skills/ripwire-navigate/SKILL.md` não invalidam a sessão; `command graft`
   continua invalidando.
3. **Isolar o Codex.** Feito (D-210). Uma sessão cujo programa é `codex` recebe um `HOME`
   próprio, sem as skills do usuário, e `CODEX_HOME` aponta para o Codex home real, onde está
   a credencial.
4. **Nota maior que a parte da memória.** Feito (D-210). `add_memories` corta `sources` do
   fim antes de desistir da nota. O texto da nota permanece. O contrato do D-184 muda nisso.
5. **Pergunta de relevância.** Feito (D-210). A barra de 0,60 não mudou. A pergunta passou a
   `memory-prompts/v2`: se a memória registra uma mudança, uma decisão ou um fato de que a
   tarefa depende. O efeito no gate de custo só a rodada paga mede.
6. **Refazer a etapa 2 nos braços A e B** depois dos itens 1, 4 e 5, com o binário novo. Um
   braço não se compara com o A de outra rodada: os dois rodam juntos. Não refeita: é rodada
   paga, e o corpus não está nesta máquina.
7. **Refazer a etapa 3 (Codex)** depois dos itens 1 a 3 e com cota: a rodada de 60 sessões
   esgotou o limite de uso da conta depois de cerca de 44 sessões. Não refeita, pelo mesmo
   motivo.
8. **Dois repositórios a mais.** O instrumento pede três; só o `ceci_app` foi medido.

### Comandos

Compilar e fixar os binários numa pasta (o `versions.json` da saída recusa binário trocado no
meio de uma rodada):

```sh
cargo build --release --features online
mkdir -p $T53/bin && cp target/release/ripwire-eval target/release/ripwire-broker $T53/bin/
```

Etapa 2 (Claude Code), cerca de 50 s e US$ 0,35 por sessão; a rodada é retomável, basta repetir
o comando:

```sh
cd $T53 && bin/ripwire-eval run --corpus corpus/corpus3.json --out evalN/out \
  --arms broker-online,broker-memory,broker-memory-deterministic --repeats 3 \
  --broker $T53/bin/ripwire-broker --timeout-s 900 --shuffle 1 --memory-debug-log
python3 corpus/analyse2.py evalN/out
```

Etapa 3 (Codex). **Antes, faça um backup de `~/.codex/config.toml`**: o Codex acrescenta uma
entrada `[projects]` por diretório de trabalho, que depois precisa ser tirada à mão.

```sh
cp -p ~/.codex/config.toml ~/.codex/config.toml.bak-$(date +%Y%m%d-%H%M%S)
cd $T53 && bin/ripwire-eval run --corpus corpus/corpus3.json --out evalM/out \
  --arms broker-online,broker-memory --repeats 1 \
  --broker $T53/bin/ripwire-broker --timeout-s 900 --shuffle 1 --memory-debug-log \
  --agent-cmd 'codex exec --json --ignore-user-config --skip-git-repo-check --sandbox workspace-write -m gpt-6.1-sol -c model_reasoning_effort="medium" {codex_mcp}'
```

Precisa de `RIPWIRE_BROKER_JEV_API_KEY` no ambiente. Use uma saída (`--out`) nova por rodada.

### Como ler o resultado

Os gates do PRD jev-mem §14, na seção "sessões pareadas" da análise, linha "com histórico
relevante": acerto do braço não abaixo de A; mediana de tokens até 0,90 de A; latência de
`context_for_task` sem piora acima de 5%. Publicar sempre o intervalo de confiança e o destino
de cada leitura (entregue, recusada, obsoleta, cortada pelo orçamento). Resultado novo vira
entrada no `spec/changelog.md` e atualiza a T5.3 em `spec/plan/jev-mem-plan.md`.

### Armadilhas desta rodada

- Uma sequência cuja mudança atravessa a suíte de testes (`horizon`) custa 15 minutos e US$ 2
  por sessão e não mede a memória. Rodar cada sequência nova uma vez antes da rodada paga.
- O teste `the_report_separates_ingestion_retrieval_and_agent_latency_and_records_versions`
  falha de vez em quando na CI por 1 ms (299 contra 300). Rodar o job de novo resolve.

## Pendências conhecidas, fora das medições

- **Plugin do Claude Code:** as pendências do mantenedor no §5a do
  [plano](spec/plan/mod-plan.md#5a-pendências-do-mantenedor). Numa sessão `claude --plugin-dir
  integrations/claude-code`: o workspace que o servidor recebe (P1), os hooks clássicos (P2), o
  interruptor mod ↔ clássico, a ordem `tool.call` ↔ `PostToolUse`, o `$.state` depois de um reload e
  o `bashEditDiff` (P6), a faixa e o `/ripwire-status` (P7). Depois, instalar pelo marketplace (P3) e
  medir (P8); com as medições saem a T3.4 e a T6.1. O plugin já fixa a `v0.1.1` (D-217); o
  merge que leva o pin ao marketplace continua com o mantenedor.

- **Barra de status: o campo `agent` (§24.8) nunca foi visto num payload real.** A validação do
  D-128 rodou sem `--agent`, e nenhum dos 121 payloads o trouxe. Uma sessão com `--agent`, gravada
  pelo `capture.sh` do roteiro (`~/projects/ai/CECI/statusline-manual/`, pasta local do mantenedor,
  não versionada), fecha isso.
- **T3.11, primeira tentativa (D-168):** três sessões reais do Claude Code 2.1.296 num repositório
  sintético, com `serve --online --memory`. Coleta, ingestão e enriquecimento funcionaram (4
  memórias), e a leitura visitou as 4 e perguntou ao Jev (22 perguntas, 1 request), mas **não
  manteve nenhuma** (`stop=empty`). Sem memória entregue, o consumo pelo host segue sem validar; o
  que falta saber primeiro é por que a leitura rejeita memórias do mesmo arquivo da tarefa.
- **Por que a leitura rejeita (D-171):** reproduzido com `--log`. O Jev deu 0,20 e 0,16 de
  relevância às duas observações automáticas, contra a barra de 0,60 (`ENTRY`), porque o texto diz
  que uma análise rodou sobre o arquivo e não diz sobre o quê. Uma nota explícita no mesmo store,
  para a mesma tarefa, teve 0,91 e foi entregue: a leitura funciona. O PRD v0.4 §5.2 libera o texto
  enriquecido (`memory-observation/v2`: nomes de símbolos, dependentes e testes, e os `kind` dos
  achados; nunca assinatura, corpo, valor ou diff).
- **T3.12 implementada, aceite não passou (D-172):** com os nomes no texto, a observação de edição
  foi de 0,20 para 0,48 de relevância e a de conclusão de 0,16 para 0,22; a barra é 0,60 e
  `kept=0`. Uma rodada, uma tarefa. A observação diz o que foi analisado e não o que mudou, e a
  tarefa pedia o segundo. Dois limites conhecidos do que foi feito: o envelope já vem cortado pelo
  orçamento e sem o que a sessão já recebeu, então `Dependentes` e `Testes ligados` podem vir
  menores do que a análise achou; e um símbolo com `api_key`, `token=` ou parecido no nome recusa
  a observação inteira, pela mesma varredura dos paths.
- **Nota do agente (T3.13, D-173):** nenhum acréscimo estruturado ao texto cruzou a barra (nem o
  valor antigo e o novo: 0,56), e o molde enxuto não subiu a nota (0,32 contra 0,34). O que a
  leitura aceita é texto que explica o comportamento. Por isso `context_before_finish` ganhou
  `note` (até 500 bytes, varredura de segredo e PII, nunca muda a resposta, ignorada sem
  `--memory`). Os hooks não têm nota.
- **Bloco C rodado (D-176):** o Claude Code 2.1.296 só escreve a nota quando a **descrição da
  tool** pede; com a condição "With --memory only" na frente ele não escrevia, porque não sabe
  se o servidor guarda memória. Corrigido: 2 de 2 sessões escreveram, e a nota voltou na sessão
  seguinte (0,67, perto da barra de 0,60). Não ficou demonstrado que o agente **usa** a memória:
  falta uma sessão de controle sem ela. O Codex 0.161.0 não alcançava as tools
  do servidor, porque ele só falava o MCP stateless de `2026-07-28`.
- **O servidor atende clientes de um MCP anterior (D-177):** `initialize`, `ping`, `tools/*` e
  `resources/*` sem o `_meta` por pedido, pelo gancho de pedidos fora do protocolo do SDK e pelos
  mesmos tratadores. Com isso o Codex chama as três tools e escreve a nota (2 de 2 sessões).
  **A nota do Codex não foi entregue** (0,33 contra 0,60; a do Claude Code teve 0,67): a entrega
  depende de como o agente redige a nota. O D-178 pôs na descrição do campo o que escrever
  (arquivo, símbolo, o que ele passou a fazer) e um exemplo; com isso as notas dos dois hosts
  foram entregues em 4 de 4 rodadas (0,65 a 0,81). O exemplo molda a nota: as quatro começaram
  por "In src/auth.py,". Foi medido numa tarefa e num repositório pequeno; a T5.3 é quem diz se
  vale em geral.
- **Sessões de controle (D-179): a memória chega e não muda o que o agente faz.** Cenário feito
  para a memória importar (um teste novo contradiz a mudança da sessão anterior). Com e sem
  memória, o Claude Code desfez a mudança anterior (3 de 3 e 3 de 3) e o Codex a manteve e
  corrigiu o teste (2 de 2 e 2 de 2). Nos dois braços o agente leu o histórico no git. A nota diz
  o que mudou, não que a mudança foi pedida.
- **A nota diz por quê (D-180), e isso muda o que o Claude Code faz.** A descrição do campo pede
  o motivo; a nota passou a trazer "at the user's request". No mesmo cenário, 0 de 5 sessões com
  memória desfizeram a mudança (pararam, citaram a nota e perguntaram), contra 6 de 7 sem memória
  e 3 de 3 com a nota antiga; e fizeram menos passos (mediana 5 contra 11,5). É a primeira
  medição em que a memória muda um resultado. No Codex o cenário não discrimina: ele já mantinha
  a mudança sem memória. **O que segura a promoção agora** é a T5.3 (se isso vale fora de um
  cenário) e um caso que discrimine no Codex.
- **Etapas 2 e 3 da T5.3 (D-185 a D-187): `--memory` não é promovido; o braço B não passa no
  gate de custo.** Rodada completa no `ceci_app` (270 sessões, 13 sequências, braços A, B e C):
  acerto A 34/37, B 37/37, C 32/34; tokens com histórico relevante B 0,99 (IC 0,87 a 1,07), C
  0,89 (IC 0,82 a 1,02); latência sem piora. O classificador recusa metade das leituras
  relevantes (21 entregues em 43); com entrega, 0,92. Uma nota com muitas fontes passa da parte
  da memória e sai `budget_omitted`. O `ripwire-eval` lê o Codex (`{codex_mcp}`), mas a rodada do
  Codex parou no limite de uso (4 pares válidos). O D-210 corrigiu o guarda, isolou o Codex,
  passou a cortar `sources` da nota grande e trocou a pergunta de relevância. O `ceci_app` vivo
  já não traz o graft. Falta refazer as etapas 2 e 3, em rodada paga.
- **A memória aceita entra no orçamento (D-184).** Contrato novo do §10.9: dentro da parte dela
  (3 registros, 600 tokens, 20%), a memória entra mesmo com o orçamento cheio e os itens de menor
  prioridade cedem, corpo primeiro; riscos e testes nunca. Conferência real: 4 notas aceitas, 4
  entregues, nenhum `budget_omitted`. O classificador recusou as outras 4 leituras: a pergunta de
  relevância é o próximo ponto, e o gate de custo do §14 precisa de nova medida com o braço A.
- **Etapa 1 da T5.3 (D-183): `--memory` não é promovido; o orçamento corta metade das notas
  aceitas.** Avaliação reduzida no `ceci_app` (132 sessões, US$ 44,47): acerto igual nos dois
  braços; com a memória entregue a sessão gasta 27% menos tokens, mas ela chega em 7 de 25
  sessões com histórico relevante e a mediana do conjunto cai só 3% (gate: 10%). Em 8 leituras o
  classificador aceitou a nota e `add_memories` a tirou (`budget_omitted`): a estrutura enche os
  2.500 tokens e a memória leva a sobra. Resolvido no D-184 (a memória entra no orçamento), e a
  etapa 2 rodou no D-186.
- **Etapa 0 da T5.3 (D-182): o instrumento encadeia sessões, e a primeira fumaça num repositório
  real não entregou a nota.** `ripwire-eval` ganhou `"continues": true`, o dreno do braço B entre
  sessões, `--shuffle`, `finish_notes` e `--memory-debug-log`. A fumaça no `ceci_app` achou e
  corrigiu um defeito (`mode: debug` sem stack trace devolvia erro e a memória nem era lida;
  agora explora, com `no_trace_frames`) e mostrou que a nota, escrita em 7 de 7 sessões, não foi
  entregue em nenhuma leitura: 0,59 contra a barra de 0,60. A avaliação reduzida (10 sequências,
  braços A e B) diz a taxa de entrega em dez cenários.
- **A nota com o porquê não faz o agente hesitar (D-181).** Era o risco do D-180. Pedido novo e
  legítimo de mudar o mesmo valor: os dois hosts mudaram de imediato, com a nota no envelope ou
  sem ela, no mesmo número de passos. Para esse pedido a própria leitura deixa a nota de fora
  (relevância 0,45): a barra de entrada faz o trabalho dela. Quando a leitura estoura o prazo ela
  entrega as âncoras sem a validação do Jev (`degraded: true`, D-156), e foi assim que a nota
  chegou numa das sessões; o agente obedeceu do mesmo jeito. Uma tool nova tem de ser alcançada
  pelos dois dialetos: `tests/mcp_surface.rs::a_client_of_an_older_mcp_initializes_lists_and_calls`
  é o teste que segura isso.
- **SLO do `hook --memory` (D-170):** medido pelo cronômetro do próprio hook, p95 de 9,5 a 9,9 ms
  contra 10. A folga é de meio milissegundo, e quase todo o custo é a observação (admissão e
  gravação durável). Medido de novo com a T3.12: p95 de 9,6 a 9,8 ms e p99 de 10,0 ms em 5 rodadas.
- **O hook não força mais o disco (D-174):** 81% daquele custo eram dois `sync_all` (arquivo e
  diretório do spool), e o estado da sessão e a status line pagavam mais dois em todo hook. Agora
  o hook grava por temporário e rename, sem forçar; o servidor e os comandos continuam forçando.
  O acréscimo do `--memory` caiu para p95 de 1,9 a 2,0 ms. `tests/hook_durability.rs` conta os
  syncs do processo (`state::forced_syncs`) e por isso tem um teste só: não acrescente outro
  nesse arquivo. O que sobra de custo num hook com
  análise é a consulta ao Ripwire, que cresce com o repositório: cerca de 160 ms num repositório
  de 2 arquivos, 475 ms num de 2.573 e 1.030 ms num de 11.238. Um servidor vivo atendendo os
  hooks pouparia de 75 a 100 ms por hook em qualquer tamanho (47%, 19% e 10%), não a consulta.
  A janela de 1 s que segura edições seguidas (`edit_interval_ms`) era contada do início do hook
  e, com análises acima de 1 s, não segurava nada; desde o D-175 conta do fim da resposta, no
  binário e no mod. Numa rajada de 12 edições no `ruff`, as análises caíram de 12 para 3 ou 4.
  Edições espaçadas por mais de 1 s continuam todas analisadas, cerca de 1 s cada: aí o custo é
  a consulta ao Ripwire, e nada feito até aqui mexe nela.
- **A chave:** `RIPWIRE_BROKER_JEV_API_KEY` guarda a credencial de um provider por vez: confira
  qual está lá antes de uma chamada real.
- **D-209 e D-215:** remedido em 2027-01-02. O 0.6.8 continua mais lento que o 0.6.5 no gate, e o
  0.7.3 também, além de atrasar o prompt e a edição. O intervalo entre o hook e a tool quente é o
  caminho frio da mesma chamada. Falta o reporte ao ripwire, que é do mantenedor. A medição
  confirma a recusa de um daemon só para os hooks. Em 2027-01-02 o ripwire do `PATH` nesta
  máquina passou a ser o 0.7.3; o 0.6.8 ficou em `~/.local/bin/ripwire-0.6.8`.
- **GitHub, conferido em 2027-01-02:** `secret_scanning` e `secret_scanning_push_protection`
  estão desligados; o environment `release` existe, sem regras de proteção e sem restrição a
  tags `v*`; o único ruleset é o de branch `protect`.
- **Fase 6:** inteira. A política de falhar em CI com `strict=true` (§21.4) depende dela.
- **`sha2` e o SDK** (D-214): o `rust-mcp-sdk` pinado é o 2.4.0, com `sha2` 0.11. A linha que
  recusava o 0.11 saiu do `dependabot.yml`. O SDK continua ignorado pelo Dependabot: o pin só
  se move por decisão.
- **Auditoria de 2026-10-04, o que ficou:** o código sem uso saiu no D-167, que lista o que ficou e
  por quê (costuras de teste, `Role::{Config, Test, Risk}` reservados no schema v1,
  `Outcome::Failed`). Seguem as simplificações maiores do D-143 (`read_with`, `commit_*`, batches de
  controller e consolidate, `admit`/`admit_note`).
- **Memória, registrado nas Fases 2 a 5 (D-138 a D-142):** o cache de decisões da leitura julgada
  pelo Jev (o hook entrega pela seleção determinística, D-211; `--memory-read-request-limit 0`
  no servidor não serve nada), as notas derivadas fora
  dos 5 s da rodada, a cadência fora do `memory status`, e os demais itens dos D-140 e D-142.
- **Diagrama:** `spec/diagrams/` não se atualiza sozinho (refeito no D-167, com a Cloudflare). Quem
  mudar a topologia edita o JSON e roda o `deliver` do archify de novo, com `--repo-root` apontando
  para este checkout e o `meta.repository.revision` no commit conferido (D-115, D-132, D-151). O
  archify é um skill, em `~/.agents/skills/archify/`, não um comando no `PATH`.

## Armadilhas já pisadas

Cada uma custou uma conclusão errada antes de ser achada. O changelog conta seis "notas de método".

- **Um pipe devolve o status do último comando.** `cargo test | tail` e `… && echo ok` passam com o
  build quebrado. Verificar com `if cargo …; then`, sem pipe.
- **No zsh, `$var` sem aspas não vira várias palavras.** `"--features online"` num laço chega ao
  cargo como um argumento só. Numa rodada de mutações, o cargo recusa o argumento, sai com erro, e
  a mutação aparece "morta" sem teste nenhum ter rodado (D-140): conferir no log que a falha foi
  um `panicked` do teste esperado.
- **Restaurar um arquivo com mtime antigo engana o cargo.** Ele não recompila e o teste roda o
  binário velho. `touch` nos fontes depois de mutações.
- **Teste que depende de tempo passa pelo motivo errado sob carga.** Com 100 ms de `sleep` no `git`
  falso, o teste das duas impressões lentas seguidas (limite de 50 ms) passava em paralelo porque o
  prazo de 500 ms estourava sob carga, não pela regra testada. Com 60 ms ele só passa pela regra
  (D-129). Folga pequena acima do limite, e mutação para confirmar.
- **O CI não tem identidade git.** Teste que faz commit passa `-c user.email=… -c user.name=…`, como
  o `common::sample_repo`.
- **O `master` é protegido** (checks `default` e `online` obrigatórios, `enforce_admins`, e o branch
  precisa estar em dia com a base). Tudo entra por PR, e os PRs entram por merge commit ("Merge pull
  request #N", assim desde pelo menos o #68). Dois PRs abertos ao mesmo tempo: depois de mesclar o
  primeiro, o segundo é recusado ("not up to date"); `gh pr update-branch N` traz o `master`, o CI
  roda de novo e aí ele entra (#83). Um push num branch de PR já mesclado não volta ao `master`: foi
  o que gerou o #29.
- **O canal `stable` do Claude Code pode estar atrás.** Em 2026-10-06 o `stable` era o 2.1.285 e
  o `latest` o 2.1.292; `claude update` não saía do 2.1.285, e o updater voltava a ele. A saída foi
  `autoUpdatesChannel: "latest"` e `minimumVersion` no `~/.claude/settings.json` e `claude install
  <versão>` com as sessões antigas fechadas: uma sessão aberta reaponta o `~/.local/bin/claude`
  (D-161). Conferir com `readlink ~/.local/bin/claude`.
- **O kit de testes do mod não carimba `origin`.** Um `$.prompt.submit` do próprio mod volta ao
  `prompt.submit` dele no kit; o mod se reconhece pelo texto que guardou no `$.state` (D-159). E o
  `claude plugin validate` recusa `export {}` no `types/index.d.ts`.
- **Dois testes de memória falham sob carga e passam isolados**
  (`memory_controller::auth_failures_suspend_the_worker_until_reauthorized`,
  `memory_retrieval::hashes_and_generation_are_revalidated_right_before_delivery`, `Err(Locked)`).
  Já existiam antes do plugin (D-158). Rodar de novo, isolado, antes de concluir que algo quebrou.
- **A barra de status testada à mão precisa de `session_id`.** O retrato é achado por `(host,
  session_id, raiz)`; um JSON de teste sem ele nunca acha nada. Antes do D-163 isso aparecia como
  `hooks sem dados` e mandava investigar hooks que funcionavam; agora aparece `hooks sem sessão`.
  O `session_id` de uma sessão do Claude Code é o nome da pasta dela no scratchpad.
- **O repositório saiu de `~/projects/ai/CECI/ripwire-broker` para `~/projects/ai/ripwire-broker`,**
  e hoje há um clone em cada caminho: conferir em qual a sessão está. O que guardava o caminho absoluto quebrou em silêncio: o `statusLine` do
  `.claude/settings.local.json` (a barra some, sem erro) e o registro do `cargo install`. O local agora
  usa `"${CLAUDE_PROJECT_DIR:-.}/.claude/statusline.sh"`, e o script não passa `--workspace` (a barra
  o lê do stdin). Os `--workspace` do `.claude/settings.json` e do `.mcp.json`, que o `install`
  escreve, continuam absolutos: mudar o repositório de lugar pede rodar o `install` de novo.
- **`cargo install` não lembra as features.** O binário em `~/.cargo/bin` tem `online`; reinstalar
  sem `--features online` tira o cliente HTTP em silêncio. `cargo install --path . --features online
  --locked`; o `~/.cargo/.crates2.json` diz com que features foi instalado.
- **Teste compilado numa worktree lê os arquivos dela.** O `env!("CARGO_MANIFEST_DIR")` fica no
  binário do teste. Duas worktrees com o mesmo `CARGO_TARGET_DIR`, ou uma worktree movida, rodam
  um binário que lê a árvore errada, e uma mutação aparece "sobrevivente" sem ter sido testada
  (D-200). Um alvo por worktree; depois de mover, `touch tests/*.rs` antes de rodar.
- **O repositório é público.** Detalhes dos repositórios privados do corpus não entram em commit,
  changelog nem PR.
- **A suíte do repositório A abre uma porta fixa, e parte dos testes lê a data.** A porta é da
  configuração de teste, então vale para toda execução: duas suítes ao mesmo tempo, e a segunda morre
  com `eaddrinuse` e o `check` conta como falha. A data é de alguns testes: num `fix` antigo, eles
  envelhecem com o calendário. Medido no corpus de diagnóstico (D-121).
- **O corpus usa um Postgres compartilhado.** As migrações do repositório A têm efeitos globais no
  cluster: rodar uma validação ou rodada por vez, e sem outra sessão trabalhando no A.

## Convenções

- **TDD por costura pública:** teste vermelho antes, nos arquivos de `tests/`; nada de testar
  função privada.
- **Mutação para provar que um teste morde.** Já pegou meia dúzia de testes que não testavam nada.
- **Toda decisão vira uma entrada `D-NNN` em `spec/changelog.md`,** em português: linha no índice
  do topo e seção no fim. O índice é crescente, do D-001 ao último, uma linha por decisão: a
  linha nova vai no fim dele (D-201). A skill `decision-entry` faz isso.
- **Commits e PRs em inglês;** código e comentários também. Docs de `spec/` em português.
- **Spec nova parte do `spec/TEMPLATE.md`** (D-199): contexto e problema, objetivos e não
  objetivos, critérios de aceitação em Dado/quando/então numerados, falhas e comportamento
  obrigatório, como desfazer, decisões relacionadas, status e data. Os documentos existentes não
  são reformatados.
- **Nada de dependência nova sem motivo:** o grafo do build padrão é uma promessa (CA-10).
- **A sessão do agente roda com o login do mantenedor (D-192, risco aceito).** `git push` para o
  `master`, tags, releases, `gh pr merge` e aprovações de environment são sempre do mantenedor,
  mesmo que o comando funcione; o agente commita localmente. A lista completa do que pede um
  humano é a seção "Ask before" do `AGENTS.md`.
