"""Generate the in-app software dependency license inventory from locked dependency graphs."""
from __future__ import annotations
import json
import shutil
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
APP = ROOT / "app"


def npm_dependencies() -> list[dict]:
    pnpm = shutil.which("pnpm")
    if not pnpm:
        raise RuntimeError("pnpm was not found on PATH")
    result = subprocess.run(f'"{pnpm}" licenses list --prod --json', cwd=APP, check=True,
                            capture_output=True, text=True, shell=True)
    grouped = json.loads(result.stdout)
    dependencies = []
    for license_name, packages in grouped.items():
        for package in packages:
            versions = package.get("versions", [])
            for version in versions:
                dependencies.append({"ecosystem": "JavaScript", "name": package["name"], "version": version,
                                     "license": package.get("license", license_name), "homepage": package.get("homepage")})
    return dependencies


def rust_dependencies() -> list[dict]:
    cargo = shutil.which("cargo")
    if not cargo:
        raise RuntimeError("cargo was not found on PATH")
    result = subprocess.run([cargo, "metadata", "--format-version", "1", "--manifest-path",
                             str(APP / "src-tauri/Cargo.toml")], cwd=ROOT, check=True, capture_output=True, text=True)
    metadata = json.loads(result.stdout)
    dependencies = []
    for package in metadata["packages"]:
        if package["source"] is None:
            continue
        dependencies.append({"ecosystem": "Rust", "name": package["name"], "version": package["version"],
                             "license": package.get("license"), "homepage": package.get("homepage") or package.get("repository")})
    return dependencies


def main() -> int:
    dependencies = npm_dependencies() + rust_dependencies()
    dependencies.sort(key=lambda item: (item["ecosystem"], item["name"].casefold(), item["version"]))
    output = APP / "src/lib/third-party-licenses.json"
    output.write_text(json.dumps(dependencies, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    unknown = [item for item in dependencies if not item["license"]]
    print(json.dumps({"output": str(output), "dependencies": len(dependencies), "unknown_license_count": len(unknown),
                      "unknown": [f"{item['ecosystem']}:{item['name']}@{item['version']}" for item in unknown]}, indent=2))
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
