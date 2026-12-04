#!/usr/bin/env python3
"""Fetch the pinned staff-curated BindingDB snapshot, then import the relevant subset."""

from __future__ import annotations

import argparse
import shutil
import subprocess
import sys
import urllib.request
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RELEASE = "202612"
CACHE = ROOT / "data/cache/bindingdb" / RELEASE
ZIP_PATH = CACHE / f"BindingDB_BindingDB_Articles_{RELEASE}_tsv.zip"
TSV_PATH = CACHE / "BindingDB_BindingDB_Articles.tsv"
URL = f"https://bindingdb.org/rwd/bind/downloads/BindingDB_BindingDB_Articles_{RELEASE}_tsv.zip"


def download() -> None:
    CACHE.mkdir(parents=True, exist_ok=True)
    request = urllib.request.Request(URL, headers={"User-Agent": "openPharma data importer"})
    with urllib.request.urlopen(request, timeout=60) as response, ZIP_PATH.open("wb") as output:
        shutil.copyfileobj(response, output)


def extract() -> None:
    expected = f"BindingDB_BindingDB_Articles.tsv"
    with zipfile.ZipFile(ZIP_PATH) as archive:
        candidates = [item for item in archive.infolist() if Path(item.filename).name == expected]
        if len(candidates) != 1 or candidates[0].file_size > 1_000_000_000:
            raise ValueError("Unexpected BindingDB archive contents; refusing extraction")
        with archive.open(candidates[0]) as source, TSV_PATH.open("wb") as output:
            shutil.copyfileobj(source, output)
    (CACHE / "ATTRIBUTION.txt").write_text(
        "BindingDB staff-curated data, snapshot 202612, downloaded 2026-11-29.\n"
        "Source: https://bindingdb.org/rwd/bind/chemsearch/marvin/Download.jsp\n"
        "License: CC BY 4.0. Attribute BindingDB and identify changes.\n"
        "Only rows marked 'Curated from the literature by BindingDB' are imported.\n",
        encoding="utf-8",
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--database", type=Path, default=ROOT / "data/openpharma.sqlite")
    parser.add_argument("--snapshot", type=Path, default=TSV_PATH)
    parser.add_argument("--rejections", type=Path, default=ROOT / "data/cache/bindingdb/202612/rejections.json")
    parser.add_argument("--refresh-snapshot", action="store_true")
    args = parser.parse_args()
    snapshot = args.snapshot
    if snapshot == TSV_PATH:
        if args.refresh_snapshot or not ZIP_PATH.exists():
            download()
        if args.refresh_snapshot or not TSV_PATH.exists():
            extract()
    if not snapshot.is_file():
        raise FileNotFoundError(f"BindingDB TSV not found: {snapshot}")
    command = [
        "cargo", "run", "--manifest-path", str(ROOT / "crates/openpharma-core/Cargo.toml"),
        "--bin", "import-bindingdb", "--", "--snapshot", str(snapshot),
        "--release", RELEASE, "--database", str(args.database), "--rejections", str(args.rejections),
    ]
    subprocess.run(command, cwd=ROOT, check=True)
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, ValueError, zipfile.BadZipFile, subprocess.CalledProcessError) as error:
        print(error, file=sys.stderr)
        raise SystemExit(getattr(error, "returncode", 1) or 1)
