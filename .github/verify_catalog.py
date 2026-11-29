"""Verify that the signed catalog describes the files in this checkout."""

import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def verify_files(entries, directory):
    expected = {path.relative_to(ROOT).as_posix() for path in (ROOT / directory).glob("*.lua")}
    indexed = {entry["file"] for entry in entries}
    if len(entries) != len(indexed) or expected != indexed:
        raise ValueError(f"{directory}: duplicate or mismatched paths. Missing: {sorted(expected - indexed)}. Extra: {sorted(indexed - expected)}")

    for entry in entries:
        digest = hashlib.sha256((ROOT / entry["file"]).read_bytes()).hexdigest()
        if digest != entry["sha256"]:
            raise ValueError(f"{entry['file']}: checksum differs from index.json")


def main():
    index = json.loads((ROOT / "index.json").read_text())
    if index["name"] != "manga-dokoro":
        raise ValueError("Incorrect repository name in index.json")
    verify_files(index["sources"], "sources")
    verify_files(index["libs"], "lib")

    source_ids = {source["id"] for source in index["sources"]}
    if len(source_ids) != len(index["sources"]):
        raise ValueError("Duplicate source IDs in index.json")

    library_paths = {library["file"] for library in index["libs"]}
    for source in index["sources"]:
        unknown = set(source["libs"]) - library_paths
        if unknown:
            raise ValueError(f"{source['id']}: unindexed libraries {sorted(unknown)}")
    print(f"Verified {len(source_ids)} sources and {len(library_paths)} shared libraries.")


if __name__ == "__main__":
    main()
