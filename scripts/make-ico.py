from pathlib import Path
import struct

root = Path(__file__).resolve().parents[1]
png = (root / "assets/study-bloom-256.png").read_bytes()
header = struct.pack("<HHH", 0, 1, 1)
entry = struct.pack("<BBBBHHII", 0, 0, 0, 0, 1, 32, len(png), 22)
(root / "assets/study-bloom.ico").write_bytes(header + entry + png)
