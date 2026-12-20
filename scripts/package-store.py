import argparse
from pathlib import Path
import shutil
import subprocess
import tempfile
import xml.etree.ElementTree as ET

parser = argparse.ArgumentParser()
parser.add_argument("--version", required=True)
parser.add_argument("--exe", required=True)
parser.add_argument("--makeappx", required=True)
parser.add_argument("--out", required=True)
args = parser.parse_args()
root = Path(__file__).resolve().parents[1]
manifest = ET.parse(root / "store/AppxManifest.xml")
ns = "http://schemas.microsoft.com/appx/manifest/foundation/windows10"
ET.register_namespace("", ns)
ET.register_namespace("uap", "http://schemas.microsoft.com/appx/manifest/uap/windows10")
ET.register_namespace("rescap", "http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities")
version = args.version.split(".")
if len(version) != 3 or int(version[0]) < 1:
    raise SystemExit("Store version must have three parts and a nonzero first part")
manifest.getroot().find(f"{{{ns}}}Identity").set("Version", args.version + ".0")
out = Path(args.out).resolve()
out.parent.mkdir(parents=True, exist_ok=True)
with tempfile.TemporaryDirectory() as temporary:
    stage = Path(temporary)
    manifest.write(stage / "AppxManifest.xml", encoding="utf-8", xml_declaration=True)
    shutil.copyfile(args.exe, stage / "study-bloom.exe")
    shutil.copytree(root / "store/Assets", stage / "Assets")
    subprocess.run([args.makeappx, "pack", "/d", str(stage), "/p", str(out), "/o"], check=True)
