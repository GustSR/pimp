---
id: spotify-limites-cotas-polling
titulo: Limites, cotas e frequência de polling da Web API
tipo: referencia
status: parcial
data: 2026-12-05
tags: [spotify, limite, cota, rate-limit, quota, 429, retry-after, polling, orcamento]
---

# Limites, cotas e frequência de polling da Web API

**Resposta curta:** a Spotify **não publica** nenhum número de requisições por segundo para a Web API. Existem dois mecanismos, e só um tem nome oficial.

## O que é oficial (Conferido, 2026-12-05)

| Mecanismo | O que se sabe | O que não se sabe |
|---|---|---|
| **Limite de taxa** (rate limit) | Janela **móvel de 30 s**, contada pelas chamadas do **app** (não do usuário). Varia entre modo de desenvolvimento e cota estendida. Excesso gera **HTTP 429** com `Retry-After`, "normalmente" em segundos. Endpoints com limite próprio (ex.: upload de capa de playlist) não incluem os do player. | Qualquer número de requisições |
| **Cota** do modo de desenvolvimento | Desde o anúncio de **23/07/2026**, contada por **conta de desenvolvedor** (todos os Client IDs e todos os usuários somados). Endpoints são agrupados em "quota buckets". Estouro: 429 com `{"reason": "QUOTA_EXCEEDED"}`. Limite de Client IDs por conta subiu de 1 para 25. | Valor, período, horário de reset, buckets, se há `Retry-After` |

Página de quotas: "This is different from rate limits." A própria Spotify manda usar o campo `reason` para distinguir cota de limite de taxa.

Cota estendida: só para **organizações**, com pelo menos **250 mil MAU**, pedido por e-mail corporativo, análise de até seis semanas (Conferido).

Modo de desenvolvimento: até **5 usuários** autorizados por app; quem está fora recebe 403; o **dono precisa de Premium** (Conferido).

## Relatos de terceiros (Relatado; confiança baixa a média)

| Fonte | Ritmo | Resultado relatado |
|---|---|---|
| LoupixDeck, issue #12 (out/2026) | `GET /me/player` a cada 3 s (~1.260/h, ~0,35 req/s) | Cota esgotada em cerca de 22 h; `Retry-After` de 15.797 a 17.867 s (4 h 23 min a 4 h 58 min). Confere: a issue existe e o corpo traz `QUOTA_EXCEEDED`. |
| LoupixDeck, mesma issue | 1 `GET /me/player` a cada 30 s | 4.899 requisições em cerca de 40 h, sem 429. Medido pelo autor. |
| uc-intg-spotify, PR #19 (out/2026) | duas rotas a cada 10 s (~0,2 req/s) | Cota esgotada todo dia; inferência de 16,6 a 17,1 mil por dia. **Não verificado.** |
| spotify-companion, issue #29 (23/10/2026) | 1 requisição | `Retry-After` de 5.348 s com `QUOTA_EXCEEDED` |
| Fórum da Spotify (sem data visível) | ~0,5 req/s em `/me/player` | 429 com `retry-after` de 6.500 s. **Não verificado.** |
| Fórum da Spotify, de segunda mão | "180 req/min" | Não mede endpoints do player. Não usar como referência. |

Estimativa de cota a partir desses relatos: entre cerca de 17 mil e 28 mil requisições por dia, talvez menos por bucket. **Confiança baixa.** A Spotify não confirma.

## Orçamento do código atual (commit `532ef8c`)

Contagem feita lendo o código, **sem executar** (Conferido, `dados/limite_api.json`):

| Situação | Requisições por ciclo | Teto por 30 s (ciclo de duração zero) |
|---|---|---|
| (a) Música tocando | 1 (`currently-playing`) | 30 |
| (b) Nada tocando, com histórico | 3 | 90 |
| (c) Nada tocando, sem histórico, com dispositivo | 5 | 150 |
| (d) Sem histórico e sem dispositivo | 6 | 180 |
| Com 429 ou 401 | 5 | 150 |

O ciclo é de 1 s depois que a chamada termina (`useTauri.ts`, linha 498). Com 100 ms por requisição (estimativa), o caso (a) fica em cerca de 0,91 req/s.

Outros pontos do código que gastam chamadas:

- Duas chamadas a `/me/player/devices` servem só para diagnóstico.
- Uma chamada com identificação falsa de navegador (`Mozilla/5.0`) serve só para log.
- O 429 é tratado como "nada tocando" e repetido 1 s depois. O `Retry-After` não é lido.
- Atalhos de ajuste disparam um ciclo completo cada um, sem debounce.
- Renovação forçada do token pode chegar a 1 POST a cada 30 s nos casos sem música.
- O código **não** chama `/me/player/queue`.

## Tabela de taxas (conta, não medição)

| Taxa | Intervalo | Por 30 s | Por minuto | Por hora | 8 h | 24 h |
|---|---|---|---|---|---|---|
| 1 req/s | 1 s | 30 | 60 | 3.600 | 28.800 | 86.400 |
| 0,5 req/s | 2 s | 15 | 30 | 1.800 | 14.400 | 43.200 |
| 0,2 req/s | 5 s | 6 | 12 | 720 | 5.760 | 17.280 |
| 0,1 req/s | 10 s | 3 | 6 | 360 | 2.880 | 8.640 |

Contra a cota relatada (17 mil por dia): 1 req/s esgota em cerca de 4 h 43 min. A 0,1 req/s por 24 h, fica em cerca de 51%. **Estimativa**, sobre a premissa de que todas as rotas caem no mesmo bucket.

## Recomendação de polling (estimativa, não regra da Spotify)

- **Tocando:** 1 consulta a cada 10 s (0,1 req/s), com jitter de ±10%, mais 1 consulta cerca de 1 s após o fim previsto da faixa (`duration_ms − progress_ms`). Entre consultas, a posição avança localmente.
- **Pausado ou nada tocando:** 1 consulta a cada 30 s; depois de 5 min, a cada 60 s.
- **Janela oculta ou minimizada:** a cada 60 a 120 s, ou parar.
- **Teto interno:** contar as próprias requisições em 24 h móveis e manter abaixo de cerca de 8.000 para todos os usuários somados.
- **Com `QUOTA_EXCEEDED`:** parar todas as chamadas até o fim do `Retry-After` (ou 1 h, se não houver), com jitter de 0 a 60 s, gravar em disco até quando vai o bloqueio e mostrar a hora de volta.
- **Com 429 comum:** esperar `Retry-After × (1 + aleatório de 0 a 0,2)`; sem o cabeçalho, 30 s e dobrar até 5 min.
- **Com 5xx ou falha de rede:** backoff exponencial com jitter, de 5 s até 5 min.
- **Com 401:** renovar o token uma vez e repetir uma vez.

## Protocolo de medição (sem provocar erro)

1. Registrar cada requisição num log local: hora UTC, rota, status, duração, `retry-after` e `error.reason`. Nunca registrar o token.
2. Confirmar que nenhum outro app em modo de desenvolvimento da mesma conta está rodando.
3. Fazer uma sessão de 30 a 60 min ouvindo música, com o código atual ou com a nova política.
4. Comparar o total do log com o gráfico de volume do painel do desenvolvedor. O gráfico é citado na documentação e **não foi conferido** no painel (exige login do dono).
5. Se aparecer 429 em uso normal, anotar hora, rota, `reason`, `Retry-After` e a contagem de 30 s, da hora e das 24 h anteriores.

**Por que não testar até estourar:** a cota é da conta, compartilhada por todos os apps em modo de desenvolvimento dela. Estourar de propósito derruba o LetrasPIP e os outros apps por horas. Os termos vedam chamadas excessivas (IV.2.d.ii) e permitem limitar ou interromper o uso sem aviso (VI.2). Os limites podem mudar sem aviso.

## Lacunas

- Nenhum valor oficial de janela ou cota.
- Não se sabe se `currently-playing`, `/me/player`, `recently-played` e `/devices` dividem o mesmo limite.
- Não se sabe se os `POST` em `accounts.spotify.com/api/token` contam no limite da Web API.
- Latência real do ciclo não foi medida.
- Dashboard do desenvolvedor não foi aberto.
