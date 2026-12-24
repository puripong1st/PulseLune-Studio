"""Copy only the known Windows release modules and locale files into staging."""
import hashlib
from pathlib import Path
import sys
from zipfile import ZipFile

archive, destination = Path(sys.argv[1]), Path(sys.argv[2])
expected = "e71535529383c4da2dd33fc3913bc5a236827a083de6cba15dd45d0eaeafae50"
if hashlib.sha256(archive.read_bytes()).hexdigest() != expected:
    raise SystemExit("Video archive checksum mismatch")
required = {"moonlight-obs.dll", "moonlight-dec-ff7.dll", "moonlight-dec-ff8.dll"}
found = set()
with ZipFile(archive) as z:
    for name in z.namelist():
        basename = name.replace("\\", "/").split("/")[-1]
        if name.startswith("obs-plugins/64bit/") and basename in required:
            target = destination / "bin/64bit" / basename
            found.add(basename)
        elif name.startswith("data/obs-plugins/moonlight-obs/locale/") and basename.endswith(".ini"):
            target = destination / "data/locale" / basename
        else:
            continue
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(z.read(name))
if found != required:
    raise SystemExit(f"Missing video modules: {required - found}")
