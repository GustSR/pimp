#!/usr/bin/env python3
"""Regenera os arquivos derivados da base de conhecimento.

Uso (a partir da raiz do repositório):
    python3 docs/conhecimento/_ferramentas/gerar.py

Gera:
  - docs/conhecimento/indice.json                      (índice de todos os documentos, lido do front matter)
  - docs/conhecimento/fontes.md                        (todos os endereços http(s) citados em dados/)
  - docs/conhecimento/07-projetos-existentes/catalogo.md
  - docs/conhecimento/07-projetos-existentes/catalogo.json
  - docs/conhecimento/05-letras-e-traducao/itens-pesquisa-sincronia.md

Não altera nenhum dado bruto em dados/. Não usa rede nem credenciais.
"""
import json
import os
import re
import glob

RAIZ = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
DADOS = os.path.join(RAIZ, "dados")

URL_RE = re.compile(r"https?://[^\s\)\]\}\"'<>,;]+")


def ler_json(nome):
    with open(os.path.join(DADOS, nome), encoding="utf-8") as f:
        return json.load(f)


def escapar(texto):
    s = "" if texto is None else str(texto)
    return s.replace("|", "\\|").replace("\n", " ").strip()


def curto(texto, n):
    s = escapar(texto)
    return s if len(s) <= n else s[: n - 1].rstrip() + "…"


# ---------------------------------------------------------------- catálogo de projetos
def gerar_catalogo():
    dados = ler_json("varredura_projetos.json")
    res = dados["resultados"]

    itens, vistos = [], set()
    for rotulo, valor in res.items():
        if not (rotulo.startswith("pesquisa:") or rotulo.startswith("extra:")):
            continue
        if not valor:
            continue
        for it in valor.get("itens", []):
            chave = (it.get("url") or it.get("nome", "")).lower().rstrip("/")
            if chave in vistos:
                continue
            vistos.add(chave)
            itens.append(dict(it, trilha=rotulo.split(":", 1)[1]))

    verif = {}
    for rotulo, valor in res.items():
        if rotulo.startswith("verifica:") and valor:
            base = rotulo.replace(" (tentativa 2)", "")
            verif[base.split(":", 1)[1]] = valor

    linhas_json = []
    for it in itens:
        v = verif.get(it["nome"][:40], {}) or {}
        linhas_json.append({
            "nome": it.get("nome"),
            "categoria": it.get("categoria"),
            "trilha": it.get("trilha"),
            "url": it.get("url"),
            "plataformas": it.get("plataformas"),
            "mecanismo_posicao": it.get("mecanismo_posicao"),
            "fonte_letra": it.get("fonte_letra"),
            "traducao": it.get("traducao"),
            "janela_flutuante": it.get("janela_flutuante"),
            "licenca": it.get("licenca"),
            "estrelas": it.get("estrelas"),
            "ultima_atividade": it.get("ultima_atividade"),
            "status": it.get("status"),
            "relevancia": it.get("relevancia"),
            "o_que_aprender": it.get("o_que_aprender"),
            "riscos": it.get("riscos"),
            "verificacao": {
                "veredito": v.get("veredito"),
                "status": v.get("status"),
                "detalhe": v.get("detalhe"),
            } if v else None,
        })

    dir_cat = os.path.join(RAIZ, "07-projetos-existentes")
    os.makedirs(dir_cat, exist_ok=True)
    with open(os.path.join(dir_cat, "catalogo.json"), "w", encoding="utf-8") as f:
        json.dump(linhas_json, f, ensure_ascii=False, indent=1)

    cab = (
        "---\n"
        "id: catalogo-projetos\n"
        "titulo: Catálogo de projetos e recursos (gerado)\n"
        "tipo: catalogo\n"
        "status: parcial\n"
        "data: 2026-12-05\n"
        "tags: [projetos, catalogo, spotify, letras, windows, macos, spicetify]\n"
        "---\n\n"
        "# Catálogo de projetos e recursos (gerado)\n\n"
        "Gerado de `dados/varredura_projetos.json`. Estrelas, datas e licenças são de 2026-12-05. "
        "Campo **Verificação**: `confirmado` ou `corrigido` = conferido na fonte primária; "
        "`nao_verificavel` ou vazio = pista, não fato. Texto integral em `catalogo.json`.\n\n"
        "| Item | Categoria | Mecanismo | Licença | Estrelas | Atividade | Status | Verificação |\n"
        "|---|---|---|---|---|---|---|---|\n"
    )
    corpo = []
    for it in linhas_json:
        ver = it["verificacao"]["veredito"] if it["verificacao"] else "não verificado"
        corpo.append(
            "| {nome} | {cat} | {mec} | {lic} | {est} | {ativ} | {st} | {ver} |".format(
                nome=curto(it["nome"], 70),
                cat=escapar(it["categoria"]),
                mec=escapar(it["mecanismo_posicao"]),
                lic=curto(it["licenca"], 40),
                est=curto(it["estrelas"], 40),
                ativ=curto(it["ultima_atividade"], 50),
                st=escapar(it["status"]),
                ver=escapar(ver),
            )
        )
    with open(os.path.join(dir_cat, "catalogo.md"), "w", encoding="utf-8") as f:
        f.write(cab + "\n".join(corpo) + "\n")
    return len(linhas_json)


# ---------------------------------------------------------------- itens da pesquisa de sincronia
def gerar_itens_sincronia():
    dados = ler_json("sincronia_pesquisa.json")
    res = dados["resultados"]
    linhas = []
    for rotulo, valor in res.items():
        if not rotulo.startswith("pesquisa:") or not valor:
            continue
        trilha = rotulo.split(":", 1)[1]
        for it in valor.get("itens", []):
            linhas.append((trilha, it))

    destino = os.path.join(RAIZ, "05-letras-e-traducao")
    os.makedirs(destino, exist_ok=True)
    cab = (
        "---\n"
        "id: itens-pesquisa-sincronia\n"
        "titulo: Itens da pesquisa de sincronismo, letra e tradução (gerado)\n"
        "tipo: catalogo\n"
        "status: parcial\n"
        "data: 2026-12-04\n"
        "tags: [letras, traducao, spotify, sincronia, lrclib, azure, google, deepl]\n"
        "---\n\n"
        "# Itens da pesquisa de sincronismo, letra e tradução (gerado)\n\n"
        "Gerado de `dados/sincronia_pesquisa.json` (trilhas `pesquisa:*`). "
        "Status e grátis são classificações da pesquisa; a verificação está em `dados/sincronia_pesquisa.json` (chave `verifica:*`). "
        "Relevância `alta` = prioridade para decisão.\n\n"
        "| Trilha | Item | Tipo | Status | Grátis | Risco | Relevância |\n"
        "|---|---|---|---|---|---|---|\n"
    )
    corpo = []
    for trilha, it in linhas:
        corpo.append(
            "| {tr} | {nome} | {tipo} | {st} | {gr} | {ri} | {rel} |".format(
                tr=escapar(trilha),
                nome=curto(it.get("nome"), 80),
                tipo=escapar(it.get("tipo")),
                st=escapar(it.get("status_2026")),
                gr=escapar(it.get("gratis")),
                ri=escapar(it.get("risco_tos_legal")),
                rel=escapar(it.get("relevancia")),
            )
        )
    with open(os.path.join(destino, "itens-pesquisa-sincronia.md"), "w", encoding="utf-8") as f:
        f.write(cab + "\n".join(corpo) + "\n")
    return len(linhas)


# ---------------------------------------------------------------- fontes
def gerar_fontes():
    onde = {}
    for caminho in sorted(glob.glob(os.path.join(DADOS, "*.json"))):
        nome = os.path.basename(caminho)
        with open(caminho, encoding="utf-8") as f:
            texto = f.read()
        for url in URL_RE.findall(texto):
            url = url.rstrip(".")
            onde.setdefault(url, set()).add(nome)

    cab = (
        "---\n"
        "id: fontes\n"
        "titulo: Endereços citados (gerado)\n"
        "tipo: fontes\n"
        "status: confirmado\n"
        "data: 2026-12-05\n"
        "tags: [fontes, urls]\n"
        "---\n\n"
        "# Endereços citados (gerado)\n\n"
        "Todos os endereços http(s) encontrados em `dados/*.json`. "
        "Estar aqui não significa que o conteúdo foi conferido: veja o status de cada afirmação no documento que a cita.\n\n"
        "| Endereço | Onde aparece |\n|---|---|\n"
    )
    linhas = ["| {u} | {d} |".format(u=escapar(u), d=", ".join(sorted(v))) for u, v in sorted(onde.items())]
    with open(os.path.join(RAIZ, "fontes.md"), "w", encoding="utf-8") as f:
        f.write(cab + "\n".join(linhas) + "\n")
    return len(onde)


# ---------------------------------------------------------------- índice
def front_matter(caminho):
    with open(caminho, encoding="utf-8") as f:
        texto = f.read()
    m = re.match(r"^---\n(.*?)\n---\n", texto, re.S)
    if not m:
        return None
    meta = {}
    for linha in m.group(1).splitlines():
        if ":" in linha:
            chave, valor = linha.split(":", 1)
            meta[chave.strip()] = valor.strip()
    if "tags" in meta:
        meta["tags"] = [t.strip() for t in meta["tags"].strip("[]").split(",") if t.strip()]
    return meta


def gerar_indice():
    docs = []
    for caminho in sorted(glob.glob(os.path.join(RAIZ, "**", "*.md"), recursive=True)):
        rel = os.path.relpath(caminho, RAIZ)
        if rel.startswith("_ferramentas"):
            continue
        meta = front_matter(caminho)
        if not meta:
            continue
        docs.append({
            "id": meta.get("id", rel),
            "titulo": meta.get("titulo", rel),
            "caminho": rel,
            "tipo": meta.get("tipo"),
            "status": meta.get("status"),
            "data": meta.get("data"),
            "tags": meta.get("tags", []),
        })

    dados = []
    descricoes = {
        "auditoria_codigo.json": "Achados brutos da auditoria (10 recortes, verificações e executor de evidências).",
        "sincronia_pesquisa.json": "Pesquisa de sincronismo, letra e tradução: itens por trilha e verificações.",
        "limite_api.json": "Limite e cota do polling da Web API: pesquisa, verificações e síntese.",
        "varredura_projetos.json": "Varredura de projetos existentes: itens, verificações, crítica e síntese.",
        "catalogo_projetos.json": "Catálogo de projetos (derivado de varredura_projetos.json).",
    }
    for caminho in sorted(glob.glob(os.path.join(DADOS, "*.json"))):
        nome = os.path.basename(caminho)
        dados.append({
            "id": "dados-" + os.path.splitext(nome)[0],
            "titulo": descricoes.get(nome, nome),
            "caminho": os.path.relpath(caminho, RAIZ),
            "tipo": "dados-brutos",
            "status": "confirmado",
            "data": None,
            "tags": ["dados"],
        })

    indice = {
        "base": "LetrasPIP: base de conhecimento local (auditoria, pesquisa de sincronismo, limite da API, varredura de projetos)",
        "gerado_por": "docs/conhecimento/_ferramentas/gerar.py",
        "documentos": docs,
        "dados": dados,
    }
    with open(os.path.join(RAIZ, "indice.json"), "w", encoding="utf-8") as f:
        json.dump(indice, f, ensure_ascii=False, indent=1)
    return len(docs), len(dados)


if __name__ == "__main__":
    n_cat = gerar_catalogo()
    n_sinc = gerar_itens_sincronia()
    n_urls = gerar_fontes()
    n_docs, n_dados = gerar_indice()
    print(f"catálogo: {n_cat} projetos | itens de sincronia: {n_sinc} | endereços: {n_urls}")
    print(f"índice: {n_docs} documentos, {n_dados} arquivos de dados")
