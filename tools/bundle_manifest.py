#!/usr/bin/env python3
"""Create or verify SHA-256 manifest for a prototype distribution directory."""
import argparse
import hashlib
import json
from pathlib import Path

def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()

def inventory(root):
    return {
        path.relative_to(root).as_posix(): digest(path)
        for path in sorted(root.rglob("*"))
        if path.is_file() and path != root / "manifest.json"
    }

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--verify", action="store_true")
    args = parser.parse_args()
    root = args.directory.resolve(strict=True)
    if not root.is_dir():
        parser.error("directory required")
    manifest = root / "manifest.json"
    actual = inventory(root)
    if args.verify:
        expected = json.loads(manifest.read_text(encoding="utf-8"))
        if expected != actual:
            raise SystemExit("manifest mismatch")
        print("Manifest verified")
    else:
        manifest.write_text(json.dumps(actual, indent=2) + "\n", encoding="utf-8")

if __name__ == "__main__":
    main()
