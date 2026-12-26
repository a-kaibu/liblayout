"""Collect declared Cargo licenses and bundled notices for local review."""
import json
import shutil
import subprocess
from pathlib import Path

root = Path(__file__).resolve().parents[1]
packages = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", "x86_64-pc-windows-msvc"],
    cwd=root,
))["packages"]
out = root / "dist/licenses/cargo"
out.mkdir(parents=True, exist_ok=True)
with (out.parent / "cargo.tsv").open("w", encoding="utf-8") as f:
    f.write("name\tversion\tdeclared license\tbundled notices\n")
    for p in packages:
        folder = Path(p["manifest_path"]).parent
        if folder == root:
            continue
        notices = []
        for file in folder.iterdir():
            if file.is_file() and file.name.upper().startswith(("LICENSE", "COPYING", "NOTICE", "UNLICENSE")):
                dest = out / (p["name"] + "-" + p["version"])
                dest.mkdir(exist_ok=True)
                shutil.copyfile(file, dest / file.name)
                notices.append(file.name)
        extra = root / "native/notices" / (p["name"] + "-" + p["version"] + ".txt")
        if extra.is_file() and "LICENSE" not in notices:
            dest = out / extra.stem
            dest.mkdir(exist_ok=True)
            shutil.copyfile(extra, dest / "LICENSE")
            notices.append("LICENSE")
        print(p["name"], p["version"], p["license"] or p["license_file"], ", ".join(sorted(notices)), sep="\t", file=f)
print(f"{len(packages)-1} dependencies inventoried")
