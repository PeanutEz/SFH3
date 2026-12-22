"""Append a portable package to the compiled Windows launcher."""
import argparse
import hashlib
import json
from pathlib import Path
import struct


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("launcher", type=Path)
    parser.add_argument("package", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--runtime", type=Path, required=True)
    args = parser.parse_args()

    manifest = json.loads((args.package / "manifest-sha256.json").read_text(encoding="utf-8-sig"))
    files = [
        item for item in manifest
        if item["path"].replace("\\", "/").startswith("assets/")
        or item["path"] == "SFH3-Rust.exe"
        or item["path"].endswith(".cmd")
    ]
    files.sort(key=lambda item: item["path"])
    runtime = args.runtime.resolve()
    files.append({
        "path": "vcruntime140.dll",
        "bytes": runtime.stat().st_size,
        "sha256": hashlib.sha256(runtime.read_bytes()).hexdigest(),
    })
    digest = hashlib.sha256(json.dumps(files, sort_keys=True).encode()).hexdigest()
    launcher = args.launcher.read_bytes()
    stage = args.output.with_suffix(".building")
    with stage.open("wb") as output:
        output.write(launcher)
        for item in files:
            path = item["path"].encode()
            output.write(struct.pack("<Q", len(path)))
            output.write(path)
            output.write(struct.pack("<Q", item["bytes"]))
            checksum = hashlib.sha256()
            source_path = runtime if item["path"] == "vcruntime140.dll" else args.package / item["path"]
            with source_path.open("rb") as source:
                while chunk := source.read(1024 * 1024):
                    checksum.update(chunk)
                    output.write(chunk)
            if checksum.hexdigest().upper() != item["sha256"].upper():
                raise ValueError(f"Package file changed: {item['path']}")
        output.write(struct.pack("<QQ", 0, len(launcher)))
        output.write(digest.encode())
        output.write(b"SFH3PKG1")
    stage.replace(args.output)
    print(f"{args.output.resolve()} ({args.output.stat().st_size:,} bytes)")


if __name__ == "__main__":
    main()
