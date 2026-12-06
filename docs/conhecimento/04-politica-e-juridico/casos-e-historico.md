---
id: juridico-casos-e-historico
titulo: Casos públicos envolvendo letras, conectores e clientes do Spotify
tipo: caso-juridico
status: parcial
data: 2026-12-05
tags: [juridico, dmca, musixmatch, carta, spicetify, notificacoes, historico]
---

# Casos públicos envolvendo letras, conectores e clientes do Spotify

Histórico levantado por busca pública. **Não é parecer.** Desfechos não verificados estão marcados.

## Musixmatch contra um plugin de letras (12/11/2026) — o caso mais próximo

- **Quem:** Musixmatch S.p.A. contra `Myzel394/navidrome-musixmatch-plugin` (MIT, 66 estrelas, último push em 13/11/2026). Conferido: a carta está publicada na issue #12 do repositório.
- **O que a carta alega** (tradução livre): que o plugin usa dados de letra da Musixmatch **sem licença**, por **endpoints privados de API de app móvel** e por **raspagem** do site.
- **O pedido:** remover todas as integrações com a Musixmatch, inclusive endpoints, tokens e conteúdo em cache, até **26/11/2026** (14 dias). A carta menciona notificar hospedagens se não houver remoção.
- **Oferta:** a empresa indica o programa de desenvolvedor e diz estar aberta a conversar.
- **Resposta do mantenedor:** diz que usa dados públicos, que não viola nada, e que vai contranotificar se a empresa pedir a remoção ao GitHub. Relatado pelo próprio mantenedor, na issue.
- **Desfecho:** não verificado. A issue seguia aberta em 05/12/2026.
- **Lição:** letra de provedor com licença é uma questão própria, separada da questão de posição. Usar rota privada de app móvel ou raspagem gera risco.

## Registros de notificação no GitHub (`github/dmca`)

A busca de código no repositório de notificações encontrou arquivos com estes nomes (Conferido: 1, 1 e 2 resultados). **O conteúdo não foi lido nesta base**; as datas abaixo são de relatos da varredura, não verificadas.

| Caso | Quando (relatado) | O que consta | Estado |
|---|---|---|---|
| lyricfier (Musixmatch) | 27/02/2017 | Notificação contra raspagem de letras; o autor removeu as referências em 28/02/2017. Repositório segue acessível. | Relatado; a notificação não foi lida |
| QuickLyric x LyricsMatch | 04/08/2017 | Aviso de licença GPLv3 | Desfecho não encontrado |
| NodeLink x Rustalink | 12/05/2026 | Alegação de cópia de módulo de letras e código de integração | Não verificado |
| eIsland (fork) | 30/06/2026 | Pedido de remoção de fork por falta de atribuição | Não verificado |

**Notificações da Spotify:** a varredura relatou 18 arquivos do github/dmca com a Spotify, de 2018 a 2026, e 9 com a palavra "lyrics". **Não lidos.** Antes de decidir, ler esses arquivos.

## Rotas internas de letras

- Projetos que liam letras por endpoint interno do Spotify foram **arquivados** (akashrchandran, 642 estrelas, arquivado) ou ficaram **parados** (Paxsenix0, 17 estrelas).
- Em março de 2025, o token anônimo do Web Player e o login por cookie quebraram o LyricFever e outros (Relatado; issues fechadas em agosto de 2025).

## Modificação do cliente (Spicetify)

- Nenhum caso confirmado de conta suspensa por usar Spicetify. Um fórum da comunidade e um artigo de imprensa (só resumo) apontam regras ambíguas.
- **Ausência de caso não é autorização.** As Diretrizes do Usuário vedam modificar o serviço (ver `politica-da-spotify.md`).

## Restrições de plataforma (Apple)

- **MediaRemote no macOS 15.4 em diante:** apps de terceiros não leem o Now Playing direto. Relato de desenvolvedores (Relatado). Workarounds públicos contornam a restrição; não recomendados.

## Contexto de letras comerciais

- Musixmatch e outros provedores vendem letra com licença; o plano com letra sincronizada tem preço alto (ver `05-letras-e-traducao/letras.md`).
- Os termos atuais da Musixmatch e da Genius **não foram lidos** (domínios bloqueados na ferramenta).

## Lacunas

- Ler o conteúdo das notificações do github/dmca citadas.
- Confirmar o desfecho dos casos de 2017 e de 2026.
- Confirmar, por documento ou por registro, se a Spotify já notificou algum projeto de letra no GitHub.
