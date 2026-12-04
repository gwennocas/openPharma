#!/usr/bin/env python3
"""Fetch/reuse the pinned ChEMBL 37 subset, then import it into the local database."""

from __future__ import annotations

import argparse
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_SNAPSHOT = ROOT / "data/cache/chembl/37/openpharma_subset.json"
DEFAULT_DATABASE = ROOT / "data/openpharma.sqlite"
DEFAULT_REJECTIONS = ROOT / "data/cache/chembl/37/rejections.csv"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--database", type=Path, default=DEFAULT_DATABASE)
    parser.add_argument("--snapshot", type=Path, default=DEFAULT_SNAPSHOT)
    parser.add_argument("--rejections", type=Path, default=DEFAULT_REJECTIONS)
    parser.add_argument("--refresh-snapshot", action="store_true")
    args = parser.parse_args()

    fetcher = [sys.executable, str(ROOT / "tools/fetch_chembl_snapshot.py"), "--snapshot", str(args.snapshot)]
    if args.refresh_snapshot:
        fetcher.append("--refresh")
    subprocess.run(fetcher, cwd=ROOT, check=True)

    importer = [
        "cargo", "run", "--manifest-path", str(ROOT / "crates/openpharma-core/Cargo.toml"),
        "--bin", "import-chembl", "--", "--snapshot", str(args.snapshot),
        "--database", str(args.database), "--rejections", str(args.rejections),
    ]
    subprocess.run(importer, cwd=ROOT, check=True)
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except subprocess.CalledProcessError as error:
        raise SystemExit(error.returncode)
