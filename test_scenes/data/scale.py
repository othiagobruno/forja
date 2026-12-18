"""Medida da peca 14: abrir o jogo com N scripts (padrao 300), cada um num objeto.
Gera numa pasta temporaria (fora do repositorio) o projeto com e sem data/ (80 itens) e mede, com o forja de
release, `forja check` e `forja run` de 1 quadro (abre o jogo e compila os scripts). Com dois forja (antes e
depois de uma mudanca), as rodadas sao intercaladas (A, B, A, B...) para a carga do Mac pesar igual nos dois;
o numero e a mediana. O forja_player usado e o da mesma pasta de cada forja.
Rodar: python3 test_scenes/data/scale.py caminho/forja [caminho/outro/forja] [--n 300] [--rodadas 10]"""
import json, os, statistics, subprocess, sys, tempfile, time

args = sys.argv[1:]
def opt(name, default):
    if name in args:
        i = args.index(name); v = int(args[i + 1]); del args[i:i + 2]; return v
    return default
N = opt("--n", 300)
ROUNDS = opt("--rodadas", 10)
BINS = args or ["forja"]

BODY = """// Script {i}: anda, conta toques e guarda um numero.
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


def project(root, data):
    for d in ["scenes", "scripts"]: os.makedirs(os.path.join(root, d), exist_ok=True)
    json.dump({"name": "Escala", "bundle_id": "com.forja.testes.escala", "version": "0.1.0", "start_scene": "main"}, open(os.path.join(root, "forja.json"), "w"))
    objs = [{"id": "camera", "position": [0, 20, 40], "rotation": [-25, 0, 0], "components": {"camera": {"fov": 60.0}}}]
    for i in range(N):
        open(os.path.join(root, "scripts", f"s{i:03}.rhai"), "w").write(BODY.format(i=i))
        objs.append({"id": f"o{i}", "position": [(i % 20) * 2.0 - 20, 0, (i // 20) * -2.0],
                     "components": {"mesh": {"shape": "box", "size": [1, 1, 1]}, "script": {"path": f"scripts/s{i:03}.rhai"}}})
    json.dump({"objects": objs}, open(os.path.join(root, "scenes", "main.scene.json"), "w"))
    if data:
        os.makedirs(os.path.join(root, "data"), exist_ok=True)
        json.dump([{"id": f"item_{k:02}", "nome": f"Item {k}", "preco": 5 * k} for k in range(80)], open(os.path.join(root, "data", "items.json"), "w"))


def once(cmd):
    t = time.perf_counter()
    out = subprocess.run(cmd, capture_output=True, text=True)
    if out.returncode != 0: print("falhou:", " ".join(cmd[:3]), out.stdout[-300:], out.stderr[-300:])
    return (time.perf_counter() - t) * 1000


with tempfile.TemporaryDirectory() as tmp:
    cases = []
    for data in (False, True):
        root = os.path.join(tmp, "com_data" if data else "sem_data")
        project(root, data)
        cases.append((f"{N} scripts, {'com data/ (80 itens)' if data else 'sem data/'}", root))
    print(f"{ROUNDS} rodadas intercaladas, mediana em ms:")
    for name, root in cases:
        res = {(b, k): [] for b in BINS for k in ("check", "run", "quadro")}
        for r in range(ROUNDS):
            # A ordem troca a cada rodada: quem roda primeiro nao leva vantagem de cache.
            for b in (BINS if r % 2 == 0 else BINS[::-1]):
                res[(b, "check")].append(once([b, "-p", root, "check"]))
                res[(b, "run")].append(once([b, "-p", root, "run", json.dumps({"frames": 1})]))
                # Custo por quadro: 600 quadros (10 s de jogo) com os 300 scripts rodando, sem a abertura.
                rep = json.loads(subprocess.run([b, "-p", root, "run", json.dumps({"frames": 600})], capture_output=True, text=True).stdout or "{}")
                if rep.get("simulate_ms") is not None: res[(b, "quadro")].append(rep["simulate_ms"] / 600)
        for b in BINS:
            print(f"  {name:<36} {os.path.basename(os.path.dirname(b)) or b:>8}: check {statistics.median(res[(b, 'check')]):7.1f} | abrir e 1 quadro {statistics.median(res[(b, 'run')]):7.1f} | por quadro {statistics.median(res[(b, 'quadro')] or [0]):6.3f}")
