---
id: auditoria-front-back
titulo: Auditoria: o que no front é escolha de projeto e o que é remendo
tipo: auditoria
status: conferido no código (2026-12-06); tempos não medidos
data: 2026-12-06
tags: [arquitetura, front, back, auditoria, ipc, tauri, eventos, justificativa]
---

# Auditoria: o que no front é escolha de projeto e o que é remendo

Complementa o [[mapa-responsabilidades]]. Aqui a pergunta é outra: **há motivo para cada lógica estar onde está?**

## Critério

Uma lógica pode ficar no front por três motivos legítimos em um app desktop:

1. **Apresentação:** tipografia, tema, cor, animação, layout.
2. **Captura de entrada:** teclado, arrastar a janela, foco.
3. **Estado efêmero de tela:** posição de rolagem, aba aberta, hover.

Fora disso, a lógica deveria estar no back se for uma das seguintes:

- regra de tempo ou de letra;
- rede, cache ou autenticação;
- dado que precisa sobreviver a recarregar a janela ou que afeta mais de uma tela;
- fallback que inventa dado.

Um motivo de **desempenho** só vale se houver medição. Não encontrei nenhuma medição no repositório.

## Evidências encontradas

| Achado | Onde | O que mostra |
|---|---|---|
| Única justificativa explícita no front para estar no front | `LyricsDisplay.tsx:66` | Rolagem por teclado porque "wheel não funciona com webkit drag". Motivo de plataforma, válido |
| Cálculo da linha roda a cada atualização de progresso, não a cada quadro | `LyricsDisplay.tsx:36-56` (`useMemo` com dependências `progress` e `global_offset`) | O progresso só muda a cada poll (`useTauri.ts:371`). Não há interpolação nem animação ligada à linha. Logo, o motivo "tela precisa de animação suave" não se aplica ao código atual |
| Nenhuma animação na tela ao vivo | `LyricsDisplay.tsx` não importa `framer-motion`. Só `TrackInfo.tsx` importa, e ele não é usado | Não há ganho visual de calcular a linha no front |
| O back emite eventos que ninguém escuta | `sync_engine.rs:113` (`track_changed`), `:326` e `:348` (`lyrics_found`). `emit_event` em `:67`. O front não tem nenhum `listen` (grep vazio) | O back foi desenhado para enviar eventos. O front ficou com polling. **Mudança de rumo não documentada** |
| Comentários de "correção" no caminho da letra | `useTauri.ts:70` ("CRITICAL: ALWAYS try real backend first"), `:386` ("CRITICAL FIX: Check for real lyrics in syncState FIRST") | Lógica do front foi remendada para compensar o back, não planejada |
| Simulação no caminho real | `useTauri.ts:14-65`, `:67-129`, `:180-205`, `:425-450` | Código de demonstração que nunca deveria estar no caminho de produção. Sem justificativa no código |
| TODO de âncoras no back | `sync_engine.rs:188` ("TODO: Implement anchor points") | O front chama comandos de âncora que o back não tem |
| Código de letra duplicado e sem uso | `services/lyricsService.ts:232` (filtro de "hmm, la, na..."), não importado pelo caminho da tela | Regra de texto no front, sem uso. Se for útil, pertence ao back (`lyrics.rs`) |
| Comentário "Workaround" no back | `spotify.rs:170` (log quando não há dispositivo) | Apenas log. Não é um problema de arquitetura |

## Classificação do front

### A. Legítimo no front (manter)

- Renderização das três linhas, tipografia, tema, janela transparente (`App.css`, `data-tauri-drag-region`).
- Captura de teclado e de arrastar (`useTauri.ts:583-641`). Só deve **enviar o comando** e não decidir o efeito.
- Rolagem por teclado por causa do webkit (`LyricsDisplay.tsx:66`).
- Mensagens na tela (hoje `alert()`, que bloqueia; trocar por aviso não bloqueante).

### B. Remendo (mover para o back ou remover)

- Loop de consulta a cada 1 s (`useTauri.ts:358-498`). O back já emite eventos.
- Detecção de troca de faixa por `lastTrackId` (`useTauri.ts:~352`).
- Cálculo da linha com `progress + global_offset` (`LyricsDisplay.tsx:48`).
- Busca de letra com fallback no front (`useTauri.ts:392-405`).
- Letra falsa e música falsa (`useTauri.ts:14-129`, `:180-205`, `:425-450`). **Remover.**
- Contador de falhas para renovar token (`useTauri.ts:~460-480`). Regra de back.
- Serviços não usados: `lyricsService.ts`, `offsetCache.ts`, `TrackInfo.tsx`, `TrayControls.tsx`. **Remover ou registrar o motivo.**

### C. Ambíguo (depende de decisão)

- **Rolagem manual** (`manualScrollOffset`, `LyricsDisplay.tsx:60-90`). É estado de leitura, então é legítimo. Mas ela soma com a linha calculada e muda a linha mostrada. Se a regra de "qual linha" vai para o back, a rolagem precisa virar um deslocamento que o front envia, ou ficar como estado puramente visual.
- **Relógio para exibição entre polls.** Esta é a única razão séria para o front ter lógica de tempo: para mover a tela suavemente entre duas respostas do back, o front precisaria de um relógio local. Hoje o código **não faz isso**. Se for adicionar, o back envia `posição + instante` e o front só interpola o tempo, sem decidir a linha. Isso é uma decisão de produto/arquitetura, não um fato técnico.

## Sobre o argumento "é mais rápido e mais organizado"

- **Rápido:** a chamada entre front e back (`invoke`) é local, mas **não medi o tempo dela neste app**. A intuição de que "calcular no front é mais rápido" pode estar certa, mas hoje o cálculo no front é trivial (uma busca linear em dezenas de blocos). O custo real é o poll de 1 s, não o cálculo. Medir antes de decidir.
- **Organizado:** o próprio código mostra que a separação atual é a fonte de problemas. Há dois lugares que calculam a linha (`sync_engine.rs:248-267` e `LyricsDisplay.tsx:36-56`), três lugares que guardam o ajuste e dois lugares que buscam letra. Isso não é organização, é duplicidade.

## Resposta direta à pergunta

- **Parte do front é de propósito e faz sentido:** renderização, teclado, janela e rolagem por causa do webkit.
- **Parte não é de propósito, é remendo:** a regra de linha, a troca de faixa, o ajuste, a busca de letra e as simulações.
- **Ponto que não dá para afirmar sem o dono:** se a intenção original era o front calcular o tempo. O repositório não documenta isso, e o histórico git tem só 4 commits sem explicação.

## O que medir antes de decidir

1. Tempo de ida e volta de `get_sync_state` (um log com `Instant::now()` antes e depois do `invoke`).
2. Atraso entre a mudança de linha na tela e o som, com o app atual (método do `modelo-matematico.md`).
3. Quantas chamadas por minuto o app faz hoje (`get_current_track` + `get_sync_state` por ciclo).

## Próximo passo sugerido

Antes de mover qualquer lógica, decidir com o dono se o front terá relógio local (item C). Essa decisão muda o desenho final, e as demais mudanças (ajuste, troca de faixa, letra) são iguais nos dois casos.
