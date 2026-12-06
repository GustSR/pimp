---
id: sincronia-estrategias-e-riscos
titulo: Estratégias para obter a posição da música, com riscos
tipo: estrategia
status: parcial
data: 2026-12-05
tags: [sincronia, smtc, applescript, mediaremote, spicetify, web-api, soloist, riscos]
---

# Estratégias para obter a posição da música, com riscos

Cada rota tem o mecanismo, o que se sabe com etiqueta, e o enquadramento nas regras. **Nenhuma rota elimina a regra de sincronização** (ver `04-politica-e-juridico/politica-da-spotify.md`). A decisão é do dono.

| Rota | Como lê | Situação técnica | Enquadramento nas regras | Recomendação |
|---|---|---|---|---|
| **A. Web API oficial** | `GET /me/player/currently-playing` por polling | Funciona. Latência e atraso não documentados. Cota por conta (ver `03-spotify-api/limites-cotas-e-polling.md`) | Oficial. A regra de sincronização com letras ainda vale | Base para faixa e fila. Para posição contínua, interpolar |
| **B. Windows, sessão de mídia (SMTC)** | API da Microsoft, sessão de mídia do sistema | Projetos recentes usam (Lyre, Floatify, Lyricify). A Microsoft documenta a posição "current as of LastUpdatedTime" (Conferido). O Spotify **não documenta** a publicação dessa sessão | Não modifica o app. Zona cinzenta nas Diretrizes (item 5), sem parecer | Testar a viabilidade num PC com Windows antes de qualquer decisão |
| **C. Mac, AppleScript (dicionário do Spotify)** | `player position` em segundos, `player state`, `current track` | Dicionário existe no app instalado (versão 1.3.10.2586, Conferido). O recurso já foi removido e restaurado mais de uma vez. Atraso de 1 a 2 s em autoplay (Relatado) | Interface publicada pelo próprio Spotify. Termos de automação não verificados | Só com aceite explícito do dono e parecer |
| **D. Mac, MediaRemote** | API privada da Apple (Now Playing) | Restrita para apps de terceiros desde o macOS 15.4 (Relatado) | Contorno de restrição da Apple. Não recomendado | Não usar |
| **E. Mac, Acessibilidade ou leitura da interface** | Árvore de acessibilidade do app | Frágil | Esbarra nas Diretrizes (leitura automatizada) | Não usar |
| **F. Spicetify (cliente modificado)** | Extensão dentro do cliente, `getProgress()` em ms e eventos `songchange`, `onplaypause`, `onprogress` | Documentado em `spicetify.app` (Conferido). Frequência do `onprogress` não informada | **Proibido**: modifica o cliente (Diretrizes, itens 1 e 9) | Não usar |
| **G. Endpoint interno ou cookie de sessão** | Rota não documentada | Projetos arquivados ou parados | **Proibido** | Não usar |
| **H. Web Playback SDK** | Aba do navegador vira aparelho do Spotify | Só observa o próprio aparelho do SDK. Exige Premium | Restrição comercial e de conteúdo visual | Não serve ao desktop |
| **I. Soloist (oficial, de 13/08/2026)** | Cliente de linha de comando como dispositivo Connect; interface WebSocket local com posição em ms | Oficial. Só toca música no próprio Soloist | Oficial. Sem autenticação de cliente na interface local (Conferido) | Prova de conceito, se o dono aceitar tocar pelo Soloist |
| **J. Sincronia manual** | O usuário marca a linha enquanto ouve | Sem leitura do Spotify | A avaliar: a ação é do usuário, mas o app combina letra e faixa | Opção de produto, com parecer |

## Sintonia fina

- Ler a posição junto com o instante da leitura, interpolar localmente e reancorar a cada leitura nova (Relatado, `gymya`).
- Parar de interpolar quando pausado ou após cerca de 1,5 s sem leitura.
- Dois ajustes de atraso: um por música (salvo) e um por saída de áudio (Bluetooth ou AirPlay).
- Trocar de faixa: detectar pelo evento, pelo id ou pelos metadados; buscar a letra; reiniciar a âncora.
- Filtrar a sessão pelo app Spotify, porque o sistema pode apontar outro app (SMTC).

## O que não foi testado

Nenhuma das rotas foi executada nesta base. Precisão, atraso, custo de CPU e comportamento com anúncios, podcast e AirPlay **não foram medidos**.
