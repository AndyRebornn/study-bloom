"""Generate the desktop icon assets using only the Python standard library."""
from pathlib import Path
import math
import struct
import zlib

ROOT = Path(__file__).resolve().parents[1]


def png(size):
    petals = [(math.cos(i * math.tau / 6 - math.pi / 2),
               math.sin(i * math.tau / 6 - math.pi / 2)) for i in range(6)]
    rows = bytearray()
    for y in range(size):
        rows.append(0)
        for x in range(size):
            dx = (x + .5) / size * 64 - 32
            dy = (y + .5) / size * 64 - 32
            corner_x, corner_y = max(abs(dx) - 14, 0), max(abs(dy) - 14, 0)
            if corner_x * corner_x + corner_y * corner_y > 18 * 18:
                color = (0, 0, 0, 0)
            elif dx * dx + dy * dy < 4 * 4:
                color = (255, 255, 255, 255)
            else:
                petal = False
                if dx * dx + dy * dy < 25 * 25:
                    for cos, sin in petals:
                        along = dx * cos + dy * sin - 13
                        across = -dx * sin + dy * cos
                        if (along / 10) ** 2 + (across / 5.5) ** 2 < 1:
                            petal = True
                            break
                color = (157, 211, 255, 255) if petal else (15, 35, 70, 255)
            rows.extend(color)

    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data) & 0xffffffff)

    header = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b"")


assets = ROOT / "assets"
assets.mkdir(exist_ok=True)
(assets / "study-bloom.png").write_bytes(png(1024))
image = png(256)
ico = struct.pack("<HHH", 0, 1, 1)
ico += struct.pack("<BBBBHHII", 0, 0, 0, 0, 1, 32, len(image), 22)
(assets / "study-bloom.ico").write_bytes(ico + image)
