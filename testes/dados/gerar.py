"""Cena de teste neutra dos dados do projeto (data/*.json, data(), regras do check) e da data e hora.
Gera data/itens.json (80 itens), data/grupos.json, data/regras_do_dia.json e data/_rules.json, a cena main e
o script. A cena mostra quantos itens ha, o preco medio, o item do dia (pelo dia do ano) e quantos dias faltam
para uma data. A prova (prova.json) fixa o relogio: o item do dia sai sempre o mesmo.
Rodar: python3 testes/dados/gerar.py"""
import json, os

HERE = os.path.dirname(os.path.abspath(__file__))
GRUPOS = ["leve", "medio", "pesado", "raro"]
COR = ["#e8c547", "#5fb3e8", "#9be36b", "#e86b9b"]


def w(rel, v, compact=False):
    p = os.path.join(HERE, rel)
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, "w") as f:
        if compact:  # um item por linha: o check aponta a linha certa
            f.write("[\n" + ",\n".join("  " + json.dumps(x, ensure_ascii=False) for x in v) + "\n]\n")
        else:
            json.dump(v, f, indent=2, ensure_ascii=False)
            f.write("\n")


itens = []
for i in range(1, 81):
    g = GRUPOS[(i - 1) % 4]
    it = {"id": f"item_{i:02}", "nome": f"Item {i}", "grupo": g, "preco": 5 * i, "peso": round(0.5 + (i % 7) * 0.25, 2)}
    if i % 5 == 0: it["combina"] = [f"item_{i - 1:02}", f"item_{i - 2:02}"]
    itens.append(it)
w("data/itens.json", itens, compact=True)
w("data/grupos.json", {g: {"nome": g.capitalize(), "cor": COR[k], "limite": 10 + 5 * k} for k, g in enumerate(GRUPOS)})
w("data/regras_do_dia.json", {"premio_base": 10, "premio_por_dia": 5, "dias_maximo": 7})
w("data/_rules.json", {
    "itens": {"key": "id", "fields": {
        "nome": {"type": "string", "required": True},
        "grupo": {"type": "string", "required": True, "ref": "grupos"},
        "preco": {"type": "integer", "required": True, "min": 0},
        "peso": {"type": "number", "min": 0, "max": 10},
        "combina": {"type": "array", "ref": "itens"}}},
    "grupos": {"fields": {
        "nome": {"type": "string", "required": True},
        "cor": {"type": "string", "required": True},
        "limite": {"type": "integer", "min": 1}}},
})
w("forja.json", {"name": "Dados do projeto", "bundle_id": "com.forja.testes.dados", "version": "0.1.0", "start_scene": "main", "orientation": "portrait"})


def text(id, y, size=22):
    return {"id": id, "components": {"text": {"text": "", "size": size, "color": "#ffffff", "anchor": "top_left", "offset": [24.0, y]}}}


w("scenes/main.scene.json", {"settings": {"sky_color": "#1d2330"}, "objects": [
    {"id": "camera", "position": [0.0, 3.0, 8.0], "rotation": [-15.0, 0.0, 0.0], "components": {"camera": {"fov": 60.0}}},
    {"id": "sol", "rotation": [-50.0, 30.0, 0.0], "components": {"light": {"kind": "directional", "intensity": 6000.0}}},
    {"id": "catalogo", "components": {"script": {"path": "scripts/catalogo.rhai"}}},
    {"id": "amostra", "position": [0.0, 1.0, 0.0], "components": {"mesh": {"shape": "box", "size": [1.5, 1.5, 1.5], "color": "#ffffff"}}},
    text("titulo", 40.0, 28), text("total", 90.0), text("media", 125.0), text("do_dia", 160.0), text("faltam", 195.0), text("hoje", 230.0),
]})
print("ok: data/ (80 itens), cena main")
