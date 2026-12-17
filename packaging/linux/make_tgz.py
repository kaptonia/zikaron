"""Write a .tar.gz of files under one top folder, the same bytes on every machine.

Usage: make_tgz.py <output .tar.gz> <top folder> <mode>:<name>=<file> ...

Every member is owned by root:root (uid and gid 0) with one modification time (SOURCE_DATE_EPOCH, else 0), in
the order given; the gzip header carries no file name and the same time, so the archive's SHA-256 can be pinned.
"""

import gzip
import io
import os
import sys
import tarfile

MTIME = int(os.environ.get("SOURCE_DATE_EPOCH", "0"))


def info(name, mode, kind, size=0):
    i = tarfile.TarInfo(name)
    i.uid = i.gid = 0
    i.uname = i.gname = "root"
    i.mtime = MTIME
    i.mode = mode
    if kind == "dir":
        i.type = tarfile.DIRTYPE
    else:
        i.size = size
    return i


def main():
    if len(sys.argv) < 4:
        sys.exit(__doc__)
    out, top, specs = sys.argv[1], sys.argv[2].strip("/"), sys.argv[3:]
    raw = io.BytesIO()
    with tarfile.open(fileobj=raw, mode="w", format=tarfile.GNU_FORMAT) as tar:
        tar.addfile(info(top + "/", 0o755, "dir"))
        for spec in specs:
            mode, rest = spec.split(":", 1)
            name, path = rest.split("=", 1)
            with open(path, "rb") as f:
                data = f.read()
            tar.addfile(info(top + "/" + name, int(mode, 8), "file", len(data)), io.BytesIO(data))
    with open(out, "wb") as f:
        with gzip.GzipFile(filename="", mode="wb", fileobj=f, mtime=MTIME, compresslevel=9) as gz:
            gz.write(raw.getvalue())


if __name__ == "__main__":
    main()
