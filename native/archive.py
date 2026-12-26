"""Deterministic SDK archives without filesystem timestamps or ownership."""
import gzip
import tarfile
import time
import zipfile


def pack(stage, output, epoch, windows):
    archive = output / (stage.name + (".zip" if windows else ".tar.gz"))
    files = sorted(p for p in stage.rglob("*") if p.is_file())
    if windows:
        with zipfile.ZipFile(archive, "w") as dest:
            for path in files:
                entry = zipfile.ZipInfo(path.relative_to(stage.parent).as_posix(), time.gmtime(epoch)[:6])
                entry.create_system = 3
                entry.external_attr = 0o100644 << 16
                dest.writestr(entry, path.read_bytes(), compress_type=zipfile.ZIP_DEFLATED)
    else:
        with archive.open("wb") as raw, gzip.GzipFile(filename="", mode="wb", fileobj=raw, mtime=0) as gz:
            with tarfile.open(fileobj=gz, mode="w") as dest:
                for path in files:
                    entry = tarfile.TarInfo(path.relative_to(stage.parent).as_posix())
                    entry.size = path.stat().st_size
                    entry.mode = 0o755 if path.parent == stage / "bin" else 0o644
                    entry.mtime = epoch
                    with path.open("rb") as src:
                        dest.addfile(entry, src)
    return archive
