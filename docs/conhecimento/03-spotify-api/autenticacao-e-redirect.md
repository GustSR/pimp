---
id: spotify-autenticacao-redirect
titulo: Autenticação (PKCE) e regras de redirect URI
tipo: referencia
status: confirmado
data: 2026-12-05
tags: [spotify, oauth, pkce, redirect, loopback, token, login]
---

# Autenticação (PKCE) e regras de redirect URI

## Client secret não é necessário com PKCE (Conferido)

No tutorial oficial do fluxo PKCE, a troca do código por token (`POST` a `accounts.spotify.com/api/token`) envia `grant_type`, `code`, `redirect_uri`, `client_id` e `code_verifier`. **Não envia `client_secret`.** A introdução indica o fluxo para apps em que o secret "can't be safely stored". Apps instalados (desktop) se enquadram.

O código atual usa o client secret na troca do código (`spotify.rs`, por volta das linhas 631 a 633 e 670 a 672) e grava o secret no `config.json` (Conferido). Migrar para PKCE remove esse risco.

## Regras de redirect URI (Conferido)

- **HTTP só é permitido em endereço de loopback.** Em qualquer outro caso, HTTPS.
- **`localhost` não é aceito** como redirect URI. Usar o IP explícito: `127.0.0.1` ou `[::1]`.
- O valor enviado deve **coincidir exatamente** com um dos cadastrados no painel. Maiúsculas, minúsculas e barra final contam.
- **A porta só pode variar** para loopback com IP literal.
- Validações novas passam a valer para apps criados a partir de 9 de abril de 2025; a expectativa era de migração de todos até novembro de 2025.
- O `redirect_uri` enviado na troca do token é só para validação; não há redirecionamento real.

## O que isso significa para o LetrasPIP

- O padrão do código, `http://localhost:8080/callback`, **não passa** nessa regra. Isso explica a falha do primeiro login (F-15).
- O listener atual escuta em `127.0.0.1:8888`. Para bater, o redirect cadastrado precisa ser exatamente `http://127.0.0.1:8888/callback`, e a configuração do app precisa usar o mesmo valor.
- O `.env` do repositório aponta para `VITE_SPOTIFY_REDIRECT_URI`, cujo valor **não foi lido** nesta base (regra de credenciais). Conferir no painel, sem exibir o valor.

## Tokens (Conferido, sem números)

- O access token é renovável com o refresh token. Ao renovar, a resposta pode não trazer um novo refresh token.
- `expires_in` é em segundos. O valor numérico não aparece na página, mas o access token dura 3.600 s (página de access token, Conferido).
- **Não verificado:** expiração do refresh token. Há um post oficial de 18/06/2026 sobre expiração em 6 meses para apps novos e 20/07/2026 para existentes; foi visto só em resumo de busca.

## Implicit grant

Marcado como **Deprecated** na barra lateral da documentação (Conferido). Não usar.

## Premium e escopos

- Escopos usados pelo app: `user-read-playback-state`, `user-read-currently-playing`, `user-read-recently-played`.
- `user-read-private` **não** é pedido. Por isso `country` não vem do `/me` e o app usa `market=from_token` (Conferido no código).
