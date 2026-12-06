---
id: letras-provedores
titulo: Provedores de letra (sincronizada e não sincronizada)
tipo: referencia
status: parcial
data: 2026-12-05
tags: [letras, lrclib, musixmatch, lrc, provedores, licenca, custo]
---

# Provedores de letra (sincronizada e não sincronizada)

## LRCLIB (fonte atual do app)

- **Gratuito e sem chave.** Conferido: `GET /api/get` devolveu HTTP 200 com os campos documentados.
- **Letras com tempo (LRC):** conferido em teste de metadados. Em PT-BR, uma busca retornou 20 resultados, dos quais 18 com letra sincronizada. Uma música testada teve 47 linhas com tempo.
- **Duração escolhe a versão:** em um teste, a versão com duração diferente era uma gravação instrumental. A busca deve usar a duração (tolerância de ±2 s, segundo a documentação) e tratar versão errada.
- **Limites:** não há número fixo. Endureceu as regras para clientes não identificados. Recomendado identificar o app com um contato no `User-Agent`. O app já envia `LetrasPIP/1.0`.
- **Licença:** o código do servidor é MIT (Conferido). **A licença dos dados não foi localizada.** Antes de distribuir, resolver.
- **Dumps do banco:** existem e podem servir para cache offline no futuro, depois de conferir tamanho e licença.
- **Não tem tradução** e não informa idioma.

## Musixmatch (pago)

- **Sem plano gratuito.** O cadastro gratuito está desativado (Conferido: "Signup disabled"; no arquivo da Wayback Machine, desde 05/07/2025).
- **Basic:** US$ 49 por mês (ou US$ 470 por ano). Letra **não sincronizada**, sem cache.
- **Grow:** US$ 199 por mês (ou US$ 1.910 por ano). Letra **sincronizada** linha a linha e palavra a palavra. Sem cache.
- Conferido na documentação de preços, em 2026-12-05.
- A Spotify diz, em página para artistas, que a Musixmatch fornece letras sincronizadas licenciadas (Conferido). Isso mostra que há um modelo licenciado, mas não dá acesso a terceiros à sincronia com a faixa.
- Um plugin (navidrome-musixmatch-plugin) recebeu carta da empresa em 12/11/2026 por usar rota privada (ver `04-politica-e-juridico/casos-e-historico.md`).

## Letras do próprio Spotify

- **Não há API oficial de letras** na Web API (Conferido no esquema: nenhum caminho com "lyric").
- A Spotify mostra letras no app desktop desde 2021, com a Musixmatch como parceira (Conferido no anúncio e na página de suporte).
- Acessar essas letras por rota interna ou sessão de usuário é proibido: "song lyrics" é Spotify Content (II.8) e o acesso viola os termos (IV.2, Relatado).
- Projetos que fazem isso foram arquivados ou pararam (ver `07-projetos-existentes/`).

## Outros provedores (pistas, não verificados)

| Provedor | Estado | Observação |
|---|---|---|
| Vagalume | Não verificado | Documentação retornou HTTP 503 duas vezes em 2026-12-04 |
| Genius | Não verificado | Termos não lidos (domínio bloqueado) |
| LyricFind | Não verificado | Licenciamento comercial, sem preço público verificado |
| Letras.mus.br | Não verificado | HTTP 403; sem API pública |
| lyrics.ovh, syncedlyrics | Descartar | Raspagem ou agregação sem licença declarada |
| NetEase Cloud Music, QQ Music | Descartar para distribuição | Rotas não oficiais, sem licença |
| Apple Music (MusicKit) | Restrito | Letras sincronizadas para assinantes; contrato veda sincronizar conteúdo do MusicKit com outro conteúdo (3.3.6 D, lido por resumo) |
| LyricsKit (formato LRCX) | Relatado | Especificação com licença MPL-2.0; referência de formato com tradução e tempo por palavra |

## Letra sem tempo

Para texto sem marcação de tempo, não inventar tempo. Mostrar a letra sem sincronia. O app atual atribui 4 s fixos por linha e apresenta como se fosse sincronizado (F-11).

## Formato LRC (Conferido no código)

Cada linha começa com `[mm:ss.cc]` ou `[mm:ss.ccc]`. Pelo código atual, a expressão regular não é ancorada e lê só o primeiro marcador da linha (F-10). Linhas com marcações repetidas (refrões) aparecem com o texto da marcação.
