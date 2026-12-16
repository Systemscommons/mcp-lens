"""Regression checks for release license collection and tamper rejection."""

import hashlib
import io
import json
from pathlib import Path
import tarfile
import tempfile
import unittest
from unittest.mock import patch

from scripts import notices, verify_archive


class ReleaseTools(unittest.TestCase):
    def files(self):
        license_path = "third-party/crates/example-1/LICENSE"
        runtime_path = "third-party/rust/COPYRIGHT-library.html"
        texts = {license_path: b"upstream copyright and permission", runtime_path: b"runtime notices"}
        inventory = {
            "rustc": "rustc test", "packages": [{"name": "example", "notices": [license_path]}],
            "files": {p: hashlib.sha256(v).hexdigest() for p, v in texts.items()},
        }
        return {**texts, "LICENSE": b"Apache", "README.md": b"Usage",
                "THIRD_PARTY.md": b"License policy", "THIRD_PARTY_NOTICES.md": b"Index",
                "third-party/inventory.json": json.dumps(inventory).encode()}

    def archive(self, files, extra=None):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        archive = Path(temporary.name) / "test.tar.gz"
        with tarfile.open(archive, "w:gz") as tar:
            for name, content in files.items():
                member = tarfile.TarInfo(name)
                member.size = len(content)
                tar.addfile(member, io.BytesIO(content))
            if extra:
                tar.addfile(extra)
        return archive

    def test_complete_inventory_passes(self):
        verify_archive.verify(self.archive(self.files()))

    def test_modified_or_missing_license_fails(self):
        for content in [None, b"tampered"]:
            files = self.files()
            if content is None:
                del files["third-party/crates/example-1/LICENSE"]
            else:
                files["third-party/crates/example-1/LICENSE"] = content
            with self.assertRaises((ValueError, KeyError)):
                verify_archive.verify(self.archive(files))

    def test_untracked_notice_fails(self):
        files = self.files()
        files["third-party/untracked.txt"] = b"missing from inventory"
        with self.assertRaises(ValueError):
            verify_archive.verify(self.archive(files))

    def test_unsafe_members_fail(self):
        for name in ["../escape", "/absolute"]:
            with self.assertRaises(ValueError):
                verify_archive.verify(self.archive(self.files(), tarfile.TarInfo(name)))
        link = tarfile.TarInfo("link")
        link.type = tarfile.SYMTYPE
        link.linkname = "outside"
        with self.assertRaises(ValueError):
            verify_archive.verify(self.archive(self.files(), link))

    def test_dependency_without_notice_blocks_packaging(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            metadata = {
                "resolve": {"root": "root"},
                "packages": [{"id": "dep", "name": "dep", "version": "1",
                              "manifest_path": str(directory / "Cargo.toml")}],
            }
            with patch.object(notices, "command", side_effect=[json.dumps(metadata), "rustc test"]):
                with self.assertRaisesRegex(RuntimeError, "No license texts"):
                    notices.generate(directory / "stage")

    def test_notice_override_rejects_an_unexpected_upstream_revision(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            (directory / ".cargo_vcs_info.json").write_text(json.dumps({"git": {"sha1": "wrong"}}))
            metadata = {
                "resolve": {"root": "root"},
                "packages": [{"id": "dep", "name": "jsonschema-graph", "version": "0.66.1",
                              "manifest_path": str(directory / "Cargo.toml"), "license": "MIT",
                              "repository": "https://github.com/Stranger6667/jsonschema"}],
            }
            with patch.object(notices, "command", side_effect=[json.dumps(metadata), "rustc test"]):
                with self.assertRaisesRegex(RuntimeError, "Stale notice override"):
                    notices.generate(directory / "stage")


if __name__ == "__main__":
    unittest.main()
