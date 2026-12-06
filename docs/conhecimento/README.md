---
id: readme
titulo: Base de conhecimento do LetrasPIP (índice mestre)
tipo: indice
status: confirmado
data: 2026-12-05
tags: [indice, leia-primeiro, guia]
---

# Base de conhecimento do LetrasPIP

Base local com o que foi levantado sobre o LetrasPIP entre 4 e 5 de dezembro de 2026: auditoria do código, pesquisa de sincronismo com o Spotify, limite e cota da API, e varredura de projetos parecidos. Foi organizada para que uma IA ache rápido o que precisa e saiba o quanto cada afirmação vale.

## Como uma IA deve usar esta base

1. Leia `indice.json` para localizar documentos por `id`, `tipo`, `status` e `tags`.
2. Leia `00-decisoes-e-estado.md` antes de qualquer recomendação. Ele diz o que já foi decidido e o que está pendente.
3. Leia o documento do tema. Cada um tem cabeçalho com `status` e `data`.
4. Antes de afirmar algo como fato, confira a etiqueta da afirmação (abaixo). Relato de terceiro não é regra da Spotify.
5. Endereços e fontes estão em `fontes.md`. Dados brutos com o retorno de cada agente estão em `dados/`.

## Etiquetas de confiança

| Etiqueta | Significa | Pode ser usada como fato? |
|---|---|---|
| **Conferido** | Verificado em fonte primária (documentação oficial, código, registro público) ou por leitura de código público | Sim, com a data indicada |
| **Relatado** | Veio de pesquisa, relato de comunidade ou resumo de busca, sem checagem independente | Não. Usar como hipótese |
| **Não verificado** | Falta fonte ou teste | Não. Marcar como lacuna |
| **Estimativa** | Conta ou projeção feita a partir de premissas | Só como ordem de grandeza, com as premissas |

## Estrutura

```
docs/conhecimento/
├── README.md                      ← este índice
├── indice.json                    ← índice lido por máquina (gerado)
├── 00-decisoes-e-estado.md        ← estado atual, decisões pendentes, urgências
├── 01-app/arquitetura.md          ← como o app funciona, arquivos, fluxos
├── 02-auditoria/achados.md        ← 47 achados consolidados da auditoria
├── 03-spotify-api/                ← API oficial: endpoints e tempo, limites, login, mudanças
├── 04-politica-e-juridico/        ← regras da Spotify, casos públicos, direito autoral
├── 05-letras-e-traducao/          ← provedores de letra e de tradução; itens da pesquisa (gerado)
├── 06-sincronia/                  ← modelo matemático, simulação, estratégias e riscos
├── 07-projetos-existentes/        ← projetos parecidos, lições, catálogo (gerado)
├── 08-fork/estado-e-riscos.md     ← o fork: origem, licença, segredos, bugs
├── fontes.md                      ← todos os endereços citados (gerado)
├── glossario.md                   ← termos
├── dados/                         ← JSON com o retorno de cada agente dos workflows
└── _ferramentas/                  ← gerar.py (índice e catálogo); simulacao_sincronia.py
```

## Mapa por pergunta

| Pergunta | Onde procurar |
|---|---|
| O que está decidido e o que falta decidir? | `00-decisoes-e-estado.md` |
| Como o app funciona? | `01-app/arquitetura.md` |
| O que está quebrado e o que corrigir primeiro? | `02-auditoria/achados.md` |
| Quantas requisições por segundo a API aguenta? | `03-spotify-api/limites-cotas-e-polling.md` |
| Dá para pegar a posição da música? Tem webhook? | `03-spotify-api/endpoints-e-tempo.md` |
| Posso sincronizar letra com a faixa? | `04-politica-e-juridico/politica-da-spotify.md` e `06-sincronia/` |
| Quem já fez algo parecido? | `07-projetos-existentes/` |
| Qual provedor de letra ou tradução usar? | `05-letras-e-traducao/` |
| Posso usar o código de outro projeto? | `07-projetos-existentes/licoes.md` e `08-fork/estado-e-riscos.md` |

## Aviso sobre o repositório

O repositório `GustSR/pimp` é **público**. Esta pasta contém achados de segurança (por exemplo, arquivo `.env` versionado, e a necessidade de trocar o client secret) e análise de riscos jurídicos. **Não versionar esta pasta sem decisão do dono.** Nenhum valor de segredo está aqui.

## Como regenerar os arquivos derivados

```bash
python3 docs/conhecimento/_ferramentas/gerar.py
```

Isso recria `indice.json`, `fontes.md`, `07-projetos-existentes/catalogo.md` e `05-letras-e-traducao/itens-pesquisa-sincronia.md` a partir de `dados/`. A simulação de sincronismo roda com `python3 docs/conhecimento/_ferramentas/simulacao_sincronia.py`.

## Limites gerais da base

- Nada foi executado com a conta do dono nem com credenciais. Os números de limite e de cota são de terceiros ou estimativas.
- Não há parecer jurídico. A análise de direito é leitura de textos públicos.
- Estrelas, datas e licenças de projetos são de 2026-12-05 e mudam.
