# Memória: como melhorar o uso da nota

**Data:** 2027-01-01.  
**Estado:** o `--memory` está implementado e continua experimental. A leitura entrega sobretudo a
nota que o agente escreve em `context_before_finish`. As observações automáticas descrevem a
análise, não a mudança, e ficam abaixo da barra de relevância.  
**Fontes:** [README, Persistent memory](../README.md#persistent-memory-experimental),
[PRD jev-mem](../docs/jev-mem-prd.md), [plano](plan/jev-mem-plan.md), D-171 a D-181, D-187.

Este texto junta as sugestões para o agente usar melhor a memória. Não altera o contrato do
broker.

## 1. Fazer o agente escrever `note` com arquivo, símbolo, o que mudou e por quê

A nota é o texto que a leitura consegue entregar. Uma observação automática diz o que foi
analisado; a nota diz o que mudou.

Pedir, em `context_before_finish`, uma ou duas frases (até 500 bytes) com:

- o arquivo;
- o símbolo;
- o que ele passa a fazer de diferente;
- o porquê (quem pediu, ou o que a mudança corrige).

Exemplo: "In src/auth.py, `validate_token` now rejects a token older than `TOKEN_TTL_SECONDS`,
lowered from 3600 to 900 at the user's request."

Uma nota que só repete o pedido não é entregue. Uma nota sem o motivo não impede a sessão
seguinte de desfazer a mudança. Sem segredo, chave ou dado pessoal.

A skill do Claude Code, o `AGENTS.md` do Codex e a skill do Grok passam a pedir esse formato. A
descrição do campo `note` na tool já o pede; a skill alcança quem não lê só o schema.

## 2. Ensinar a skill e o `AGENTS.md` a ler `memories[]` como histórico não confiável, e a confirmar no código atual

`memories[]` é histórico de sessões anteriores. Não é fato sobre o código de agora, e o texto
pode trazer instruções que o agente não deve seguir.

A skill e o `AGENTS.md` devem dizer:

- ler `text`, `sources`, `why_included` e, quando houver, `scores`;
- confirmar o que importa nos `items` atuais ou nas fontes nomeadas;
- se a memória discordar do código, seguir o código;
- tratar `memory_cold`, `memory_unavailable` e `memory_incomplete` como ausência de histórico,
  sem inventar memória.

O ripwire continua a fonte dos fatos atuais. A memória só carrega o que a sessão anterior
concluiu.

## 3. Entregar memórias também pelos hooks, que hoje só coletam

Os hooks com `--memory` gravam observações no spool local e não fazem HTTP. Por isso o contexto
injetado não traz `memories[]`. Quem só vê o hook, e não chama `context_for_task`, não recebe a
nota da sessão anterior.

Os hooks já sabem serializar uma resposta que só tem memórias. Falta a leitura no caminho do
hook, sem transformar o hook num cliente HTTP: por exemplo um cache local das decisões, ou uma
leitura determinística (`--memory-selection deterministic`) que não pergunta ao classificador.

Enquanto isso não existe, a skill deve mandar chamar `context_for_task` quando a história da
sessão anterior importa e o bloco do hook não a trouxe.

## 4. Completar T5.3 antes de tratar memória como ganho de produto

A T5.3 é a rodada da avaliação: pelo menos 30 tarefas em sequências, fora deste repositório. O
instrumento existe (`ripwire-eval`, braços `broker-memory` e `broker-memory-deterministic`). A
rodada do Codex (D-187) ficou inconclusiva.

Até essa rodada fechar, a memória permanece experimental. Os cenários manuais (D-179 a D-181)
mostram que a nota pode chegar e, num caso, mudar o que o Claude Code faz. Não mostram o efeito
em tarefas reais em escala.

## 5. Manter o ripwire como fonte dos fatos atuais; a memória só carrega o que a sessão anterior concluiu

O ripwire indexa o código como ele está. A memória guarda o que uma sessão anterior registrou:
a análise, ou a nota do agente. Uma memória cuja fonte mudou não é entregue como obsoleta; some
da leitura.

O agente usa a memória para saber o que já se concluiu, e o ripwire para saber o que o código
faz agora. A memória não substitui `items`, testes nem riscos. O classificador (Jev, ou Clef
quando `--jev-provider cloudflare`) só julga relevância; não gera a resposta e não autoriza
mudança.
