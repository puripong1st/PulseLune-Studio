"""Package corresponding source without build artifacts or Git metadata."""
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
import os
import argparse
import re

root = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser()
version = re.search(r'^version = "([^"]+)"', (root / "components/pulselink/crates/pulselink-studio/Cargo.toml").read_text(encoding="utf-8"), re.M)[1]
parser.add_argument("--output", type=Path, default=root / "dist" / f"PulseLune-Studio-{version}-source.zip")
out = parser.parse_args().output.resolve()
out.parent.mkdir(exist_ok=True)
excluded = {".git", "target", "build", "build_x64", "__pycache__", ".deps"}
with ZipFile(out, "w", ZIP_DEFLATED, compresslevel=6) as archive:
    for name in ["AGENTS.md", "HANDOFF.md", "GLOSSARY.md", "docs", "README.md", ".gitignore", "LICENSE-Moonlight.txt", "LICENSE-PulseLink.txt", "assets", "scripts", "installer", "components", ".agents/skills/low-resource-engineering", ".agents/skills/karpathy-guidelines"]:
        path = root / name
        if path.is_dir():
            files = []
            for directory, dirs, names in os.walk(path):
                dirs[:] = [d for d in dirs if d not in excluded]
                files.extend(Path(directory) / n for n in names)
        else:
            files = [path]
        for file in files:
            relative = file.relative_to(root)
            if file.is_file() and not excluded.intersection(relative.parts):
                archive.write(file, relative.as_posix())
print(out)
