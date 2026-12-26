"""Collect Cargo notices for a particular platform, including Git dependencies."""
import json
import shutil
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def collect(target, out, *, runtime_only=False):
    packages = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", target],
        cwd=ROOT,
    ))["packages"]
    if runtime_only:
        tree = subprocess.check_output([
            "cargo", "tree", "--locked", "--target", target, "--edges", "normal",
            "--prefix", "none", "--format", "{p}",
        ], cwd=ROOT, encoding="utf-8")
        deps = {tuple(row.split()[:2]) for row in tree.splitlines()}
        packages = [p for p in packages if (p["name"], "v" + p["version"]) in deps]
    out.mkdir(parents=True, exist_ok=True)
    with (out / "cargo.tsv").open("w", encoding="utf-8") as report:
        print("name", "version", "declared license", "bundled notices", sep="\t", file=report)
        for package in packages:
            folder = Path(package["manifest_path"]).parent
            if folder == ROOT:
                continue
            name = package["name"]
            ident = name + "-" + package["version"]
            dest = out / "cargo" / ident
            notices = sorted(f for f in folder.iterdir() if f.is_file() and
                             f.name.upper().startswith(("LICENSE", "COPYING", "NOTICE", "UNLICENSE")))
            if not notices:
                extra = ROOT / "native/notices" / (ident + ".txt")
                # The macOS crates omit the workspace notice from their crate archives.
                # All three source revisions share madsmtm/objc2 LICENSE.md blob 540ae4c8.
                if ident in {"objc2-0.6.5", "objc2-encode-4.1.0", "objc2-foundation-0.3.2",
                             "objc2-core-text-0.3.2", "objc2-core-foundation-0.3.2"}:
                    extra = ROOT / "native/notices/objc2-LICENSE.md"
                if extra.is_file():
                    notices.append(extra)
            if not notices and runtime_only:
                raise RuntimeError(f"Missing bundled license notice for {ident}")
            dest.mkdir(parents=True, exist_ok=True)
            for notice in notices:
                shutil.copyfile(notice, dest / notice.name)
            print(name, package["version"], package["license"] or package["license_file"],
                  ", ".join(f.name for f in notices), sep="\t", file=report)


if __name__ == "__main__":
    collect("x86_64-pc-windows-msvc", ROOT / "dist/licenses")
