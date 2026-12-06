---
id: traducao-letra-planejamento
titulo: Planejamento: tradução da letra (Google Translate ou IA)
tipo: plano
status: implementado com provedor compatível com OpenAI; falta teste com chave real (2026-12-06)
data: 2026-12-06
tags: [traducao, planejamento, google, ia, cache, configuracao, multiplataforma]
---

# Planejamento: tradução da letra

Plano antes de código. Os fatos vêm do repositório e de `05-letras-e-traducao/traducao.md`. O que não foi medido está marcado.

## Pedido

1. Quando a letra é encontrada, traduzir e salvar a versão traduzida no cache, na mesma hora.
2. O usuário liga ou desliga a tradução nas configurações.
3. Mostrar a linha traduzida em fonte pequena, abaixo da linha atual (como o Spotify faz).
4. Provedor: Google Translate ou uma IA, escolhido pelo usuário.
5. O app roda em Windows, Linux e macOS. Nada pode depender de uma plataforma só.

## O que o código já oferece (conferido)

- **Ponto de encaixe:** `sync_engine.rs`, função `spawn_fetch_lyrics` (busca em segundo plano, feita nesta rodada). A tradução entra logo depois que a letra chega, sem bloquear a troca de faixa.
- **Cache:** `cache.rs`, `store_lyrics` e `get_lyrics`. Hoje guarda `LyricsData` por artista e título. Precisa de uma chave a mais: idioma de destino.
- **Tipos:** `types.rs` tem `LyricsData` e `LyricsBlock`. A tradução pode ser uma lista paralela, com o mesmo número de linhas e o mesmo índice.
- **Tela:** `LyricsDisplay.tsx` já desenha três linhas e recebe `current_block_index` pronto do back. Basta uma linha pequena a mais, usando o mesmo índice.
- **Configuração:** `config.rs` tem `UiConfig` e o painel de Spotify. Falta um bloco `translation` (ligado, provedor, idioma de destino).

## Provedores (dados da pesquisa, `traducao.md`)

| Opção | Custo | Limite | Ponto de atenção |
|---|---|---|---|
| Google Cloud Translation (NMT) | Crédito de US$ 10 por mês (cerca de 500 mil caracteres), depois US$ 20 por milhão | Crédito não acumula | Exige faturamento ativo |
| Azure Translator, plano F0 | Gratuito | 2 milhões de caracteres por mês | Exige conta Azure |
| DeepL, plano Developer | Gratuito | 1 milhão de caracteres no total, sem renovação | Exige exibir a marca DeepL |
| Gemma 4 via Ollama (local) | Gratuito | Sem cota | Modelo de 6,6 a 9,5 GB; exige computador com memória suficiente (estimativa) |
| Apple Translation (Mac) | Gratuito | Só idiomas instalados | Exige macOS 15 ou mais novo; não existe em Windows nem Linux |
| Gemini API, nível gratuito | Gratuito | Limites por modelo | **Não usar para letras:** o conteúdo pode ser usado para melhorar produtos |

**Estimativa de volume (premissa não verificada de 2.000 a 3.000 caracteres por letra):**
- Google, com o crédito: cerca de 170 a 250 músicas por mês sem pagar.
- Azure F0: cerca de 650 a 1.000 músicas por mês.

**Multiplataforma:** Google e Azure funcionam nos três sistemas. Apple só no Mac. Gemma local funciona nos três, mas depende de hardware.

## Regras que o serviço deve seguir (`traducao.md` e Termos da Spotify)

- Não enviar título, artista, IDs nem nada que venha da Spotify para um provedor de IA. Enviar só o texto da letra, com o número da linha.
- Guardar a tradução marcada como automática.
- Chave de API não pode ficar no código nem no repositório. Cada usuário informa a própria chave. Guardar no cofre do sistema: Chaveiro no macOS, Gerenciador de Credenciais no Windows, e Secret Service no Linux (crate `keyring`, a confirmar na implementação).
- Sem chave, ou com a tradução desligada, mostrar só a letra original.

## Direito autoral (decisão do dono)

Traduzir letra protegida cria obra derivada. Pela Lei 9.610/1998, a tradução depende de autorização do autor (art. 29, IV; ver `04-politica-e-juridico/direito-autoral-brasil.md`). Isso não impede uso pessoal de uma cópia no próprio computador, mas impede distribuir o app com traduções salvas ou publicar as traduções. **Decidir antes de publicar qualquer versão.**

## Tradução oficial do Spotify (verificar antes)

Anunciada em 04/02/2026 para Free e Premium. O anúncio não cita o app desktop nem o português. **Testar no app desktop do dono:** se a tradução aparecer numa música que a tem, o recurso pode cobrir parte do pedido, e a decisão muda.

## Decisões pendentes (do dono)

1. Provedor padrão: Google (pago depois do crédito), Azure F0, ou Gemma local (sem custo, mais pesado)?
2. Uso só pessoal ou pretende distribuir o app?
3. Idioma de destino fixo em português do Brasil, ou escolhido pelo usuário?
4. A tradução oficial do Spotify já resolve o caso dele?

## Fases

**F0. Pré-requisitos.** Testar a tradução oficial no desktop. Decidir o provedor padrão. Confirmar o crate de cofre de chaves. *Pronto quando* as quatro decisões acima estiverem tomadas.

**F1. Modelo e cache.** Bloco `translation` no config. Campo de tradução em `LyricsData` ou cache separado por idioma. Testes em Rust: gravar, ler, trocar idioma, e rejeitar tradução com número de linhas diferente. *Pronto quando* os testes passarem e a letra original continuar igual.

**F2. Serviço de tradução.** Um trait `Translator` no back, com uma implementação por provedor. Chamada depois que a letra chega, em segundo plano. Falha de tradução não pode apagar a letra. *Pronto quando* uma música traduzida for salva no cache e reaberta sem nova chamada.

**F3. Interface.** Liga e desliga no painel de configurações. Linha traduzida pequena abaixo da atual, no mesmo índice. Some quando desligado. *Pronto quando* o teste de tela passar e o print mostrar a linha no tamanho do preset.

**F4. Medição.** Latência, consumo de cota e teste A/B de qualidade com 10 a 20 músicas, sem publicar as letras. *Pronto quando* houver números no documento, não estimativas.

**F5. Multiplataforma.** Build e teste em Windows e Linux (ver a pendência de CI do Linux). *Pronto quando* o app traduzir nos três sistemas.

## Depende de

- Painel de configurações e cascata do botão direito (já feitos).
- Contrato do back com `current_block_index` (já feito).
- Correção do comando `clear_lyrics_cache` (Ctrl+L), que hoje falha, porque o cache de tradução precisa ser limpo junto.
