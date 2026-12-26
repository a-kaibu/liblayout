"""Stage, smoke-test and archive the native CLI and C SDK for one Rust host."""
import argparse
import hashlib
import json
import os
import platform
import shutil
import sys
import subprocess
import tempfile
from pathlib import Path
import zlib

from archive import pack
from licenses import ROOT, collect


def output(*cmd):
    return subprocess.check_output(cmd, cwd=ROOT, text=True).strip()


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def configure(target):
    rust = output("rustc", "-vV")
    if "host: " + target not in rust.splitlines():
        raise RuntimeError(f"Expected a native Rust toolchain for {target}")
    revision = output("git", "rev-parse", "HEAD")
    if os.getenv("GITHUB_SHA", revision) != revision:
        raise RuntimeError("Checkout does not match GITHUB_SHA")
    epoch = output("git", "show", "-s", "--format=%ct", revision)
    os.environ.update(SOURCE_DATE_EPOCH=epoch, ZERO_AR_DATE="1", CARGO_INCREMENTAL="0",
                      CARGO_PROFILE_RELEASE_STRIP="debuginfo", TZ="UTC")
    cargo_home = Path(os.getenv("CARGO_HOME", Path.home() / ".cargo")).resolve()
    flags = [f"--remap-path-prefix={ROOT}=/liblayout", f"--remap-path-prefix={cargo_home}=/cargo"]
    info = {"target": target, "revision": revision, "epoch": int(epoch),
            "rustc": rust, "cargo": output("cargo", "--version"),
            "python": platform.python_version(), "zlib": zlib.ZLIB_RUNTIME_VERSION,
            "runner": os.getenv("ImageOS"), "image_version": os.getenv("ImageVersion"),
            "cargo_lock_sha256": digest(ROOT / "Cargo.lock")}
    if target.endswith("-windows-msvc"):
        flags.extend(["-Clink-arg=/Brepro", "-Clink-arg=/PDBALTPATH:%_PDB%"])
        base = Path(os.environ["ProgramFiles(x86)"])
        vswhere = base / "Microsoft Visual Studio/Installer/vswhere.exe"
        vs = Path(output(vswhere, "-latest", "-products", "*", "-property", "installationPath"))
        info["msvc"] = (vs / "VC/Auxiliary/Build/Microsoft.VCToolsVersion.default.txt").read_text().strip()
        info["windows_sdk"] = sorted(p.name for p in (base / "Windows Kits/10/Include").glob("10.*"))
    else:
        info["cc"] = output("cc", "--version").splitlines()[0]
        if target.endswith("-apple-darwin"):
            os.environ["MACOSX_DEPLOYMENT_TARGET"] = "11.0"
            info["xcode"] = output("xcodebuild", "-version")
            info["sdk"] = output("xcrun", "--show-sdk-version")
        else:
            info["fontconfig"] = output("pkg-config", "--modversion", "fontconfig")
            info["libc"] = output("getconf", "GNU_LIBC_VERSION")
            info["ld"] = output("ld", "--version").splitlines()[0]
    os.environ["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join(flags)
    return info


def build_sdk(directory):
    os.environ["CARGO_TARGET_DIR"] = str(directory)
    subprocess.run(["cargo", "build", "--locked", "--release", "--lib", "--bin", "layout"], check=True)
    # Set the Mach-O install name at link time. Rewriting it afterwards
    # can leave a UUID derived from the original build directory.
    args = ["--print=native-static-libs"]
    if sys.platform == "darwin":
        args.append("-Clink-arg=-Wl,-install_name,@rpath/liblayout.dylib")
    result = subprocess.run([
        "cargo", "rustc", "--locked", "--release", "--lib", "--crate-type", "staticlib,cdylib",
        "--", *args,
    ], stderr=subprocess.PIPE, text=True)
    print(result.stderr, flush=True)
    result.check_returncode()
    for line in result.stderr.splitlines():
        if "native-static-libs:" in line:
            return line.split("native-static-libs:", 1)[1].strip()
    raise RuntimeError("rustc did not report static link dependencies")


def package(info, build, flags, destination):
    target = info["target"]
    windows = target.endswith("-windows-msvc")
    mac = target.endswith("-apple-darwin")
    cli = "layout.exe" if windows else "layout"
    version = subprocess.check_output([build / cli, "--version"], text=True).strip().split()[1]
    tag = os.getenv("GITHUB_REF_NAME", "")
    if os.getenv("GITHUB_REF_TYPE") == "tag" and tag != "v" + version:
        raise RuntimeError(f"Tag {tag} does not match the crate version v{version}")
    name = f"liblayout-{version}-{target}"
    with tempfile.TemporaryDirectory() as tmp:
        stage = Path(tmp) / name
        for folder in ["bin", "lib", "include"]:
            (stage / folder).mkdir(parents=True)
        for path in ("README.md", "LICENSE", "include/liblayout.h"):
            shutil.copyfile(ROOT / path, stage / path)
        shutil.copytree(ROOT / "examples", stage / "examples")
        shutil.copyfile(ROOT / "docs/sdk.md", stage / "SDK.md")
        shutil.copyfile(ROOT / "native/sdk.c", stage / "examples/sdk.c")
        (stage / "lib/native-static-libs.txt").write_bytes((flags + "\n").encode())
        (stage / "BUILD-INFO.json").write_bytes((json.dumps(info, indent=2, sort_keys=True) + "\n").encode())
        shutil.copy2(build / cli, stage / "bin" / cli)
        if windows:
            shutil.copy2(build / "liblayout.dll", stage / "bin/liblayout.dll")
            shutil.copy2(build / "liblayout.dll.lib", stage / "lib/liblayout.lib")
            shutil.copy2(build / "liblayout.lib", stage / "lib/liblayout_static.lib")
        else:
            shutil.copy2(build / "libliblayout.a", stage / "lib/liblayout.a")
            lib = "liblayout.dylib" if mac else "liblayout.so"
            dest = stage / "lib" / lib
            shutil.copy2(build / ("lib" + lib), dest)
            if mac:
                if output("otool", "-D", dest).splitlines()[-1].strip() != "@rpath/" + lib:
                    raise RuntimeError("Unexpected Mach-O install name")
                subprocess.run(["codesign", "--force", "--timestamp=none", "--identifier",
                                "liblayout", "--sign", "-", dest], check=True)
        collect(target, stage / "licenses", runtime_only=True)
        (stage / "REVISION").write_bytes((info["revision"] + "\n").encode("ascii"))
        return pack(stage, destination, info["epoch"], windows)


def smoke_test(archive):
    with tempfile.TemporaryDirectory() as tmp:
        shutil.unpack_archive(archive, tmp)
        root, = Path(tmp).iterdir()
        cli = "layout.exe" if os.name == "nt" else "layout"
        result = subprocess.check_output([
            root / "bin" / cli, "compile", "examples/grid.html", "--size", "960x540", "--fps", "25"
        ], cwd=root)
        if json.loads(result) != json.loads((ROOT / "tests/fixtures/scene.json").read_bytes()):
            raise RuntimeError("Packaged CLI produced an unexpected grid")
        subprocess.run(["cargo", "test", "--locked", "--release", "--test", "sdk",
                        "--", "--ignored", "--nocapture"], check=True,
                       env={**os.environ, "LAYOUT_SDK": str(root)})


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("target")
    parser.add_argument("--verify", action="store_true", help="compare a clean rebuild byte for byte")
    args = parser.parse_args()
    os.chdir(ROOT)
    info = configure(args.target)
    dest = ROOT / "dist/release"
    dest.mkdir(parents=True, exist_ok=True)
    directory = ROOT / "target/sdk"
    flags = build_sdk(directory)
    archive = package(info, directory / "release", flags, dest)
    # Cargo integration tests rebuild the CLI with dev-dependency features.
    # Test only after staging the production binaries in the archive.
    subprocess.run(["cargo", "test", "--locked", "--release", "--test", "abi"], check=True)
    smoke_test(archive)
    if args.verify:
        with tempfile.TemporaryDirectory(dir=ROOT / "target") as tmp:
            second = Path(tmp)
            flags = build_sdk(second)
            rebuilt = package(info, second / "release", flags, second)
            if digest(archive) != digest(rebuilt):
                for path, folder in [(archive, "first"), (rebuilt, "second")]:
                    shutil.unpack_archive(path, second / folder)
                original = second / "first"
                for path in original.rglob("*"):
                    if path.is_file() and digest(path) != digest(second / "second" / path.relative_to(original)):
                        print("Different file:", path.relative_to(original), flush=True)
                raise RuntimeError(f"Rebuild differs: {digest(archive)} != {digest(rebuilt)}")
            print("Clean rebuild matches the complete release archive")
    print(digest(archive), archive.name)


if __name__ == "__main__":
    main()
