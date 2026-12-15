"""Checked builds of the NFT proof tool and the optional NXP evaluation worker."""

import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import stat
import subprocess
import tempfile


ROOT = Path(__file__).resolve().parent
LOCK = "tokenomy.lock.json"
PIN = "6d500983d72b74082af505086a5a02d3abe07492ff8cd40513b4aedbaf87eebb"


def read_source(name):
    path = ROOT / name
    if (path.resolve(strict=True) != path or not path.is_relative_to(ROOT)
            or not stat.S_ISREG(path.lstat().st_mode)):
        raise ValueError(f"Invalid source path {name}")
    return path.read_bytes()


def checked_sources():
    raw = read_source(LOCK)
    if sha256(raw).hexdigest() != PIN:
        raise ValueError("Unexpected Tokenomy source manifest")
    lock = json.loads(raw)
    files = {}
    for name, digest in lock["files"].items():
        contents = read_source(name)
        if sha256(contents).hexdigest() != digest:
            raise ValueError(f"Tokenomy source mismatch in {name}")
        files[name] = contents
    return files


def build_worker(stage, repo, output):
    # The upstream recipe verifies a clean SDK checkout at its pinned revision.
    output.mkdir(mode=0o700)
    env = os.environ
    source = stage / "device/nxp"
    sdk = output / "sdk"
    subprocess.run(["bash", source / "build-sdk.sh", repo, sdk], check=True)
    subprocess.run([env["IPI_NXP_CMAKE"], "--build", sdk / "build", "--target",
                    "ex_common", "--parallel", "2"], check=True)
    subprocess.run(["bash", source / "test-raw-signer.sh", sdk, output / "test"], check=True)
    subprocess.run(["bash", source / "build-session-worker.sh", sdk, output / "worker"], check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    choices = parser.add_mutually_exclusive_group(required=True)
    choices.add_argument("--check", action="store_true")
    choices.add_argument("--proof", type=Path, metavar="OUTPUT")
    choices.add_argument("--worker", type=Path, nargs=2, metavar=("NXMW_REPO", "NEW_DIRECTORY"))
    args = parser.parse_args()
    files = checked_sources()
    if args.check:
        return
    # Compile a closed set of checked bytes. Extra Go files and workspace
    # replacements in a neighboring checkout cannot enter the station binary.
    with tempfile.TemporaryDirectory(prefix="ipi-nft-ntag-") as directory:
        stage = Path(directory)
        if args.proof:
            for name in ("go.mod", "go.sum", "cmd/ntag-proof/main.go"):
                files[name] = read_source(name)
        for name, contents in files.items():
            dest = stage / name
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(contents)
        if args.worker:
            build_worker(stage, *args.worker)
        else:
            subprocess.run(["go", "build", "-mod=readonly", "-buildvcs=false", "-trimpath",
                            "-ldflags=-s -w", "-o", args.proof.absolute(), "./cmd/ntag-proof"],
                           env=dict(os.environ, CGO_ENABLED="0", GOWORK="off", GOFLAGS=""),
                           cwd=stage, check=True)


if __name__ == "__main__":
    try:
        main()
    except (OSError, KeyError, ValueError, subprocess.CalledProcessError) as error:
        raise SystemExit(str(error)) from None
