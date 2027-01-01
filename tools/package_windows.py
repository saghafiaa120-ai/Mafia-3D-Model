"""Test and package the portable Windows release. Run with Python 3.11+."""
import json
from pathlib import Path
import shutil
import subprocess
import zipfile

ROOT = Path(__file__).resolve().parents[1]
CARGO = ["cargo", "+stable-gnu"]
TARGET = "x86_64-pc-windows-gnu"

def run(*arguments):
    return subprocess.check_output(CARGO + list(arguments), cwd=ROOT, text=True)

def main():
    run("fmt", "--check")
    run("clippy", "--locked", "--release", "--all-targets", "--", "-D", "warnings")
    run("test", "--locked", "--release")
    run("build", "--release", "--locked")
    bundle_release()

def bundle_release():
    meta = json.loads(run("metadata", "--locked", "--format-version", "1", "--filter-platform", TARGET))
    output = ROOT / "dist" / "NightFrequency"
    output.mkdir(parents=True, exist_ok=True)
    shutil.copy2(Path(meta["target_directory"]) / "release/night-frequency.exe", output / "NightFrequency.exe")
    guide = (ROOT / "README.md").read_text(encoding="utf-8").replace("assets/logo.png", "logo.png")
    # Keep the portable guide offline and omit the repository-only media gallery.
    if "<!-- gallery -->" in guide:
        intro, _, body = guide.partition("<!-- gallery -->")
        guide = intro + body.partition("<!-- /gallery -->")[2]
    guide = guide.partition("<!-- report -->")[0].replace("assets/CREDITS.txt", "Notices.txt")
    (output / "Guide.md").write_text(guide, encoding="utf-8")
    shutil.copyfile(ROOT / "assets/logo.png", output / "logo.png")
    parts = [(ROOT / "assets/CREDITS.txt").read_text(encoding="utf-8")]
    for package in sorted(meta["packages"], key=lambda p: p["name"]):
        if not package["source"]:
            continue
        folder = Path(package["manifest_path"]).parent
        parts.append(f"{package['name']} {package['version']}  |  {package['license']}\n{package['repository'] or ''}")
        for item in sorted(folder.iterdir()):
            if item.is_file() and item.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE")):
                parts.append(item.read_text(encoding="utf-8", errors="replace"))
    (output / "Notices.txt").write_text("\n\n".join(parts), encoding="utf-8")
    bundle = output.parent / "NightFrequency-Windows-x64.zip"
    with zipfile.ZipFile(bundle, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
        for name in ("NightFrequency.exe", "Guide.md", "logo.png", "Notices.txt"):
            archive.write(output / name, name)
    print(bundle, bundle.stat().st_size, "bytes")

if __name__ == "__main__":
    main()

