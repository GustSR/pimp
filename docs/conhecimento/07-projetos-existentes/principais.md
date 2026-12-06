---
id: projetos-principais
titulo: Projetos parecidos que valem estudar ou reaproveitar
tipo: catalogo-curado
status: parcial
data: 2026-12-05
tags: [projetos, windows, macos, spicetify, lyre, floatify, lyricfever, reaproveitamento, licenca]
---

# Projetos parecidos que valem estudar ou reaproveitar

Lista curada a partir da varredura de 2026-12-05. Estrelas e datas de 2026-12-05. O catálogo completo está em `catalogo.md`.

**Ninguém tem tudo o que o LetrasPIP pretende** (letra sincronizada, janela flutuante, tradução, Windows e macOS, sem modificar o cliente). Os mais próximos:

| # | Projeto | Plataforma | Mecanismo | Tradução | Licença | Estado | Verificação | Por que importa |
|---|---|---|---|---|---|---|---|---|
| 1 | **AppleMusicLyricsTranslator** (Anon1009) | macOS e Windows | AppleScript no Mac; SMTC no Windows | Sim, por IA com chave do usuário | MIT | Ativo (push 05/12/2026); 0 estrelas; criado em 14/11/2026 | Conferido (código e README) | Janela flutuante, letra e tradução, licença permissiva. Muito novo |
| 2 | **gymya/spotify-lyrics-translator** | macOS e Windows | AppleScript; SMTC | Google Cloud ou Azure, com chave própria | **Sem licença** | Ativo (push 23/11/2026); 0 estrelas | Conferido | Boa referência de cache e de interpolação. Sem licença: não reaproveitar código |
| 3 | **LyricFever** (aviwadhwa2003) | macOS | AppleScript | Tradução no aparelho pela Apple | MIT | **Parado** desde 03/04/2026; 644 estrelas | Conferido | O mais maduro. Usa letras do Spotify como fonte principal (não copiar essa parte) |
| 4 | **Lyre** (Trainwagon) | Windows | SMTC | — | MIT | 0 estrelas; criado em 29/11/2026 | Conferido | Stack parecida (Tauri v2 e windows 0.58). Muito novo |
| 5 | **Floatify** (loremipsumm) | Windows | SMTC + LRCLIB | — | MIT | 0 estrelas; criado em 02/11/2026 | Conferido | Janela WPF, sem login, sem chave. README fala em atualização de 4 a 5 s |
| 6 | **Mai-icy/Spotify-lyrics-window** | Windows, Linux e macOS | Não verificado | Sim, com ajuste de offset | GPL-3.0 | Ativo; 150 estrelas | Não verificado | Mais próximo em plataformas; copyleft (não reaproveitar código) |
| 7 | **Lyricify** (WXRIW) | Windows | SMTC (versão Fusion) | Sim | Não consta | 7.443 estrelas; último push 03/11/2026 | Conferido | O maior do Windows. Sem licença detectada |
| 8 | **ivLyrics** (ivLis-Studio) | Spicetify | Cliente modificado | Sim | LGPL-2.1 | Ativo; 223 estrelas | Conferido | Arquitetura de conector. Overlay expõe porta sem autenticação (README) |
| 9 | **Spicy Lyrics** (Spikerko) | Spicetify | Cliente modificado | Sim (com SpicyLyricTranslator) | AGPL-3.0 | Ativo; 778 estrelas | Conferido | Proibido pelas Diretrizes para este uso. Estudar só como referência |
| 10 | **mediaremote-adapter** (ungive) | macOS | MediaRemote (API privada) | — | BSD-3-Clause | Ativo (push 27/11/2026); 323 estrelas | Conferido | Contorna restrição da Apple. Não recomendado |

## Outros mencionados (verificação parcial ou nula)

- **lyricglow** (macOS, AppleScript, MIT, 47 estrelas): mostra só a linha atual e a tradução; boa referência de tela.
- **desktop-lyric** (Epi-Lo, MIT, 12 estrelas): atualiza o relógio só em eventos de início, pausa e busca.
- **Lyricard** (Liangpige, MIT, 26 estrelas): Windows, SMTC.
- **LyricsX** (ddddxxx, MPL-2.0, 5.260 estrelas): macOS. Último push em 22/07/2026, mas o último commit do branch padrão é de 03/05/2022 (Conferido). Estado: parado no branch principal.
- **sptlrx** (Linux, MPRIS, LRCLIB): não verificado; documentação conflita sobre autenticação.
- **spotify-lyrics-api** (akashrchandran, 642 estrelas) e **Paxsenix0/Spotify-Lyrics-API**: endpoints internos. Arquivado e parado. Não usar.

## Não usar

- Projetos que modificam o cliente (Spicetify e extensões) ou usam rota interna, para este objetivo.
- Projetos com licença AGPL ou GPL em código distribuído.
- Código sem licença.
- Leitura de Acessibilidade ou de DOM.
