#!/usr/bin/env python3
"""Simulação do erro de sincronia (método A sem interpolação, método B com interpolação).

Uso:
    python3 docs/conhecimento/_ferramentas/simulacao_sincronia.py

Premissas (ver 06-sincronia/modelo-matematico.md):
  D = atraso do relatório (s), R = ida e volta (s), L = duração média de uma linha (s).
Reproduz as tabelas do documento. Não usa rede nem credenciais.
"""
import bisect
import math
import random
import statistics


def simular(metodo, T, D=0.5, D_var=0.0, R=0.3, L=3.0, horizonte=3000.0, n=200000, seed=7):
    rnd = random.Random(seed)
    fase = rnd.uniform(0.0, T)
    amostras = []
    k = 0
    while True:
        s_mid = fase + k * T
        if s_mid > horizonte:
            break
        s_real = s_mid + rnd.uniform(-R / 2, R / 2)
        d_k = D + rnd.uniform(-D_var, D_var)
        amostras.append((s_mid + R / 2, s_real - d_k, s_mid))
        k += 1
    chegadas = [a[0] for a in amostras]
    erros, instantes = [], []
    for _ in range(n):
        t = rnd.uniform(100.0, horizonte - 100.0)
        i = bisect.bisect_right(chegadas, t) - 1
        _, valor, s_mid = amostras[i]
        est = valor if metodo == "A" else valor + (t - s_mid)
        erros.append(est - t)
        instantes.append(t)
    c = statistics.median(erros)
    m = len(erros)
    abs_r = 0.0
    sem = 0
    com = 0
    for t, e in zip(instantes, erros):
        r = e - c
        abs_r += abs(r)
        if math.floor((t + r) / L) != math.floor(t / L):
            com += 1
        if math.floor((t + e) / L) != math.floor(t / L):
            sem += 1
    return c, abs_r / m, sem / m, com / m


def main():
    print("Premissas: D=0,5 s; R=0,3 s; L=3 s; sem variação do atraso")
    print("Método  T(s)  viés médio  erro após ajuste  linha errada sem ajuste  com ajuste  consultas/h")
    for met, T in [("A", 1), ("A", 2), ("A", 5), ("B", 2), ("B", 5), ("B", 15)]:
        c, er, sem, com = simular(met, T)
        print(f"{met:^6}  {T:^4}  {c:+8.2f} s  {er:14.2f} s  {100*sem:19.1f}%  {100*com:9.1f}%  {3600/T:10.0f}")

    print()
    print("Sensibilidade (T=2 s, seed 11): linha errada com ajuste")
    casos = [("atraso constante, linhas de 3 s", 0.0, 3.0),
             ("atraso ±0,3 s, linhas de 3 s", 0.3, 3.0),
             ("atraso ±0,3 s, linhas de 2 s", 0.3, 2.0),
             ("atraso ±0,3 s, linhas de 4 s", 0.3, 4.0)]
    for nome, dvar, L in casos:
        b = simular("B", 2, D_var=dvar, L=L, seed=11)[3]
        a = simular("A", 2, D_var=dvar, L=L, seed=11)[3]
        print(f"  {nome:<34} B={100*b:5.1f}%  A={100*a:5.1f}%")


if __name__ == "__main__":
    main()
