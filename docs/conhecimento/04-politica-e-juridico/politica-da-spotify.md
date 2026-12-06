---
id: politica-spotify
titulo: O que a Spotify proíbe e permite (regras e citações)
tipo: politica
status: confirmado
data: 2026-12-05
tags: [politica, termos, sincronizacao, letras, engenharia-reversa, diretrizes, compliance]
---

# O que a Spotify proíbe e permite

Não é parecer jurídico. São citações de textos públicos, com a data da leitura. Os textos ganham versão nova sem aviso; reconferir antes de decidir.

## Caso mais importante: sincronização com letras

**Página "Compliance Tips", casos de uso proibidos (Conferido, 2026-12-05):**

> "Synchronization: Syncing sound recordings accessed via the Spotify Platform with other recordings, lyrics, or video."

A página não mostra data de vigência, só "© 2026".

**Developer Policy, item III.6 (Conferido, vigente desde 15/05/2025):**

> "Do not synchronize any sound recordings with any visual media, including any advertising, film, television program, slideshow, video, or similar content."

A palavra "lyric" **não aparece** na política.

**Documentação de Android, Media Notifications (Conferido):**

> "Note that in some countries special licenses are required to display synchronized lyrics with music."

**Leitura:** pela leitura literal, a letra acompanhando a faixa do Spotify cai no caso proibido da página de dicas. A III.6 é mais geral (mídia visual). Os textos lidos não trazem exceção para uso pessoal.

## Engenharia reversa e modificação

**Diretrizes do Usuário (Conferido, sem data de vigência na página):**

- Item 1 da primeira lista: "reverse-engineering, decompiling, disassembling, modifying, or creating derivative works".
- Item 9: "circumventing any technology used by Spotify, its licensors, or any third party".
- Item 5: "using any automated means (including bots, scrapers, and spiders), to view, access or collect information".
- Item 10: contornar ou bloquear anúncios.
- Item 12: alterar qualquer parte do serviço.
- Ressalva: a vedação não vale onde a lei autorizar; por exemplo, descompilação para interoperabilidade, com dados restritos a esse fim. A lei brasileira sobre isso **não foi verificada**.

**Developer Terms, versão 10 (vigente desde 15/05/2025), Conferido por leitura:**

- II.12 "Spotify Platform": ferramentas de desenvolvedor (APIs, SDKs, widgets) e a documentação.
- II.13 "Spotify Service": o serviço, os sites e os **aplicativos cliente**, como o app desktop.
- II.9 "SDA": app que acessa o serviço **por meio da plataforma**.
- Conclusão: as Diretrizes do Usuário cobrem o app desktop. Modificá-lo (inclusive com Spicetify) ou ler suas partes internas não é rota permitida.

## Cache, IA e conteúdo

**Terms, versão 10 (Conferido por leitura):**

- II.8: "song lyrics" está na definição de **Spotify Content** (letras do próprio Spotify).
- IV.3.2: "Do not locally cache any Spotify Content", com exceções: cache temporário de metadados e capas, e downloads condicionais só para Premium.
- IV.3.1: "Do not store Spotify Content indefinitely."
- IV.2.1.1: vedado usar a plataforma ou o conteúdo para treinar IA ou ML, ou "ingesting Spotify Content into a machine learning or AI model", inclusive local.
- IV.2.d.ii: vedadas "excessive service calls that are not strictly required for the proper functioning of your SDA".
- VI.2: a Spotify "may limit the number of service calls ... in its sole discretion, without notice".
- VI.7.a: cotas e restrições de uso.

**Consequências para o LetrasPIP:**

- Letras de rotas internas do Spotify: proibidas.
- Metadados do Spotify (artista, título, ISRC) guardados em cache: só temporariamente. Usar chave própria no cache.
- Enviar título, artista ou IDs do Spotify para qualquer IA: proibido, mesmo local. O prompt deve conter só texto da letra de fonte não Spotify.
- Chamadas além do necessário: proibidas (IV.2.d.ii).

## Atribuição

**Developer Policy II.4 (Relatado; a verificação leu o item):** exibir conteúdo do Spotify com logo e link "Open Spotify", "Play on Spotify" ou "Listen on Spotify". Proibido sobrepor texto à capa do álbum. **Conferido no código:** nenhum arquivo `.tsx` de `src/` menciona Spotify, e a capa e o álbum aparecem sem atribuição.

## Web Playback SDK

- Premium obrigatório (`account_error` sem ele).
- "The Spotify Platform can not be used to develop commercial streaming integrations." (Conferido.)
- Uso comercial exige aprovação escrita da Spotify (Relatado; confirmado em fonte de leitura).

## Cota e distribuição

- Modo de desenvolvimento: até 5 usuários; dono com Premium (Conferido).
- Cota estendida: só organizações, com pelo menos 250 mil MAU (Conferido). Para pessoa física, não é uma opção.
- Dicas de conformidade e Developer Policy não citam letras além do item já descrito.

## Lacunas

- Versão atual da Developer Policy e dos Terms: os textos indicam vigência de 15/05/2025, mas a página não mostra atualização.
- Termos gerais do desenvolvedor: a verificação automatizada de 2026-12-05 falhou por limite de API. As citações acima foram relidas por leitura de texto, não por análise completa.
- Enquadramento de SMTC, AppleScript, MediaRemote e Acessibilidade nas Diretrizes: não analisado.
