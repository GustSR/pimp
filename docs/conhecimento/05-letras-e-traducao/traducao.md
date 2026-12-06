---
id: traducao-provedores
titulo: Provedores de tradução: franquias, dados enviados e riscos
tipo: referencia
status: parcial
data: 2026-12-05
tags: [traducao, azure, google, deepl, gemini, gemma, ollama, apple, custo, privacidade]
---

# Provedores de tradução: franquias, dados enviados e riscos

Preços e franquias mudam. Conferidos em 2026-12-05 quando indicado.

## Tabela

| Opção | Gratuita? | Limites | Dados enviados | Observação |
|---|---|---|---|---|
| **Azure Translator, plano F0** | Sim (Conferido) | 2 milhões de caracteres por mês; 50 mil por requisição; 1.000 elementos por requisição | Não armazena o texto (Relatado) | Exige conta Azure, com cartão (Relatado) |
| **Google Cloud Translation (NMT)** | Crédito de até US$ 10 por mês (Conferido), cerca de 500 mil caracteres | Crédito não acumula. Depois, US$ 20 por milhão (Conferido) | Não usado para treino (Relatado) | Exige faturamento ativo. Não se sabe se o crédito vale para o Translation LLM (Conferido) |
| **Google Translation LLM** | Não | US$ 10 por milhão de entrada e US$ 10 de saída (Conferido) | Não verificado | Mais caro |
| **DeepL API, plano Developer** | Sim, limitado | 1 milhão de caracteres no total, sem renovação (Conferido). Planos Free e Pro não são mais vendidos (Conferido) | Plano gratuito pode armazenar o conteúdo (Relatado) | Exige exibir nome ou logo da DeepL (Relatado) |
| **LibreTranslate ou Argos (local)** | Sim | Sem limite externo | Fica no seu computador | Pode exigir empacotar Python |
| **Gemma 4 via Ollama (local)** | Sim (Conferido) | Sem cota. Licença Apache 2.0 (Conferido no anúncio do Google) | Fica no seu computador | Modelo e4b ocupa de 6,6 a 9,5 GB (Conferido no Ollama). Memória de 16 GB ou mais é estimativa |
| **Framework Translation da Apple (Mac)** | Sim (Conferido) | Só idiomas já instalados. `init(installedSource:target:)` exige macOS 26 (Conferido no SDK instalado). `TranslationSession` desde o macOS 15 | No dispositivo | Precisa de ponte Swift no Tauri. Não existe no Windows. Suporte a pt-BR não verificado |
| **Gemini API, nível gratuito** | Sim, com limites por projeto | Limites variam por modelo | **Usado para melhorar produtos**, com possível revisão humana (Conferido) | **Não usar para letras.** O nível pago não usa o conteúdo (Conferido) |
| Cloudflare Workers AI | Franquia diária | 10 mil neurons por dia (Relatado) | Sem treino nem retenção (Relatado) | Reserva |
| OpenRouter (modelos `:free`) | Sim, com limites | 50 requisições por dia sem créditos (Relatado) | Depende do provedor | Lista muda com frequência |
| Mistral | Não | API sem plano gratuito (Relatado) | Não verificado | Descartar |
| MyMemory | Sim, limitado | Guarda os textos por prazo indefinido (Relatado) | Retenção e possível licença a terceiros (Relatado) | Evitar para letras |
| Endpoint não oficial do Google Translate | — | — | — | **Não usar.** Quebrado e contra os termos (Relatado) |

## Estimativa de capacidade

Com premissa **não verificada** de 2.000 a 3.000 caracteres por letra, 2 milhões de caracteres por mês cobrem cerca de 650 a 1.000 músicas novas por mês.

## Regras para qualquer tradução (Conferido nos termos e na lei)

- **Nunca enviar** título, artista, IDs ou letra vinda do Spotify para IA, nem local (Terms IV.2.1.1).
- O prompt deve conter só o texto da letra de fonte não Spotify, com índice de linha.
- Rotular a tradução como automática.
- Traduzir e guardar letra protegida depende de autorização do autor (Lei 9.610/1998, art. 29, IV). Ver `04-politica-e-juridico/direito-autoral-brasil.md`.
- **Chaves de API não podem ficar no app distribuído.** Cada usuário informa a própria chave, guardada no Chaveiro (macOS) ou no Gerenciador de Credenciais (Windows).
- Tradução em camada separada da exibição, com cache por idioma e fallback. Sem chave, mostrar só o original.

## Arquitetura recomendada (estimativa de engenharia)

- Traduzir a letra inteira uma vez por faixa, assim que ela for obtida, e para a próxima da fila.
- Pedir saída estruturada (JSON com índice e o mesmo número de linhas) e validar antes de gravar no cache, junto com os tempos.
- Interface única de tradutor no núcleo Rust, com backends em cadeia: Apple (no Mac), Gemma 4 local, provedor pago com chave do usuário.

## Teste recomendado (antes de decidir)

Teste A/B com 10 a 20 músicas, sem publicar as letras: comparar Apple, Gemma 4 local e Azure. Medir linhas preservadas, latência e uma nota humana para gírias e metáforas. **A qualidade em letras não foi medida em nenhum serviço.**

## Tradução oficial da Spotify (Conferido)

Anunciada em 04/02/2026, mundial, para Free e Premium, no idioma do aparelho. O anúncio não cita desktop nem português. **Testar no app desktop do dono** antes de qualquer código: se o ícone de tradução aparecer numa música com tradução, o recurso já cobre parte do pedido.
