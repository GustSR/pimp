---
id: projetos-licoes
titulo: Lições de projetos existentes (sincronia, tradução, janela, manutenção)
tipo: licoes
status: parcial
data: 2026-12-05
tags: [licoes, sincronia, interpolacao, troca-de-faixa, traducao, janela, manutencao]
---

# Lições de projetos existentes

Como outros resolveram os mesmos problemas. Cada lição vem de um ou mais projetos citados em `principais.md`. Os itens marcados como Relatado vieram de leitura de README ou de código, sem execução.

## Posição e interpolação

- **Ler a posição junto com o instante** da leitura, interpolar localmente e reancorar a cada leitura nova. Parar de interpolar quando pausado ou após cerca de 1,5 s sem leitura (gymya).
- **Consulta adaptativa:** mais rápida quando toca, mais lenta ou nenhuma quando parada (AppleMusicLyricsTranslator, lyricglow). Com a Web API, isso também protege a cota compartilhada.
- **Salto de posição** (busca dentro da faixa) e fim de sessão tratados como nova âncora, com o relógio parado (desktop-lyric).

## Troca de faixa

- Detectar pelo evento, pelo id ou pelos metadados; buscar a letra no momento; reiniciar a âncora de tempo; guardar cache por faixa (LyricalWidget guarda por 30 dias).

## Sessão e identificação do app

- No Windows, filtrar a sessão pelo app Spotify. O sistema pode apontar outro app (Microsoft Q&A, 2023; Floatify e AppleMusicLyricsTranslator filtram).

## Atraso e ajuste

- Dois ajustes: um **salvo por música** (AppleMusicLyricsTranslator; SpotifyLyrics com −3 s a +3 s) e outro **por saída de áudio** (SpotLyrics compensa −0,2 s em Bluetooth).
- AirPlay causa atraso. O LyricFever tem issues abertas pedindo correção automática e ajuste manual (#125 e #155).

## Letra sem tempo

- Não inventar tempo para texto puro (gymya). Fallback em cascata: Lyre (LyricsPlus, LRCLIB, arquivo `.lrc` local); LyricFever (Spotify, LRCLIB, NetEase).

## Tradução

- Manter em camada separada da exibição, com cache e fallback (SpicyLyricTranslator, ivLyrics).
- Sem chave, mostrar só o original (gymya).
- No Mac, tradução no aparelho pela Apple (LyricFever, SpotifyLyrics, lyric-pill) não envia o texto a terceiros, mas exige pacote de idioma. Suporte a pt-BR precisa ser checado em execução.

## Janela flutuante

- Janela transparente, com clique que atravessa, sempre no topo, fora do Alt+Tab e sem roubar o foco (Floatify).
- Mostrar só a linha atual e a tradução (lyricglow).
- Se houver servidor local, **exigir autenticação e restringir a origem**. O overlay do ivLyrics expõe porta sem autenticação, segundo o próprio README.

## Fontes de letra

- Letras por endpoint não oficial ou raspagem geraram avisos (2017 e 2026) e quebras (2025). Projetos com essa base foram arquivados ou pararam (akashrchandran, Paxsenix0).
- Preferir base aberta com licença clara, depois de verificar os termos.

## Manutenção

- APIs privadas e interfaces mudam: MediaRemote desde o macOS 15.4; AppleScript removido e restaurado nas versões 1.0.x; Spicetify quebra após atualizações do Spotify.
- Testar por versão do sistema e do Spotify, e registrar a versão validada.

## Licença para reaproveitamento

- Reaproveitar só código MIT, BSD ou Apache, com aviso de licença (Lyre, Floatify, desktop-lyric, Lyricard, AppleMusicLyricsTranslator, lyricglow, mediaremote-adapter, LyricFever).
- Evitar GPL e AGPL em código distribuído (Spicy Lyrics, Mai-icy, AMLyrics).
- Evitar código sem licença (gymya, Lyricify sem licença detectada).
- Mesmo reaproveitando código permissivo, a regra de posição e as Diretrizes continuam valendo para o *uso* do Spotify.
