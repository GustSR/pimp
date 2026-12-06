---
id: fork-estado-e-riscos
titulo: O fork GustSR/pimp: origem, licença, segredos e estado
tipo: referencia
status: confirmado
data: 2026-12-05
tags: [fork, upstream, licenca, segredos, env, seguranca, repositorio]
---

# O fork GustSR/pimp: origem, licença, segredos e estado

## Origem (Conferido, GitHub, 2026-12-05)

- `GustSR/pimp` é fork de `skelgorn/pimp` (campo `isFork = true`), criado em **04/12/2026, 12:36 UTC**.
- Comparação com o upstream: `identical`, 0 commits à frente e 0 atrás. O `HEAD` local (`532ef8c`) é o `main` do upstream.
- Os 4 commits da história são do autor original. O fork não tem commit próprio.
- O upstream: público, não arquivado, criado em 10/06/2025, último push em **07/11/2025** (cerca de 13 meses sem atualização), 0 issues abertas.

## Licença (Conferido)

- **Sem licença identificada.** `licenseInfo` é nulo no fork e no upstream. Não há arquivo `LICENSE`, `COPYING` ou `NOTICE`.
- O README diz **MIT** e aponta para um arquivo que não existe. A menção no README não substitui a licença.
- O único rastro de copyright é `Copyright © 2025 LetrasPIP` em `src-tauri/src-tauri/tauri.conf.json`, arquivo legado.
- **Ação:** pedir ao autor (`skelgorn`) o arquivo de licença ou permissão por escrito antes de publicar ou distribuir.

## Segredos (Conferido nos nomes e no histórico; valores não lidos)

- O `.env` está **versionado** desde o commit `2f7dc44` (24/10/2025), no upstream e no fork.
- O `.gitignore` não cobre `.env`.
- O repositório é **público**.
- O conteúdo não foi lido nesta base. Se houver credencial real, considerar exposta: trocar.
- **Ação do dono:** trocar o client secret no painel do Spotify. Depois, decidir sobre remover o `.env` do git (com autorização) e sobre reescrever o histórico (destrutivo).

## Autenticação (Conferido no código)

- O client secret é usado na troca do código (`spotify.rs`, linhas 631 a 633 e 670 a 672) e fica no `config.json`.
- Os tokens ficam em texto puro em `spotify_token.json`.
- O redirect padrão (`localhost:8080`) não passa na regra atual (ver `03-spotify-api/autenticacao-e-redirect.md`).
- PKCE dispensa o client secret (ver mesma página).

## Problemas que travam melhorias (Conferido)

- O ajuste de offset não chega à tela (grava em `lib.rs` linhas 68 a 79; a tela lê `sync_engine`).
- O front chama cerca de 15 comandos que o backend não registra; só `clear_lyrics_cache` está num caminho ativo (Ctrl+L).
- O lock do `sync_engine` segura a rede (`lib.rs` linhas 35 a 38).
- O cliente Spotify não tem timeout (`spotify.rs:94`) e roda dentro de um lock com espera de 5 s.
- Parser LRC e heurística de instrumental com falhas (`lyrics.rs`).
- Workaround de User-Agent `Mozilla/5.0` (`spotify.rs`, linhas 187 a 199): remover, não portar.

## Melhorias possíveis (estimativa de esforço M em cada)

1. Pré-carregar a letra completa, no início da faixa e da próxima da fila, com cache. Exige tirar a rede de dentro do lock e unificar as três funções de busca de letra.
2. Camada de tradução com cache por idioma. Novo módulo com um trait, execução em segundo plano e evento para a tela (hoje não há listener no front).
3. Sincronia pela posição real, com correção do offset. Exige interpolação, offset aplicado na renderização e menos chamadas.

## Ordem sugerida

1. Higiene: segredos, licença e `.env` fora do git (com autorização).
2. Login por PKCE, com redirect em `127.0.0.1`.
3. Base da sincronia: offset, interpolação, chamadas e lock.
4. Pré-carregamento da letra com LRCLIB.
5. Nova sincronia, só depois da decisão D1.
6. Tradução, por último.

## Viabilidade (síntese da pesquisa)

- **Uso pessoal**, com até 5 usuários e Premium do dono: tecnicamente viável com LRCLIB como fonte principal.
- **Distribuição aberta pela API oficial**: não viável para pessoa física (cota estendida só para organizações). A letra oficial do Spotify não existe na API.
