"""Medida da peca 14: projeto com N scripts (padrao 300), cada um num objeto, contra o mesmo projeto sem scripts.
Gera os dois projetos numa pasta temporaria (fora do repositorio) e mede, com o forja de release:
`forja check` (le e confere todos os scripts) e `forja run` de 1 quadro (abre o jogo e compila os scripts).
Rodar: python3 testes/dados/escala.py [caminho/do/forja] [N]"""
import json, os, subprocess, sys, tempfile, time

FORJA = sys.argv[1] if len(sys.argv) > 1 else "forja"
N = int(sys.argv[2]) if len(sys.argv) > 2 else 300

BODY = """// Script {i}: anda, conta toques e le um item dos dados.
fn on_start() {{
    this.base = position(this.id);
    this.toques = 0;
    this.fase = {i} % 7;
}}
fn on_update(dt) {{
    let t = time() + this.fase;
    if t % 2.0 < 1.0 {{ translate(this.id, 0.0, 0.0, 0.0); }}
    if this.toques > 3 {{ this.toques = 0; set_var("s{i}", t); }}
}}
fn on_tap() {{ this.toques += 1; }}
fn conta(a, b) {{
    let s = 0;
    for x in a..b {{ if x % 3 == 0 {{ s += x; }} else {{ s -= 1; }} }}
    s
}}
"""


def project(root, scripts):
    for d in ["scenes", "scripts", "data"]: os.makedirs(os.path.join(root, d), exist_ok=True)
    json.dump({"name": "Escala", "bundle_id": "com.forja.testes.escala", "version": "0.1.0", "start_scene": "main"}, open(os.path.join(root, "forja.json"), "w"))
    objs = [{"id": "camera", "position": [0, 20, 40], "rotation": [-25, 0, 0], "components": {"camera": {"fov": 60.0}}}]
    for i in range(N):
        o = {"id": f"o{i}", "position": [(i % 20) * 2.0 - 20, 0, (i // 20) * -2.0], "components": {"mesh": {"shape": "box", "size": [1, 1, 1]}}}
        if scripts:
            open(os.path.join(root, "scripts", f"s{i:03}.rhai"), "w").write(BODY.format(i=i))
            o["components"]["script"] = {"path": f"scripts/s{i:03}.rhai"}
        objs.append(o)
    json.dump({"objects": objs}, open(os.path.join(root, "scenes", "main.scene.json"), "w"))
    json.dump([{"id": f"item_{k}", "valor": k} for k in range(80)], open(os.path.join(root, "data", "itens.json"), "w"))


def timed(args, runs=3):
    best = None
    for _ in range(runs):
        t = time.perf_counter()
        out = subprocess.run(args, capture_output=True, text=True)
        ms = (time.perf_counter() - t) * 1000
        if out.returncode != 0 and '"ok": false' not in out.stdout: print(out.stdout[-400:], out.stderr[-400:])
        best = ms if best is None else min(best, ms)
    return best


with tempfile.TemporaryDirectory() as tmp:
    rows = []
    for name, scripts in [("sem scripts", False), (f"{N} scripts", True)]:
        root = os.path.join(tmp, name.replace(" ", "_"))
        project(root, scripts)
        c = timed([FORJA, "-p", root, "check"])
        r = timed([FORJA, "-p", root, "run", json.dumps({"frames": 1})])
        rows.append((name, c, r))
    for name, c, r in rows: print(f"{name:>12}: check {c:7.1f} ms | abrir o jogo e rodar 1 quadro {r:7.1f} ms")
    print(f"custo dos {N} scripts: check +{rows[1][1] - rows[0][1]:.1f} ms, abrir o jogo +{rows[1][2] - rows[0][2]:.1f} ms (melhor de 3)")
