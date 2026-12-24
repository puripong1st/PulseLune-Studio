"""Bundle license files from the exact Cargo dependency graph. No network requests."""
from collections import defaultdict
from pathlib import Path
import json
import subprocess
import argparse

root = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser()
parser.add_argument("--output", type=Path, default=root/"dist/stage/THIRD-PARTY-NOTICES.txt")
out = parser.parse_args().output.resolve()
meta = json.loads(subprocess.check_output([
    "cargo", "metadata", "--format-version", "1", "--manifest-path", "components/pulselink/Cargo.toml",
    "--filter-platform", "x86_64-pc-windows-gnu", "--offline", "--locked"
], cwd=root))
crates = {p["name"]: Path(p["manifest_path"]).parent for p in meta["packages"]}
index = []
texts = defaultdict(list)
for package in meta["packages"]:
    if package["source"] is None:
        continue
    name = package["name"]
    label = f"{name} {package['version']}"
    directory = Path(package["manifest_path"]).parent
    if name.startswith("winapi-x86_64"):
        directory = crates["winapi"]
    files = [f for f in directory.iterdir() if f.is_file() and
             f.name.lower().startswith(("license", "licence", "copying", "notice", "authors"))]
    if name == "dasp" or name.startswith("dasp_"):
        files = [root/"assets/LICENSE-dasp.txt"]
    if not files:
        raise ValueError(f"License material missing for {label}")
    index.append(f"{label} | {package['license']} | {package.get('repository') or ''}")
    for file in sorted(files):
        text = file.read_text(encoding="utf-8-sig").strip()
        if not text:
            raise ValueError(f"Empty {file.name} for {label}")
        texts[text].append(label)
out.parent.mkdir(exist_ok=True,parents=True)
with out.open("w",encoding="utf-8") as stream:
    stream.write("PulseLune Studio — Windows x64\nRust dependencies and build dependencies\n\n")
    stream.write("\n".join(sorted(index)))
    for text, names in texts.items():
        stream.write("\n\n"+"="*72+"\n"+", ".join(sorted(names))+"\n\n"+text+"\n")
print(f"Bundled {len(index)} dependency notices.")
