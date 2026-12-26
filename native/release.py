"""Stage, smoke-test and archive the native CLI and C SDK for one Rust host."""
import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from licenses import ROOT, collect


def package(target):
    host = subprocess.check_output(["rustc", "-vV"], text=True).splitlines()
    if "host: " + target not in host:
        raise RuntimeError(f"Expected a native Rust toolchain for {target}")
    build = ROOT / "target/release"
    windows = target.endswith("-windows-msvc")
    mac = target.endswith("-apple-darwin")
    cli = "layout.exe" if windows else "layout"
    version = subprocess.check_output([build / cli, "--version"], text=True).strip().split()[1]
    tag = os.getenv("GITHUB_REF_NAME", "")
    if os.getenv("GITHUB_REF_TYPE") == "tag" and tag != "v" + version:
        raise RuntimeError(f"Tag {tag} does not match the crate version v{version}")
    name = f"liblayout-{version}-{target}"
    output = ROOT / "dist/release"
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        stage = Path(tmp) / name
        for folder in ["bin", "lib", "include"]:
            (stage / folder).mkdir(parents=True)
        for path in ("README.md", "LICENSE", "include/liblayout.h"):
            shutil.copyfile(ROOT / path, stage / path)
        shutil.copytree(ROOT / "examples", stage / "examples")
        shutil.copy2(build / cli, stage / "bin" / cli)
        if windows:
            shutil.copy2(build / "liblayout.dll", stage / "bin/liblayout.dll")
            shutil.copy2(build / "liblayout.dll.lib", stage / "lib/liblayout.lib")
        else:
            lib = "liblayout.dylib" if mac else "liblayout.so"
            dest = stage / "lib" / lib
            shutil.copy2(build / ("lib" + lib), dest)
            if mac:
                subprocess.run(["install_name_tool", "-id", "@rpath/" + lib, dest], check=True)
                subprocess.run(["codesign", "--force", "--sign", "-", dest], check=True)
        collect(target, stage / "licenses", runtime_only=True)
        (stage / "REVISION").write_text(os.environ["GITHUB_SHA"] + "\n", encoding="ascii")
        archive = shutil.make_archive(str(output / name), "zip" if windows else "gztar", tmp, name)
        # Run the shipped executable away from the repository and Cargo output.
        unpacked = Path(tmp) / "unpacked"
        shutil.unpack_archive(archive, unpacked)
        root = unpacked / name
        result = subprocess.check_output([
            root / "bin" / cli, "compile", "examples/grid.html", "--size", "960x540", "--fps", "25"
        ], cwd=root)
        if json.loads(result) != json.loads((ROOT / "tests/fixtures/scene.json").read_bytes()):
            raise RuntimeError("Packaged CLI produced an unexpected grid")
        print(archive)


if __name__ == "__main__":
    package(sys.argv[1])
