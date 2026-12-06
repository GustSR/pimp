---
id: auditoria-achados
titulo: Achados da auditoria (47 consolidados)
tipo: achados
status: confirmado
data: 2026-12-04
tags: [auditoria, bugs, seguranca, macos, traducao, manutencao]
---

# Achados da auditoria (47 consolidados)

Auditoria de 10 recortes com verificação adversarial. Foram 135 achados brutos; a consolidação foi feita à mão, porque a etapa automática excedeu o limite de saída. **Todos abertos**: nenhuma correção foi aplicada.

Legenda: **Conferido** = verificado no código ou rodando a ferramenta; **Relatado** = veio da auditoria, sem reconferência. Dados brutos: `dados/auditoria_codigo.json`.

## Segurança (S)

| ID | Gravidade | Achado | Estado |
|---|---|---|---|
| S-01 | Crítico | Repositório público com a chave do Spotify versionada no `.env` (commit `2f7dc44`) | Conferido. Ação do dono |
| S-02 | Alto | Login sem PKCE e sem `state`; exige client secret em cada máquina | Conferido |
| S-03 | Médio | Token e renovador em texto puro, com permissão padrão | Conferido |
| S-04 | Baixo | Log INFO com os 10 primeiros caracteres do access token a cada ciclo (`spotify.rs:238`) | Conferido |
| S-05 | Baixo | Política de conteúdo desativada (`csp: null`) | Conferido |
| S-06 | Baixo | Atualizador configurado mas inerte, com endpoint de outro repositório | Conferido |
| S-07 | Baixo | Avisos públicos de dependências Rust (h2, lru, tokio, tauri) | Relatado |

## Funcionamento (F)

| ID | Gravidade | Achado | Estado |
|---|---|---|---|
| F-01 | Alto | Ajuste de sincronia pelas setas não muda a letra (grava em `offset_manager`; a tela lê `sync_engine`) | Conferido |
| F-02 | Alto | Arrastar a janela não funciona (atributo `data-tauri-drag-region` removido no commit `0c1f9e8`) | Conferido |
| F-03 | Alto | Ctrl+L sempre falha (comando `clear_lyrics_cache` não registrado) | Conferido |
| F-04 | Médio | Avisos em `alert()`, que provavelmente não aparecem no WKWebView do Mac | Conferido na fonte |
| F-05 | Alto | Quando nada toca, a última música aparece como se estivesse tocando | Conferido |
| F-06 | Alto | Ao reabrir após cerca de 1 h, pede login de novo (valida com `/v1/me` antes de renovar) | Conferido |
| F-07 | Alto | Trocar de música trava a atualização; cliente HTTP sem timeout (`spotify.rs:94`) | Conferido |
| F-08 | Alto | Linhas com menos de 2 s de intervalo aparecem atrasadas (duração mínima de 2 s no parser) | Conferido |
| F-09 | Médio | Posição atualizada a cada 1 s, sem interpolação | Conferido |
| F-10 | Médio | Marcações de tempo repetidas aparecem como texto na tela | Conferido |
| F-11 | Médio | Letra sem tempos recebe 4 s fixos por linha e aparece como sincronizada | Conferido |
| F-12 | Médio | Tudo que não é letra mostra "Waiting for music..." | Conferido |
| F-13 | Baixo | Artista ou título com barra não é gravado no cache | Conferido |
| F-14 | Médio | A busca pode trazer a letra de outra música (sem limiar de similaridade) | Relatado |
| F-15 | Alto | Primeiro login falha: credenciais de exemplo gravadas; redirect `localhost:8080` não bate com o listener `127.0.0.1:8888` | Conferido |
| F-16 | Médio | Polling ocioso com várias requisições por ciclo, sem backoff nem tratamento de 429 | Relatado |
| F-17 | Baixo | Falha de renovação do token se repete a cada ciclo | Conferido |
| F-18 | Médio | Falhas do Spotify aparecem como "sem música" | Relatado |

## macOS e interface (M)

| ID | Gravidade | Achado | Estado |
|---|---|---|---|
| M-01 | Alto | Transparência desligada no Mac: faltam `macOSPrivateApi` e a feature `macos-private-api` | Conferido |
| M-02 | Médio | Sem ícone na barra de menus (bandeja não implementada; `TrayControls.tsx` é um esboço) | Conferido |
| M-03 | Médio | Atalho de atualizar letras usa Ctrl (no Mac, o padrão é Cmd) | Conferido |
| M-04 | Médio | Sem assinatura nem notarização | Conferido |
| M-05 | Médio | CI não compila Rust nem roda no macOS; job Linux com dependências do Tauri 1 | Conferido |
| M-06 | Médio | Nenhum workflow registrado no GitHub e nenhuma execução | Conferido |
| M-07 | Baixo | Build do macOS só para a arquitetura do runner (arm64) | Relatado |

## Tradução e interface em português (T)

| ID | Gravidade | Achado | Estado |
|---|---|---|---|
| T-01 | Médio | Interface sem internacionalização: textos fixos em português e inglês; `lang="en"` | Conferido |
| T-02 | Médio | Modelo e cache de letras sem idioma nem segunda linha | Conferido |
| T-03 | Informativo | Fatos externos sobre provedores de letra e de tradução | Relatado |
| T-04 | Informativo | Direitos autorais e termos de conteúdo na tradução e na exibição | Relatado |

## Manutenção (Mn)

| ID | Gravidade | Achado | Estado |
|---|---|---|---|
| Mn-01 | Alto | Nenhum teste automatizado no backend Rust | Conferido |
| Mn-02 | Médio | Testes de interface pulados (19), e alguns não protegem a lógica | Conferido |
| Mn-03 | Médio | Três armazenamentos de ajuste de sincronia | Conferido |
| Mn-04 | Baixo | Código morto: 14 avisos do compilador, módulos e componentes sem uso | Conferido |
| Mn-05 | Baixo | Artefatos gerados versionados (`coverage/`, `playwright-report/`, `test-results/`, `correcoes/`) | Conferido |
| Mn-06 | Baixo | Dois lockfiles (`package-lock.json` e `pnpm-lock.yaml`) | Conferido |
| Mn-07 | Baixo | Documentação diverge do código (README e IMPLEMENTATION descrevem tray, Musixmatch, Genius e tecla Esc) | Conferido |
| Mn-08 | Baixo | Configuração legada (Tauri 1) e módulo órfão | Conferido |
| Mn-09 | Médio | Transparência do Windows com estilos acumulados de tentativas | Relatado |

## Informativos (I)

| ID | Achado | Estado |
|---|---|---|
| I-01 | `npm audit`: 0 vulnerabilidades em produção; 20 na árvore completa (4 críticas, de desenvolvimento) | Conferido |
| I-02 | Disco cheio durante a auditoria (117 MiB livres); cerca de 2,3 GB de artefatos gerados | Conferido |

## Ferramentas rodadas na auditoria

| Verificação | Resultado |
|---|---|
| `npm ci` | ok (241 pacotes) |
| `tsc --noEmit` | ok |
| `vitest run` | 62 passam, 19 pulados |
| `vite build` | ok (646 ms) |
| `cargo check --locked` (aarch64) | ok, com 14 avisos |
| `cargo clippy` | não executado (componente não instalado) |
| `cargo test --no-run` | falhou por disco cheio; não há testes Rust |
| `npm audit --omit=dev` | 0 vulnerabilidades |
| `git status` | limpo |
