"""Turns a calculated probe (probes/<scene>/<id>.probe, RGB9E5) into 6 PNG faces (+X, -X, +Y, -Y, +Z, -Z), the
format of the reflection probe's `faces` field. Used by the proof of port_faces (generate_port.py): the same cube read
back as images must reflect the same as the capture.
Usage, in test_scenes/light: python3 faces_from_probe.py probes/port/estudio.probe images/cube
Needs Pillow."""
import struct, sys, os
from PIL import Image

def rgb9e5(p):
    scale = 2.0 ** ((p >> 27) - 15 - 9)
    return [(p & 511) * scale, ((p >> 9) & 511) * scale, ((p >> 18) & 511) * scale]

def srgb(v):
    v = max(0.0, min(1.0, v))
    return round(255 * (12.92 * v if v <= 0.0031308 else 1.055 * v ** (1 / 2.4) - 0.055))

src, out = sys.argv[1], sys.argv[2]
b = open(src, "rb").read()
assert b[:4] == b"FPRB", "not a probe file"
side = struct.unpack("<I", b[8:12])[0]
os.makedirs(out, exist_ok=True)
n = side * side
for f, name in enumerate(["px", "nx", "py", "ny", "pz", "nz"]):
    img = Image.new("RGB", (side, side))
    px = struct.unpack(f"<{n}I", b[12 + f * n * 4: 12 + (f + 1) * n * 4])
    img.putdata([tuple(srgb(c) for c in rgb9e5(p)) for p in px])
    img.save(f"{out}/{name}.png")
print(f"{side} px faces in {out}")
