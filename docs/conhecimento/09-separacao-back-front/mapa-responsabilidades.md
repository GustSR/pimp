---
id: mapa-responsabilidades
titulo: Mapa de responsabilidades: o que é do back e o que é do front
tipo: mapa
status: conferido no código (2026-12-06)
data: 2026-12-06
tags: [arquitetura, refatoracao, back, front, responsabilidades, duplicidade]
---

# Mapa de responsabilidades: o que é do back e o que é do front

**Objetivo:** cada regra deve ter um único dono. O front só mostra e envia comandos. O back decide.

Referências de linha conferidas em 2026-12-06. Números de linha podem mudar depois de edições.

## Resumo

- **Hoje há dupla fonte de verdade** em pelo menos cinco pontos: troca de faixa, cálculo da linha atual, ajuste (offset), letra (fallback no front) e status de conexão.
- **O loop de consulta está no front** (`useTauri.ts:358-498`). O back só responde. Quem decide quando pedir ao Spotify é a tela.
- **Há código de simulação dentro da lógica real** (dados falsos com `Date.now()` quando `DEMO_MODE` falha). `DEMO_MODE` está `false`, mas o código continua no caminho.
- **Há funções de ajuste no back sem caminho de chamada** (`sync_engine.rs:169` `adjust_offset`) e comandos chamados pelo front que o back não registra (`set_anchor_offset`, `get_track_anchors` etc.).

## Tabela de responsabilidades

Legenda da coluna "Hoje": **Back**, **Front** ou **Duplicado** (existe nos dois lados).

| # | Responsabilidade | Hoje | Onde está | Dono proposto | Observação |
|---|---|---|---|---|---|
| 1 | Login OAuth e troca de token | Back | `spotify.rs:102`, `spotify.rs:657` (refresh) | Back | `client_secret` usado na troca (`spotify.rs:631-633`, `670-672`). Trocar por PKCE é outra etapa |
| 2 | Renovar token após falhas seguidas | **Front decide, back executa** | `useTauri.ts:~460-480` (contador `noDevicesCount`, cooldown de 30 s) | Back | A regra "10 tentativas e 30 s" deveria estar no back |
| 3 | Consultar o Spotify (`currently-playing`, `/me/player`) | Back | `spotify.rs:146` | Back | Chamado pelo front a cada 1 s |
| 4 | Loop de consulta (quando perguntar) | **Front** | `useTauri.ts:358` (`while` com `setTimeout` de 1000 ms em `:498`) | Back | O back deveria rodar o loop e avisar a tela |
| 5 | Detectar troca de faixa | **Duplicado** | Front: `lastTrackId` (`useTauri.ts:~352`). Back: `update_track` compara id (`sync_engine.rs:86`) | Back | Front deveria só receber "faixa mudou" |
| 6 | Guardar faixa atual e posição | Back e Front | Back: `sync_engine.rs` (estado). Front: `currentTrack`, `progress` no store (`store/index.ts`) | Back | Front deve guardar um espelho do estado, não uma cópia independente |
| 7 | Atualizar posição (`update_progress`) | Back, **sem caminho de chamada** | `sync_engine.rs:129` (grep: sem chamadas) | Back | Hoje a posição só entra via `update_track` (`lib.rs:34-39`) |
| 8 | Buscar letra (LRCLIB) | Back | `lyrics.rs:48`, `sync_engine.rs:269` | Back | Chamada no caminho normal. Front também chama `get_lyrics` como segunda tentativa (`useTauri.ts:~392-405`) |
| 9 | Parser LRC | Back | `lyrics.rs` | Back | O front tem `services/lyricsService.ts`, não usado (ver item 19) |
| 10 | Cache de letra em disco | Back | `cache.rs:52`, `cache.rs:81` | Back | Nome do arquivo sem sanitizar (`cache.rs`, documentado) |
| 11 | Letra falsa quando a busca falha | **Front** | `useTauri.ts:~67-129` (`generateGenericLyrics`, "Demo Mode - Simulated") | Remover | Mostra letra que não é da música. Não deveria existir |
| 12 | Música falsa quando o Spotify falha | **Front** | `useTauri.ts:14-65` (Bohemian Rhapsody), `:~180-205`, `:~425-450` | Remover | Usa `Date.now()`. Código morto com `DEMO_MODE=false`, mas ativo no código |
| 13 | Ajuste de tempo (setas ±100/±500 ms) | **Duplicado** | Front envia (`useTauri.ts:246-260`, `:546-562`). Back grava em `OffsetManager` (`lib.rs:69-79`). Tela lê `sync_engine.global_offset` (`LyricsDisplay.tsx:48`) | Back (uma fonte) | Bug F-01 |
| 14 | Guardar ajuste por música | **Três lugares** | `offset_manager.rs` (`OffsetManager`), `cache.rs:103-122` (`track_offset`), `sync_engine.global_offset` (memória) | Back (uma fonte) | Escolher um arquivo e um formato |
| 15 | Reset do ajuste (tecla R) | Front pede, back faz | `useTauri.ts:132` → `lib.rs:56-60` → `sync_engine.rs:214` | Back | Caminho OK, mas usa o `sync_engine`, não o `OffsetManager` |
| 16 | Ajuste por âncora (ponto no tempo) | **Front chama, back não expõe** | `useTauri.ts:262-320` (`set_anchor_offset`, `remove_anchor_offset`, `reset_track_offsets`, `get_track_anchors`, `get_current_offset`). `offset_manager.rs:131-203` tem as funções | Decidir: manter ou remover | Funções existem no back, mas sem comando. O front falha ao chamar |
| 17 | Cálculo da linha atual | **Duplicado** | Back: `sync_engine.rs:248-267` (`get_state`). Front: `LyricsDisplay.tsx:36-56` | Back | A tela deve receber o índice pronto |
| 18 | Rolagem manual das linhas (setas ↑ e ↓) | Front | `LyricsDisplay.tsx:60-90` (`manualScrollOffset`) | Decidir | Muda a linha mostrada sem mudar o tempo. Concorre com o item 17 |
| 19 | Serviços de letra e ajuste no front | Front, **não usado** | `src/services/lyricsService.ts` (240 linhas), `src/services/offsetCache.ts` (chama `load_offset_cache` e `save_offset_cache`, sem registro no back) | Remover | Ver item 20 |
| 20 | Comandos chamados pelo front e não registrados | Erro | ~15 `invoke` sem registro em `lib.rs:209-216` (ex.: `clear_lyrics_cache`, `set_anchor_offset`, `load_offset_cache`) | Registrar só o que for usado | Só 6 comandos existem |
| 21 | Atalhos de teclado (captura) | Front | `useTauri.ts:583-641` | Front | Só capta a tecla e chama o comando. OK |
| 22 | Atalho Ctrl+L (limpar cache) | Front chama, back não registra | `useTauri.ts:236` → `clear_lyrics_cache` (não existe em `lib.rs`) | Back (registrar comando) | `cache.rs:192` já tem a função |
| 23 | Estado de conexão e erro | **Front decide** | `setConnected`/`setError` em `useTauri.ts` (ex.: `:367-368`, `:487-494`) | Back informa, front mostra | Hoje o front deduz "conectado" pelo sucesso da chamada |
| 24 | Mensagens (`alert`) | Front | `useTauri.ts:525`, `:541` | Front | Só apresentação. Mas `alert` bloqueia; trocar por aviso na tela |
| 25 | Estado pausado | Back (`sync_engine.rs:102`, `:122`) | Back calcula `is_paused`; front também lê de `syncState` | Back | Já é do back |
| 26 | Janela transparente, sempre no topo, arrastar | Back e Front | Back: `lib.rs:162-205` (Windows), `tauri.conf.json`. Front: `App.css`, `data-tauri-drag-region` | Front para visual, Back para janela | Não é da lógica de sincronia |
| 27 | Configuração (client ID, redirect, caminhos) | Back | `config.rs` | Back | O front não tem |
| 28 | Store (Zustand) | Front | `store/index.ts:1-109` | Front (espelho) | Deve guardar o último estado recebido do back, sem calcular nada |

## Código do back sem uso (verificado por grep)

- `spotify.rs:471` `start_polling`: sem chamadas.
- `sync_engine.rs:129` `update_progress`: sem chamadas.
- `sync_engine.rs:384` `set_user_scrolled`: sem chamadas.
- `sync_engine.rs:390` `get_cache`: sem chamadas.
- `sync_engine.rs:169` `adjust_offset`: sem chamadas (o comando `adjust_offset` usa o `OffsetManager`).
- `offset_manager.rs`: `get_offset_for_timestamp`, `set_anchor_offset`, `remove_anchor`, `reset_track_offsets`, `get_track_anchors` sem comando registrado.

## Código do front sem uso (verificado por import)

- `components/TrackInfo.tsx`, `components/TrayControls.tsx` (não importados por `App.tsx`).
- `services/lyricsService.ts`, `services/offsetCache.ts` (importados só por `TrayControls.tsx` e entre si; não entram no caminho da tela).

## Fluxo atual, em uma frase por etapa

1. O front, em loop de 1 s, chama `get_current_track` e `get_sync_state` (dois `invoke` por ciclo).
2. O back consulta o Spotify e atualiza o `sync_engine`.
3. O front decide se a faixa mudou e pede a letra, com fallback próprio.
4. O front calcula a linha com `progress + global_offset` (`LyricsDisplay.tsx:48`).
5. A seta ajusta o `OffsetManager`, que a tela não lê.

## Próximo passo sugerido (não executado)

1. Escolher o dono do ajuste (item 13 e 14). É o que resolve o bug F-01.
2. Mover o loop de consulta para o back (itens 4 e 5).
3. Tirar a lógica de linha do front (item 17) e a simulação (itens 11 e 12).
4. Limpar o código morto (itens 19, 20 e os não usados do back).

## Decisões que dependem do dono

- Rolagem manual (item 18): manter como ajuste de leitura no front ou remover?
- Ajuste por âncora (item 16): manter a funcionalidade ou remover as funções sem comando?
- Frequência da tela: polling rápido do back, ou o back enviar eventos quando o estado muda?
