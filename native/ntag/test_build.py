"""Check source selection without a compiler, SDK or device."""

from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest


class BuildTests(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.root = Path(d.name) / "ntag"
        shutil.copytree(Path(__file__).resolve().parent, self.root,
                        ignore=shutil.ignore_patterns("dist", "__pycache__"))
        self.tool = [sys.executable, "-I", "-S", str(self.root / "build.py")]
        subprocess.run([*self.tool, "--check"], check=True)

    def rejected(self):
        output = self.root / "proof-tool"
        result = subprocess.run([*self.tool, "--proof", str(output)], capture_output=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse(output.exists())
        return result.stderr

    def test_substituted_signer_or_proof(self):
        for name in ("device/nxp/raw-signer.c", "proof/verify.go", "device/nxpclient/client.go"):
            source = self.root / name
            original = source.read_bytes()
            source.write_bytes(original + b"\n")
            self.assertIn(b"Tokenomy source mismatch", self.rejected())
            source.write_bytes(original)

    def test_missing_and_linked_signer(self):
        source = self.root / "device/nxp/session-worker.c"
        moved = source.rename(self.root / "moved")
        self.assertIn(b"session-worker.c", self.rejected())
        source.symlink_to(moved)
        self.assertIn(b"Invalid source path", self.rejected())

    def test_replaced_manifest(self):
        (self.root / "tokenomy.lock.json").write_text("{}")
        self.assertIn(b"Unexpected Tokenomy source manifest", self.rejected())


if __name__ == "__main__":
    unittest.main()
