---
id: arquitetura-app
titulo: Arquitetura do LetrasPIP
tipo: referencia
status: confirmado
data: 2026-12-04
tags: [arquitetura, tauri, react, rust, fluxo, arquivos]
---

# Arquitetura do LetrasPIP

## O que é

Janela pequena, sem bordas e transparente, que mostra três linhas da letra (anterior, atual e próxima) da música que toca no Spotify. Sempre no topo, não redimensionável. **Conferido** em `src-tauri/tauri.conf.json` (750 × 220 px).

## Stack

- **Núcleo:** Rust, Tauri 2 (`src-tauri/`). Dependências: `reqwest` (HTTP), `warp` (servidor do login, porta 8888), `serde`, `tokio`.
- **Interface:** React 19, TypeScript, Zustand (estado), Vite (build), Framer Motion, Tailwind listado no README.
- **Testes:** Vitest (62 passam, 19 pulados), Playwright (e2e, não rodado na auditoria).

## Mapa de arquivos

| Caminho | Papel |
|---|---|
| `src/App.tsx` | Tela principal. Liga o polling (`useTauriEvents`) e os atalhos |
| `src/hooks/useTauri.ts` | Polling a cada ~1 s, atalhos de teclado e wrappers de `invoke` |
| `src/components/LyricsDisplay.tsx` | Desenha as três linhas. Calcula o verso atual com `progress + global_offset` |
| `src/components/TrackInfo.tsx`, `TrayControls.tsx` | Componentes sem uso (código morto) |
| `src/store/index.ts` | Estado compartilhado (Zustand) |
| `src/services/lyricsService.ts` | Serviço de letras com fontes que não são usadas (código morto) |
| `src/services/offsetCache.ts` | Cache de ajuste no front, não importado |
| `src-tauri/src/lib.rs` | Ponto de entrada, janela, `AppState`, comandos Tauri |
| `src-tauri/src/spotify.rs` | Cliente da Web API: login, token, consulta da faixa em cascata |
| `src-tauri/src/sync_engine.rs` | Faixa atual, letra, bloco atual, `update_track`, `get_state` |
| `src-tauri/src/lyrics.rs` | Busca no LRCLIB e parser do formato LRC |
| `src-tauri/src/cache.rs` | Cache de letras (disco) e de ajuste |
| `src-tauri/src/offset_manager.rs` | Armazenamento de ajuste (chave: id da faixa) |
| `src-tauri/src/config.rs` | Configuração e caminhos (`dirs::config_dir`, `cache_dir`, `data_dir`) |
| `src-tauri/src-tauri/tauri.conf.json` | Configuração legada de Tauri 1, não usada |
| `src-tauri/spotify_enhanced.rs` | Arquivo fora de qualquer `mod` (código morto) |
| `correcoes/` | Tentativas antigas de transparência do Windows (não usadas) |
| `coverage/`, `playwright-report/`, `test-results/` | Artefatos gerados versionados (não deveriam estar) |

## Fluxo de uma música

1. **Inicialização** (`lib.rs::run`): cria `SpotifyClient`, `SyncEngine` e `OffsetManager`, registra o estado com `app.manage`, inicializa o cache de ajuste e o token em segundo plano.
2. **Polling** (`useTauri.ts`): um `while` assíncrono chama `get_current_track` e espera 1 s **depois** que a chamada termina.
3. **Consulta da faixa** (`spotify.rs::get_current_track`): tenta, em ordem, `currently-playing`, `/me/player` e `recently-played`, com chamadas extras de diagnóstico. Conferido: 1 requisição por ciclo tocando; 3 a 6 parado.
4. **Troca de faixa** (`sync_engine.rs::update_track`): se o id mudou, zera o estado, carrega o ajuste salvo e busca a letra (cache ou LRCLIB). A busca acontece **com o lock do sync_engine preso**.
5. **Letra** (`lyrics.rs`): `search_exact`, depois `search_fuzzy` em `/api/search`, sem duração. O parser lê só o primeiro marcador de tempo por linha.
6. **Tela** (`LyricsDisplay.tsx`): soma `progress_ms + global_offset` e acha o bloco atual. Hoje o `global_offset` que chega à tela é o do `sync_engine`, que **não** recebe o ajuste feito pelas setas (bug F-01).

## Comandos registrados e não registrados

- Registrados (6): `get_current_track`, `get_lyrics`, `adjust_offset`, `reset_offset`, `get_sync_state`, `force_refresh_token`. Conferido em `lib.rs`.
- Chamados pelo front e **não** registrados: cerca de 15 (`clear_lyrics_cache`, `get_musixmatch_lyrics`, `get_lrclib_lyrics`, `set_anchor_offset` e outros). Ctrl+L falha por isso (F-03).

## Armazenamento (macOS)

| O quê | Onde | Observação |
|---|---|---|
| Configuração | `~/Library/Application Support/letraspip/config.json` | Grava valores de exemplo se as variáveis de ambiente não existirem |
| Token do Spotify | `~/Library/Application Support/letraspip/spotify_token.json` | Texto puro, permissão padrão |
| Letras | `~/Library/Caches/letraspip/<artista>_<título>.json` | Nome sem sanitização; barra no nome quebra a gravação |
| Ajustes | `offsets.json` no cache e em `offset_manager` | Três armazenamentos com chaves diferentes |

## Build e execução

- `npm install`, `npm run dev` (front), `npm run tauri dev` (app).
- `cd src-tauri && cargo check --locked` compila no Mac em cerca de 1 min (com 14 avisos de código não usado).
- Build de produção não foi feito; não há configuração de assinatura nem de `macOSPrivateApi`.

## Plataformas

- **Windows:** há bloco em `lib.rs` que aplica estilos Win32 de transparência. Não foi compilado na pesquisa (só o target macOS está instalado).
- **macOS:** a transparência não funciona sem `app.macOSPrivateApi` e a feature `macos-private-api`. **Conferido** na fonte do `tauri-runtime-wry` 2.9.1.
