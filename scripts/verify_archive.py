"""Fail closed on unsafe archive entries, missing notices or incomplete inventories."""

import hashlib
import json
from pathlib import Path, PurePosixPath
import sys
import tarfile


def verify(archive):
    with tarfile.open(archive) as tar:
        files = {}
        for member in tar:
            path = PurePosixPath(member.name)
            if path.is_absolute() or ".." in path.parts or not (member.isfile() or member.isdir()):
                raise ValueError(f"Unsafe archive member: {member.name}")
            if member.isfile():
                name = str(path)
                if name in files:
                    raise ValueError(f"Duplicate archive member: {name}")
                files[name] = tar.extractfile(member).read()
        for name in ["LICENSE", "README.md", "THIRD_PARTY.md", "THIRD_PARTY_NOTICES.md", "third-party/inventory.json"]:
            if name not in files:
                raise ValueError(f"Missing {name}")
        inventory = json.loads(files["third-party/inventory.json"])
        if not inventory["packages"] or not inventory["rustc"].startswith("rustc "):
            raise ValueError("Empty dependency inventory")
        actual = {name for name in files if name.startswith("third-party/")}
        if actual != set(inventory["files"]) | {"third-party/inventory.json"}:
            raise ValueError("Inventory does not cover every notice file")
        for name, digest in inventory["files"].items():
            if hashlib.sha256(files[name]).hexdigest() != digest:
                raise ValueError(f"Notice digest mismatch: {name}")
        for package in inventory["packages"]:
            if not package["notices"] or any(p not in inventory["files"] for p in package["notices"]):
                raise ValueError(f"Missing notices for {package['name']}")
        if "third-party/rust/COPYRIGHT-library.html" not in inventory["files"]:
            raise ValueError("Rust runtime notices missing")
    print(f"Verified notice inventory: {Path(archive).name} ({len(inventory['packages'])} crates)")


if __name__ == "__main__":
    for argument in sys.argv[1:]:
        verify(argument)
