#!/usr/bin/env python3
"""Build and check every Rust example; --smoke also requires a running server."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parent


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--smoke", action="store_true")
    parser.add_argument("--no-build", action="store_true")
    parser.add_argument("examples", nargs="*", help="Optional example directory names")
    args = parser.parse_args()
    manifest = str(ROOT / "Cargo.toml")
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--manifest-path", manifest, "--no-deps", "--format-version", "1", "--locked"],
        text=True,
    ))
    examples = {}
    for package in metadata["packages"]:
        for target in package["targets"]:
            if "bin" in target["kind"]:
                examples[Path(package["manifest_path"]).parent.name] = target["name"]
    unknown = set(args.examples) - examples.keys()
    if unknown:
        parser.error(f"unknown examples: {', '.join(sorted(unknown))}")
    if not args.no_build:
        subprocess.run(["cargo", "build", "--manifest-path", manifest, "--workspace", "--bins", "--locked"], check=True)
    failures = []
    for name in sorted(args.examples or examples):
        print(f"Checking {name}", flush=True)
        if name == "quickstart":
            if not args.smoke:
                print("  KYC compiled; its behavioral test runs with --smoke", flush=True)
                continue
            command = ["cargo", "test", "--manifest-path", manifest, "-p", examples[name], "--locked", "--", "--ignored", "--nocapture"]
        else:
            suffix = ".exe" if os.name == "nt" else ""
            binary = Path(metadata["target_directory"]) / "debug" / (examples[name] + suffix)
            command = [str(binary), "--smoke" if args.smoke else "--check"]
        try:
            subprocess.run(command, check=True, timeout=180)
        except (subprocess.CalledProcessError, subprocess.TimeoutExpired) as error:
            print(f"FAIL {name}: {error}", flush=True)
            failures.append(name)
    if failures:
        print(f"Failed: {', '.join(failures)}", file=sys.stderr)
        return 1
    print(f"Passed {len(args.examples or examples)} examples", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
