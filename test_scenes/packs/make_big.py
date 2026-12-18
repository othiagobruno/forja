"""Gera as duas fotos grandes do pacote "grande" (1024 x 1024, 4 MB cada na memoria, poucos KB no disco)."""
import struct, zlib, pathlib

def png(path, w, h, color):
    rows = bytearray()
    for y in range(h):
        rows.append(0)
        for x in range(w):
            t = (x // 64 + y // 64) % 2
            rows += bytes(c if t else c // 2 for c in color) + b"\xff"
    def chunk(k, d): return struct.pack(">I", len(d)) + k + d + struct.pack(">I", zlib.crc32(k + d))
    data = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(bytes(rows), 9)) + chunk(b"IEND", b"")
    pathlib.Path(path).write_bytes(data)

here = pathlib.Path(__file__).parent / "images" / "big"
png(here / "photo_a.png", 1024, 1024, (220, 120, 60))
png(here / "photo_b.png", 1024, 1024, (60, 140, 220))
