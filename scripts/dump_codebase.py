#!/usr/bin/env python3
"""Generate a single-file codebase text dump for kagekey."""

from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUTPUT = ROOT / "kagekey-codebase.txt"

EXCLUDE_DIRS = {".git", "target", "__pycache__"}
EXCLUDE_FILES = {"kagekey-codebase.txt", "Cargo.lock"}
INCLUDE_EXTS = {
    ".rs",
    ".toml",
    ".md",
    ".tex",
    ".sh",
    ".py",
    ".yml",
    ".yaml",
}
INCLUDE_NAMES = {"PKGBUILD", "LICENSE"}


def should_include(path: Path) -> bool:
    if any(part in EXCLUDE_DIRS for part in path.parts):
        return False
    if path.name in EXCLUDE_FILES:
        return False
    return path.suffix in INCLUDE_EXTS or path.name in INCLUDE_NAMES


def main() -> None:
    files = sorted(
        (p for p in ROOT.rglob("*") if p.is_file() and should_include(p)),
        key=lambda p: p.relative_to(ROOT).as_posix(),
    )

    with OUTPUT.open("w", encoding="utf-8") as out:
        out.write("# kagekey Codebase Dump\n\n")
        for path in files:
            rel = path.relative_to(ROOT).as_posix()
            out.write(f"=== {rel} ===\n")
            out.write(path.read_text(encoding="utf-8"))
            out.write("\n\n")

    print(f"Generated {OUTPUT} ({len(files)} files)")


if __name__ == "__main__":
    main()
