#!/usr/bin/env python3
"""Simulação: de onde vem o atraso da letra, e se mover o cálculo do back para o front muda algo.

Modela o caminho atual do LetrasPIP (ver 09-separacao-back-front/auditoria-front-back.md):

- O loop do front é sequencial: chama get_current_track, depois get_sync_state, dorme 1 s, repete.
- get_current_track chama o Spotify (R segundos) e, se a faixa mudou, chama update_track,
  que busca a letra (W segundos) enquanto o front espera (lib.rs segura o lock do sync_engine
  durante update_track; get_sync_state também espera esse lock).
- O Spotify reporta a posição atrasada de D segundos.

Compara:
- cálculo no back ou no front: mesma coleta de dados, mesmo instante. Deve dar o mesmo resultado.
- W (tempo da busca de letra) com lock preso (atual) ou solto (busca em segundo plano).
- sem interpolação (atual) ou com interpolação entre consultas.

Uso:
    python3 docs/conhecimento/_ferramentas/simulacao_latencia_arquitetura.py

Tudo é estimativa: R, D, W são premissas. Nada é medido no app. Sem rede, sem credenciais.
"""
import random
import statistics

D = 0.5            # atraso do relatório do Spotify (s)
SLEEP = 1.0        # espera do loop do front (s)
MUDANCA = 60.0     # instante em que a faixa muda (s)
FIM = 200.0        # fim da simulação (s)


def simular(W, interpola, lock_preso, seed=7):
    """Devolve lista de (tempo, erro, faixa_mostrada) para cada instante de exibição.

    lock_preso: True = a busca de letra bloqueia o loop (como hoje); False = roda em segundo plano.
    Onde a conta roda (back ou front) não aparece aqui: a coleta e os instantes são os mesmos,
    então o resultado é idêntico nos dois casos.
    """
    rnd = random.Random(seed)
    amostras = []          # (tempo_de_chegada_na_tela, posicao_reportada, instante_da_amostra, inicio_da_faixa)
    t = 0.0
    fetch_feito = False
    while t < FIM:
        r = rnd.uniform(0.1, 0.5)                 # ida e volta da chamada ao Spotify (s)
        amostra = t + r / 2                        # Spotify amostra no meio da chamada
        retorno = t + r                            # resposta volta ao front
        inicio = MUDANCA if amostra >= MUDANCA else 0.0
        posicao = amostra - D - inicio             # o que o Spotify reporta (atrasado em D)

        # Troca de faixa detectada nesta consulta: a busca de letra acontece agora.
        if inicio == MUDANCA and not fetch_feito and lock_preso:
            retorno += W                           # o front espera a busca (lock do sync_engine)
            fetch_feito = True
        elif inicio == MUDANCA and not fetch_feito:
            fetch_feito = True                     # busca em segundo plano: a resposta não espera

        # get_sync_state também espera o lock enquanto a busca roda
        if lock_preso and MUDANCA <= retorno <= MUDANCA + W:
            retorno = MUDANCA + W

        amostras.append((retorno, posicao, amostra, inicio))
        t = retorno + SLEEP                        # o loop só volta depois de receber a resposta

    # Para cada instante de exibição, usa a última amostra que já chegou.
    erros = []
    tempo = 0.0
    k = -1
    while tempo <= FIM:
        while k + 1 < len(amostras) and amostras[k + 1][0] <= tempo:
            k += 1
        if k >= 0:
            chegada, posicao, amostra, inicio = amostras[k]
            verdade = tempo - inicio_da_faixa(tempo)
            if interpola:
                estimado = posicao + (tempo - chegada)
            else:
                estimado = posicao
            erros.append((tempo, estimado - verdade, inicio))
        tempo += 0.1
    return erros


def inicio_da_faixa(tempo):
    return MUDANCA if tempo >= MUDANCA else 0.0


def resumo(erros):
    """Métricas:
    - regime: erro médio absoluto com a faixa estável (80 s a 180 s).
    - atraso até a faixa nova: quanto tempo depois da troca a tela mostra a faixa nova.
    - após a troca: erro máximo e tempo com erro > 1 s, contando só depois da faixa nova aparecer.
    """
    regime = [abs(e) for tm, e, _ in erros if 80 <= tm <= 180]
    nova = [tm for tm, _, f in erros if f == MUDANCA]
    if not nova:
        return statistics.mean(regime), float("nan"), 0.0, float("nan")
    primeira = nova[0]
    depois = [(tm, abs(e)) for tm, e, f in erros if f == MUDANCA and tm <= primeira + 25]
    pico = max(v for _, v in depois)
    ruim = sum(0.1 for _, v in depois if v > 1.0)
    return statistics.mean(regime), pico, ruim, primeira - MUDANCA


def main():
    print("Premissas: D=0,5 s; loop de 1 s; R entre 0,1 e 0,5 s; faixa muda em 60 s.")
    print("Erro = posição mostrada - posição real (valor absoluto).\n")
    cenarios = [
        ("Atual: lock preso, sem interpolação, W=3 s", dict(W=3, interpola=False, lock_preso=True)),
        ("Lock solto (busca em segundo plano), W=3 s", dict(W=3, interpola=False, lock_preso=False)),
        ("Lock preso + interpolação, W=3 s", dict(W=3, interpola=True, lock_preso=True)),
        ("Lock solto + interpolação, W=3 s", dict(W=3, interpola=True, lock_preso=False)),
    ]
    print(f"{'Cenário':<44} {'regime':>8} {'até faixa nova':>15} {'pico após':>10} {'>1 s após (s)':>14}")
    for nome, kw in cenarios:
        m, p, r, ate = resumo(simular(**kw))
        print(f"{nome:<44} {m:>6.2f} s {ate:>12.2f} s {p:>8.2f} s {r:>13.1f}")

    print("\nSensibilidade (sem interpolação, lock preso): tempo até a faixa nova aparecer")
    for W in [0, 1, 3, 10, 20]:
        _, p, r, ate = resumo(simular(W=W, interpola=False, lock_preso=True))
        print(f"  W = {W:>2} s  ->  faixa nova aparece após {ate:5.2f} s, pico {p:6.2f} s")

    print("\nCálculo no back x no front: não há linha separada porque a coleta é a mesma.")


if __name__ == "__main__":
    main()
