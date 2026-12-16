"""Collect original notices for the entire locked Cargo graph and Rust runtime."""

import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys


def command(*args):
    return subprocess.check_output(args, text=True).strip()


def generate(stage):
    metadata = json.loads(command("cargo", "metadata", "--locked", "--format-version", "1"))
    overrides = json.loads((Path(__file__).parent / "notice-overrides.json").read_text(encoding="utf-8"))
    root = metadata["resolve"]["root"]
    inventory = {"rustc": command("rustc", "--version"), "packages": [], "files": {}}

    def copy(source, relative):
        destination = stage / relative
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, destination)
        inventory["files"][relative] = hashlib.sha256(destination.read_bytes()).hexdigest()

    lines = [
        "# Third-party notices", "",
        "Original license and notice texts are preserved in `third-party/`.",
        "This inventory covers every locked target and build dependency; inclusion",
        "does not mean a package is linked into this particular executable.", "",
    ]
    for package in sorted(metadata["packages"], key=lambda p: (p["name"], p["version"])):
        if package["id"] == root:
            continue
        directory = Path(package["manifest_path"]).parent
        notices = {
            p for p in directory.rglob("*")
            if p.is_file() and p.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "COPYRIGHT", "NOTICE"))
        }
        if package.get("license_file"):
            notices.add(directory / package["license_file"])
        override = overrides.get(f"{package['name']}@{package['version']}")
        if not notices and override:
            vcs = json.loads((directory / ".cargo_vcs_info.json").read_text(encoding="utf-8"))
            if (package["repository"] != override["repository"] or package["license"] != override["license"]
                    or vcs["git"]["sha1"] != override["revision"]):
                raise RuntimeError(f"Stale notice override for {package['name']} {package['version']}")
            if "crate_file" in override:
                notices.add(directory / override["crate_file"])
        if not notices:
            if not override:
                raise RuntimeError(f"No license texts for {package['name']} {package['version']}")
        prefix = f"third-party/crates/{package['name']}-{package['version']}"
        record = {
            "name": package["name"], "version": package["version"],
            "license": package["license"], "repository": package["repository"], "notices": [],
        }
        for source in sorted(notices):
            relative = f"{prefix}/{source.relative_to(directory).as_posix()}"
            copy(source, relative)
            record["notices"].append(relative)
        if not notices:
            source = Path(__file__).parent / override["file"]
            relative = f"{prefix}/LICENSE.upstream"
            copy(source, relative)
            record["notices"].append(relative)
        if override:
            record["notice_source"] = override["source"]
        inventory["packages"].append(record)
        lines += [f"## {record['name']} {record['version']}", "", f"License: {record['license']}", ""]
        lines += [f"- [{p.rsplit('/', 1)[-1]}]({p})" for p in record["notices"]]
        lines.append("")

    rust_docs = Path(command("rustc", "--print", "sysroot")) / "share/doc/rust"
    copy(rust_docs / "COPYRIGHT-library.html", "third-party/rust/COPYRIGHT-library.html")
    # Preserve the toolchain's license texts alongside its generated copyright
    # inventory. This is intentionally conservative about target-specific code.
    for source in sorted((rust_docs / "licenses").glob("*.txt")):
        copy(source, f"third-party/rust/licenses/{source.name}")
    if not any(p.startswith("third-party/rust/licenses/") for p in inventory["files"]):
        raise RuntimeError("Rust license texts unavailable; install the rust-docs component")
    lines += ["## Rust standard library", "", inventory["rustc"], "",
              "See [the toolchain copyright inventory](third-party/rust/COPYRIGHT-library.html)",
              "and the accompanying `third-party/rust/licenses/` directory.", ""]
    (stage / "THIRD_PARTY_NOTICES.md").write_text("\n".join(lines), encoding="utf-8")
    (stage / "third-party/inventory.json").write_text(
        json.dumps(inventory, indent=2, sort_keys=True) + "\n", encoding="utf-8"
    )
    print(f"Collected notices for {len(inventory['packages'])} crates and {inventory['rustc']}")


if __name__ == "__main__":
    generate(Path(sys.argv[1]))
