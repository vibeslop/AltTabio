# /// script
# requires-python = ">=3.10"
# dependencies = ["resvg-py==0.5.0"]
# ///
"""Regenerate the embedded GitHub marks: uv run scripts/windows/build-github-icons.py."""

import struct
from pathlib import Path

import resvg_py


def main() -> None:
    folder = Path(__file__).resolve().parents[2] / "assets" / "icons" / "github"
    source = (folder / "mark-github.svg").read_text(encoding="utf-8")
    size = 64
    for name, color in (("dark", "#f0f0f0"), ("light", "#1c1c1c")):
        svg = source.replace("<svg ", f'<svg fill="{color}" ', 1)
        image = resvg_py.svg_to_bytes(svg_string=svg, width=size, height=size)
        header = struct.pack("<HHH", 0, 1, 1)
        offset = len(header) + struct.calcsize("<BBBBHHII")
        entry = struct.pack("<BBBBHHII", size, size, 0, 0, 1, 32, len(image), offset)
        (folder / f"github-{name}.ico").write_bytes(header + entry + image)


if __name__ == "__main__":
    main()
