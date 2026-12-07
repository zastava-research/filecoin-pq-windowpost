"""Install an optional, pinned public source archive under vendor/."""
import argparse
import hashlib
import os
from pathlib import Path
import stat
import tarfile
import tempfile

ROOT = Path(__file__).resolve().parent
BINIUS_TREE = "f47430ca13e6c7dcb29b7949f08a48020c101b3b"


def git_object(kind, data):
    return hashlib.sha1(kind + b" " + str(len(data)).encode() + b"\0" + data).digest()


def source_tree(directory):
    entries = []
    for path in directory.iterdir():
        mode = path.lstat().st_mode
        name = os.fsencode(path.name)
        if stat.S_ISLNK(mode):
            gitmode, oid = b"120000", git_object(b"blob", os.fsencode(os.readlink(path)))
        elif stat.S_ISREG(mode):
            gitmode = b"100755" if mode & 0o111 else b"100644"
            oid = git_object(b"blob", path.read_bytes())
        elif stat.S_ISDIR(mode):
            gitmode, oid = b"40000", source_tree(path)
        else:
            raise ValueError(f"unsupported source entry {path}")
        order = name + (b"/" if gitmode == b"40000" else b"")
        entries.append((order, gitmode + b" " + name + b"\0" + oid))
    return git_object(b"tree", b"".join(payload for _, payload in sorted(entries)))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    args = parser.parse_args()
    vendor = ROOT / "vendor"
    vendor.mkdir(exist_ok=True)
    dest = vendor / "binius64"
    if dest.exists():
        parser.error(f"{dest} already exists")
    with tempfile.TemporaryDirectory(dir=vendor) as tmp:
        with tarfile.open(args.archive) as source:
            source.extractall(tmp,filter="data")
        tree, = Path(tmp).iterdir()
        if not tree.is_dir() or tree.is_symlink():
            raise ValueError("expected one source directory")
        if source_tree(tree).hex() != BINIUS_TREE:
            raise ValueError("unexpected Binius64 source tree")
        tree.rename(dest)
    print(f"Installed the verified source at {dest.name}.")


if __name__ == "__main__":
    main()
