---
id: spotify-endpoints-e-tempo
titulo: Endpoints da Web API e como o tempo da música funciona
tipo: referencia
status: confirmado
data: 2026-12-05
tags: [spotify, web-api, endpoints, posicao, progress_ms, timestamp, webhook, sdk]
---

# Endpoints da Web API e como o tempo da música funciona

Fonte principal: esquema OpenAPI oficial (`developer.spotify.com/reference/web-api/open-api-schema.yaml`), lido em 2026-12-05. Versão do esquema: `1.0.0`, com 70 caminhos.

## Endpoints que interessam

| Endpoint | O que devolve | Escopo | Premium do usuário? |
|---|---|---|---|
| `GET /me/player/currently-playing` | faixa atual, `progress_ms`, `is_playing`, `timestamp`, `currently_playing_type` | `user-read-currently-playing` | Não |
| `GET /me/player` | estado completo: dispositivo, shuffle, repeat, item, `progress_ms`, `timestamp` | `user-read-playback-state` | Não |
| `GET /me/player/queue` | `currently_playing` e `queue` (pode vir vazia) | leitura de reprodução | Não |
| `GET /me/player/recently-played` | últimas faixas tocadas | `user-read-recently-played` | Não |
| `GET /tracks/{id}` | duração, artistas, álbum, `external_ids.isrc` | — | Não |
| Comandos (play, pause, next, seek, volume, shuffle, repeat, adicionar à fila) | controle do player | `user-modify-playback-state` | **Sim** (conferido no esquema: "This API only works for users who have Spotify Premium") |

Conferido no esquema: `/me/player/queue` com `GET` não tem nota de Premium; só o `POST` (adicionar à fila) tem.

## Campos de tempo (descrições oficiais)

- **`progress_ms`**: "Progress into the currently playing track or episode. Can be `null`." É a posição dentro da faixa, em milissegundos.
- **`timestamp`**: "Unix Millisecond Timestamp when playback state was last changed (play, pause, skip, scrub, new song, etc.)." É a hora da **última mudança de estado**, não a hora da consulta. Com `is_playing` verdadeiro, a posição agora é estimada como `progress_ms` + tempo decorrido desde o `timestamp`. Isso depende de alinhar o relógio do Spotify com o local, o que não é documentado.
- **`duration_ms`** (objeto da faixa): "The track length in milliseconds."
- **`currently_playing_type`**: `track`, `episode`, `ad` ou `unknown`.
- **`item`**: pode ser `null`.

## Webhook e eventos

**Não existe.** Conferido no esquema: nenhum endpoint, `callback`, `webhook`, `subscribe`, `websocket` ou `push` para reprodução. A Web API é só consulta. Para saber que a música pausou, é preciso perguntar; a resposta traz o `timestamp` da mudança.

Exceções que **não** servem ao app desktop:

- **Web Playback SDK** (ver seção abaixo): evento `player_state_changed`, só para o aparelho que o próprio SDK cria.
- **Soloist** (oficial, de 13/08/2026): cliente de linha de comando que aparece como dispositivo Connect, com uma interface WebSocket local que informa a posição em milissegundos. Exige Premium e chave. Não toca no app desktop.

## Respostas documentadas

Para `currently-playing`, o esquema documenta **só** 200, 401, 403 e 429. O caso "nada tocando" não tem código documentado; relatos indicam 204. O app precisa tratar resposta vazia.

## Pontos não documentados (medir antes de usar)

- Atraso entre o som que sai do alto-falante e o `progress_ms` reportado.
- Latência da API e frequência de atualização do estado.
- Se a fila (`/me/player/queue`) traz a próxima faixa quando a reprodução vem de álbum ou playlist.
- Comportamento com anúncio (`ad`), episódio e Spotify Connect em outro aparelho.

## Web Playback SDK (resumo)

Conferido na documentação oficial, em 2026-12-05:

- Exige Premium: sem ele, o evento `account_error`.
- Evento `player_state_changed`: disparado quando o estado da reprodução **local** muda. "May be also executed in random intervals." Sem frequência fixa.
- Campos: `position` (ms, inferido), `duration` (só no exemplo), `paused`. Sem `timestamp`.
- Restrição: "The Spotify Platform can not be used to develop commercial streaming integrations." Além disso, paráfrase da leitura: vedado alterar o áudio e vincular gravações a conteúdo visual.
- Serve só se o app tocar a música ele mesmo. Não serve para observar o Spotify desktop.

## Leitura para sincronia

- A posição é um **retrato** por consulta. Para uma posição contínua, é preciso interpolar entre consultas (ver `06-sincronia/`).
- Pausa, pulo e busca só aparecem na próxima consulta. A letra pode andar sozinha até lá.
- Juntar a posição com as linhas da letra é o caso que a Compliance Tips lista como proibido (ver `04-politica-e-juridico/politica-da-spotify.md`).
