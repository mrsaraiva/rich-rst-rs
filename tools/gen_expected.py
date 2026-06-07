import os
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIXTURES = ROOT / "tests" / "fixtures"
EXPECTED = ROOT / "tests" / "expected"

sys.path.insert(0, str((ROOT / ".." / "rich-rst").resolve()))

from rich_rst import RestructuredText  # type: ignore
from rich.console import Console  # type: ignore
import io

EXPECTED.mkdir(parents=True, exist_ok=True)

for rst_path in sorted(FIXTURES.glob("*.rst")):
    text = rst_path.read_text(encoding="utf-8")
    console = Console(
        record=True,
        width=80,
        force_terminal=False,
        color_system=None,
        highlight=False,
        markup=False,
        emoji=False,
        file=io.StringIO(),
    )
    rst = RestructuredText(
        text,
        code_theme="monokai",
        show_errors=False,
        guess_lexer=False,
        default_lexer="python",
        filename=rst_path.name,
    )
    console.print(rst, soft_wrap=False)
    out = console.export_text(clear=False)
    (EXPECTED / f"{rst_path.stem}.txt").write_text(out, encoding="utf-8")
    print(f"Wrote {rst_path.stem}.txt")
