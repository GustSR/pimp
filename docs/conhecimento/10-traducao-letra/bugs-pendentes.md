---
id: traducao-bugs-pendentes
titulo: Bugs pendentes da tradução e da tela
tipo: pendencias
status: aberto (2026-12-07)
data: 2026-12-07
tags: [traducao, bug, pendencia, tela, ia]
---

# Bugs pendentes da tradução e da tela

## 1. Tradução falha uma vez e não tenta de novo (aberto)

- **Sintoma:** a música toca com a tradução ligada, mas a letra fica sem tradução. Desligar e ligar **Mostrar tradução** resolve.
- **Caso real:** "Behind Blue Eyes" (Limp Bizkit), 48 linhas, salva às 15:41 sem tradução. As músicas Aerosmith e Ozzy, que tocaram antes, traduziram normalmente. Testado depois direto no proxy: funcionou.
- **Causa provável:** a chamada falhou uma vez (lentidão ou erro momentâneo do proxy). A falha vai só para o log (`warn!`), e o app não tenta de novo até a música mudar.
- **Correção planejada:** tentar de novo quando a letra não tem tradução e a opção está ligada (com espera crescente e limite de tentativas).

## 2. Usuário não sabe se a tradução está em andamento ou falhou (aberto)

- **Sintoma:** sem aviso, a linha traduzida simplesmente não aparece.
- **Correção planejada:** mostrar "traduzindo…" enquanto a chamada roda e um aviso curto quando falhar, com o motivo (sem a chave).

## Notas

- O erro de resposta cortada (limite de tokens) já foi corrigido: o app envia `max_tokens` de 8192.
- Modelos de raciocínio, como `groqgptoss20b`, gastam o limite pensando. Se a resposta vier vazia com `finish_reason: length`, aumentar o limite resolve.
