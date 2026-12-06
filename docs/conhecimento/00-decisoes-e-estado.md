---
id: decisoes-e-estado
titulo: Estado atual, decisões pendentes e urgências
tipo: decisao
status: confirmado
data: 2026-12-05
tags: [decisoes, urgencias, estado, prioridades]
---

# Estado atual, decisões pendentes e urgências

## Estado do código (2026-12-05)

- Branch `main`, commit `532ef8c`, árvore limpa. Nenhuma correção aplicada ainda: os achados de `02-auditoria/achados.md` estão **abertos**.
- O app compila no macOS (aarch64), `tsc` e `vite build` passam, 62 testes de interface passam e 19 estão pulados. Não há testes Rust.
- Nada desta base foi commitado.

## Urgências (ações do dono)

1. **Trocar o client secret do Spotify.** O `.env` está versionado desde o commit `2f7dc44` no upstream e no fork, e o repositório é público. A troca é feita no painel do Spotify. Conferido.
2. **Pedir a licença do código ao autor do upstream** (`skelgorn/pimp`). O README diz MIT, mas não existe arquivo `LICENSE` e a licença do repositório é nula. Conferido.
3. **Decidir o caminho da sincronia com o Spotify** (decisão D1 abaixo). Enquanto isso não for decidido, não construir a ligação entre a posição do Spotify e as linhas da letra.

## Decisões pendentes

| ID | Decisão | Opções | Recomendação registrada |
|---|---|---|---|
| D1 | Caminho para a sincronia com o Spotify | (a) pedir autorização por escrito à Spotify; (b) consulta jurídica; (c) mudar o modelo, por exemplo sincronia manual; (d) uso pessoal sem distribuição, aceitando o risco | (a) e (b) antes de distribuir; (c) se a autorização não vier. (d) é decisão do dono e não é recomendada |
| D2 | Escopo da tradução | interface; letras; ambos | começar pela interface |
| D3 | Provedor de tradução | Azure F0; Google (crédito); DeepL (1 milhão único); local (Gemma 4 ou Apple) | local para uso pessoal; Azure F0 se aceitar conta com cartão |
| D4 | Plataforma prioritária para sincronia | Windows (sessão de mídia); Mac (AppleScript) | testar os dois, depois de D1 |
| D5 | Licença do fork | pedir ao autor; permissão por escrito | pedir agora |
| D6 | Segredos e `.env` | trocar o client secret; autorizar ou não a remoção do `.env` do git | trocar agora |
| D7 | Uso pessoal ou público | até 5 usuários no modo de desenvolvimento, ou distribuição pública | pessoal, até D1 e D5 estarem resolvidas |

## Conclusões-chave (com a etiqueta de cada uma)

- **A Spotify proíbe sincronizar gravações com letras**, na página de dicas de conformidade. A política III.6 fala de mídia visual em geral. **Conferido.**
- **A API não tem webhook nem evento de reprodução.** Só há consulta periódica. **Conferido** no esquema oficial (sem endpoints de evento).
- **Não há número oficial de requisições por segundo.** Existe uma janela de 30 s e uma cota do modo de desenvolvimento por conta, sem valor publicado. **Conferido.** Os valores de cota de terceiros são **Relatado**.
- **Engenharia reversa e modificação do app são proibidas** pelas Diretrizes do Usuário. **Conferido.**
- **A letra pode vir do LRCLIB** (aberto, com tempo por linha). A licença dos dados não é declarada. **Conferido** no teste, **Não verificado** na licença.
- **A tradução é viável**: Azure tem 2 milhões de caracteres grátis por mês; Google tem crédito de US$ 10 por mês; DeepL plano Developer tem 1 milhão no total. **Conferido.**
- **Traduzir letra protegida depende de autorização do autor** (Lei 9.610/1998, art. 29, IV). **Conferido** pelo texto; não é parecer.

## Próximos passos sugeridos (sem depender de D1)

1. Corrigir a base da auditoria: login por PKCE com redirect em `127.0.0.1`, ajuste de offset que chega à tela, Ctrl+L, tratamento de 429 e de cota, e os cortes de chamadas de diagnóstico.
2. Escrever testes para o parser LRC, o bloco atual e o ajuste de offset, com dados locais.
3. Testar a tradução oficial da Spotify no app desktop do dono.
4. Medir o consumo real com log local e o gráfico de volume do painel, sem forçar erro 429.
