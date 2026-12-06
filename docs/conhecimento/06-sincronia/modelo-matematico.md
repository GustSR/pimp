---
id: sincronia-modelo-matematico
titulo: Modelo matemático do erro de sincronia (simulação)
tipo: modelo
status: estimativa
data: 2026-12-05
tags: [sincronia, simulacao, erro, interpolacao, polling, latencia, atraso, linhas]
---

# Modelo matemático do erro de sincronia (simulação)

**Estimativas por simulação, não medições.** Premissas no topo; o script está em `_ferramentas/simulacao_sincronia.py` e reproduz os números.

## Premissas

- Áudio tocando sem pausas, a posição real é `t`.
- Atraso do relatório `D = 0,5 s` (o Spotify reporta `s − D` para uma amostra feita no instante `s`).
- Ida e volta `R = 0,3 s`; o instante real da amostragem cai em `±R/2` do meio da janela.
- Linhas de `L = 3 s` (duração média, premissa).
- Consultas a cada `T` segundos.

## Dois métodos

- **A, sem interpolação:** a tela mostra o último valor até a próxima consulta. A posição mostrada fica parada e o erro cresce no intervalo.
- **B, com interpolação:** a tela avança a partir do último valor. O erro fica quase constante entre consultas.

## Resultados (simulação com `seed` 7; reproduzível pelo script)

Os valores vêm da execução do script. Execuções com outra sequência aleatória podem variar em décimos de ponto percentual.

Depois do ajuste de um atraso constante (mediana do erro removida):

| Método | T (s) | Consultas por hora | Atraso a ajustar (viés médio) | Erro médio depois do ajuste | Tempo com linha errada, sem ajuste | Tempo com linha errada, com ajuste |
|---|---|---|---|---|---|---|
| A | 1 | 3.600 | −1,15 s | 0,26 s | 49,3% | 16,4% |
| A | 2 | 1.800 | −1,65 s | 0,50 s | 43,5% | 16,8% |
| A | 5 | 720 | −3,15 s | 1,25 s | 76,6% | 41,6% |
| B | 2 | 1.800 | −0,50 s | 0,08 s | 16,7% | 2,5% |
| B | 5 | 720 | −0,51 s | 0,08 s | 16,7% | 2,6% |
| B | 15 | 240 | −0,50 s | 0,08 s | 16,5% | 2,5% |

## Sensibilidade (método A e B, T = 2 s, `seed` 11)

| Caso | B | A |
|---|---|---|
| Atraso constante, linhas de 3 s | 2,5% | 17,3% |
| Atraso variando ±0,3 s, linhas de 3 s | 5,5% | 17,5% |
| Atraso variando ±0,3 s, linhas de 2 s | 8,2% | 49,5% |
| Atraso variando ±0,3 s, linhas de 4 s | 4,0% | 24,8% |

## Leituras

1. **A interpolação pesa mais que a frequência.** Com interpolação, consultar a cada 2 s erra menos que consultar a cada 1 s sem ela, e usa metade das consultas.
2. **O ajuste manual corrige o atraso constante.** Com interpolação, o ajuste fica em torno de 0,5 s; sem ela, passa de 1 s.
3. **O que o ajuste não corrige** é a variação do atraso e o intervalo entre consultas. Linhas curtas sofrem mais.
4. **Pausa, pulo e busca** levam até um intervalo de consulta para aparecer. Isso não entra na tabela acima.

## Conta simples (ordem de grandeza)

Erro médio de 1 s:
- verso de 3 s: a linha errada aparece cerca de 1/3 do tempo daquele trecho;
- estrofe de 10 s: cerca de 1/10.

Essa conta é só para intuição. Para o método A, o erro varia dentro do intervalo, e a tabela mostra que a fração real é maior.

## Limites

- Premissas de `D`, `R` e `L` não foram medidas no PC do dono.
- Não se mediu o atraso do Spotify nem da saída de áudio (Bluetooth, AirPlay).
- A simulação não cobre pausa, troca de faixa nem busca.

## Para medir de verdade

Registrar, em log local, `t_envio`, `t_resposta`, `RTT`, `progress_ms`, `timestamp` e o instante em que a linha muda na tela, e comparar com o som. Esse procedimento junta a posição do Spotify com a letra, então depende da decisão D1 (ver `00-decisoes-e-estado.md`).
