# Converte a versao escolhida de cada som para o projeto.
# Efeitos: WAV mono 44,1 kHz, sem silencio no inicio, volume (RMS) igual ao do som antigo, pico no maximo -1 dB.
# Loops: mesmo tratamento, sem cortar, com emenda suave de 30 ms. Musicas: OGG estereo com emenda de 400 ms.
import subprocess, numpy as np, soundfile as sf, sys, os
F = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "projects")
S = os.environ.get("SONS", "sons")  # pasta com <projeto>_<som>/<versao>.mp3 baixados do ElevenLabs
PICK = {  # nome: (versao, tipo)
 "ilha/jump": ("vhXE5t7BWHu3JlqIdkGd", "sfx"), "ilha/coin": ("IyGuuIX1LL4rDFHju1DG", "sfx"), "ilha/hit": ("S4Rn4nMccckv8XelOvyF", "sfx"),
 "parque/latido": ("RpF03uubledM0e2rxdUz", "sfx"), "parque/asas": ("r786fiLQzjpZYkJVV0uK", "sfx"), "parque/chute": ("qcIbVmhS5Ke1pTElmvcY", "sfx"),
 "parque/passaros": ("JiCmoh4wRs6sGeRoFBNK", "loop"), "parque/musica": ("jWhpxSDoPuYho9ONkjr2", "music"),
 "perseguicao/motor": ("61FsUlHy6q9tdfI9kJsf", "loop"), "perseguicao/sirene": ("eZT1FZ6Q9CDOp4UAwZ6h", "loop"),
 "perseguicao/derrapada": ("4MnZSj8TMwFIhifyTust", "sfx"), "perseguicao/batida": ("lhdx1FGKEMDw2714F7La", "sfx"), "perseguicao/musica": ("LnIUtAAiX3qqMcec9aKo", "music")}
SR = 44100
def load(f, ch):
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", f, "-ac", str(ch), "-ar", str(SR), "-f", "f32le", "-"], capture_output=True, check=True).stdout
    return np.frombuffer(raw, np.float32).reshape(-1, ch).copy()
rms = lambda x: float(np.sqrt((x ** 2).mean()) + 1e-9)
db = lambda v: 20 * np.log10(v)
for name, (gid, kind) in PICK.items():
    proj, n = name.split("/"); src = f"{S}/{proj}_{n}/{gid}.mp3"
    old = f"{F}/{proj}/sounds/{n}.wav"
    x = load(src, 2 if kind == "music" else 1)
    if kind == "sfx":
        pk = np.abs(x).max(); i = max(0, int(np.argmax(np.abs(x[:, 0]) > pk * .05)) - int(.005 * SR)); x = x[i:]
        e = int(.02 * SR); x[-e:] *= np.linspace(1, 0, e)[:, None]  # final sem estalo
    elif kind == "loop":
        c = int(.03 * SR); t = np.linspace(0, 1, c)[:, None]
        y = x[:-c].copy(); y[:c] = x[:c] * np.sqrt(t) + x[-c:] * np.sqrt(1 - t); x = y
    else:  # musica: corta o fade-out final e emenda o fim no comeco
        env = np.array([rms(x[k:k + SR // 10]) for k in range(0, len(x) - SR // 10, SR // 10)]); ref = np.median(env)
        end = len(env)
        while end > 1 and env[end - 1] < ref * .5: end -= 1
        x = x[:end * (SR // 10)]; c = int(.4 * SR); t = np.linspace(0, 1, c)[:, None]
        y = x[:-c].copy(); y[:c] = x[:c] * np.sqrt(t) + x[-c:] * np.sqrt(1 - t); x = y
    target = rms(sf.read(old)[0]) if os.path.exists(old) else rms(x)
    g = target / rms(x); pk = np.abs(x).max() * g
    if pk > .89: g *= .89 / pk  # pico no maximo -1 dB
    x = np.clip(x * g, -1, 1)
    if kind == "music":
        out = f"{F}/{proj}/sounds/{n}.ogg"; sf.write(out, x, SR, format="OGG", subtype="VORBIS")
    else:
        out = old; sf.write(out, x, SR, subtype="PCM_16")
    print(f"{name:24s} {kind:5s} {len(x)/SR:5.2f}s rms {db(rms(x)):6.1f} dB (antigo {db(target):6.1f}) pico {db(np.abs(x).max()):5.1f} dB {os.path.getsize(out)//1024} KB")
