#!/usr/bin/env python3
"""Name, checksum and sign Lantern Music's Windows release files.

Bluetwinklez/lantern-music publishes one Windows x64 build. Two readers
take it:

* Lantern installs `lantern-music-<version>-windows-x64.msi` and checks it
  against `SHA256SUMS.txt` (sha256sum format) and its signed catalog.
* The app's own updater (fastframe-update) reads `checksums.txt`, checks
  `checksums.txt.sig` (a raw 64-byte Ed25519 signature over checksums.txt)
  with the key in assets/update-public-key.hex, and downloads
  `lantern-music-v<version>-x86_64-pc-windows-msvc.msi` or `.zip`.

The signing key comes from the environment variable LANTERN_MUSIC_UPDATE_SIGNING_KEY
as the hex of its 32-byte seed; it is never written to disk.
"""

import argparse
import hashlib
import os
from pathlib import Path
import re
import shutil
import sys

TARGET = "x86_64-pc-windows-msvc"


def sha256(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def manifest(paths):
    return "".join(f"{sha256(path)}  {path.name}\n" for path in sorted(paths, key=lambda p: p.name))


def prepare(directory, version):
    if not re.fullmatch(r"\d+\.\d+\.\d+", version):
        raise ValueError(f"Lantern needs a three-part version, not {version!r}")
    tag = f"v{version}"
    msi = directory / f"lantern-music-{tag}-{TARGET}.msi"
    archive = directory / f"lantern-music-{tag}-{TARGET}.zip"
    for path in (msi, archive):
        if not path.is_file():
            raise ValueError(f"Missing {path.name}")
    lantern = directory / f"lantern-music-{version}-windows-x64.msi"
    shutil.copyfile(msi, lantern)

    (directory / "checksums.txt").write_bytes(manifest([msi, archive]).encode())
    (directory / "SHA256SUMS.txt").write_bytes(manifest([lantern, msi, archive]).encode())


def sign(directory, public_key):
    from cryptography.hazmat.primitives.asymmetric.ed25519 import (
        Ed25519PrivateKey,
        Ed25519PublicKey,
    )

    seed = os.environ.get("LANTERN_MUSIC_UPDATE_SIGNING_KEY", "").strip()
    if not seed:
        raise ValueError("LANTERN_MUSIC_UPDATE_SIGNING_KEY is not set")
    key = Ed25519PrivateKey.from_private_bytes(bytes.fromhex(seed))
    checksums = (directory / "checksums.txt").read_bytes()
    signature = key.sign(checksums)
    expected = bytes.fromhex(public_key.read_text().strip())
    # Refuse to publish a signature the shipped key would not accept.
    Ed25519PublicKey.from_public_bytes(expected).verify(signature, checksums)
    (directory / "checksums.txt.sig").write_bytes(signature)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("version")
    parser.add_argument("--public-key", type=Path, default=Path("assets/update-public-key.hex"))
    parser.add_argument("--no-sign", action="store_true", help="checksums only (dry runs without the key)")
    args = parser.parse_args()
    try:
        prepare(args.directory, args.version)
        if not args.no_sign:
            sign(args.directory, args.public_key)
    except ValueError as error:
        print(f"error: {error}", file=sys.stderr)
        sys.exit(1)
