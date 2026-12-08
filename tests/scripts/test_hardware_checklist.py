"""The hardware checklist's rows are named in three places; they must stay the same list.

docs/releasing.md holds the checklist table, docs/hardware.md repeats the row names and the hardware report form
pre-fills them. Each parser fails loudly when its section is missing, so an empty list never matches by accident.

Run with: python3 -m unittest discover -s tests/scripts
"""

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def release_rows() -> list[str]:
    """The first column of the `## Hardware checklist` table in docs/releasing.md."""
    text = (ROOT / "docs" / "releasing.md").read_text(encoding="utf-8")
    assert "## Hardware checklist" in text, "docs/releasing.md lost its Hardware checklist section"
    section = text.split("## Hardware checklist", 1)[1].split("\n## ", 1)[0]
    cells = [line.split("|")[1].strip() for line in section.splitlines() if line.startswith("| ")]
    rows = [cell for cell in cells if cell not in ("Check", "---")]
    assert rows, "no rows found in the Hardware checklist table of docs/releasing.md"
    return rows


def hardware_md_rows() -> list[str]:
    """The bullet list after the link to the release guide's checklist in docs/hardware.md."""
    text = (ROOT / "docs" / "hardware.md").read_text(encoding="utf-8")
    marker = "](releasing.md#hardware-checklist)"
    assert marker in text, "docs/hardware.md no longer links to the release guide's checklist"
    after = text.split(marker, 1)[1]
    block = re.search(r"\n\n((?:- .+\n)+)", after)
    assert block is not None, "docs/hardware.md has no bullet list after the checklist link"
    return [line[2:].strip() for line in block.group(1).splitlines()]


def form_rows() -> list[str]:
    """The `<row>: not run` lines of the fullscreen field in the hardware report form."""
    text = (ROOT / ".github" / "ISSUE_TEMPLATE" / "hardware-report.yml").read_text(encoding="utf-8")
    assert "id: fullscreen" in text, "hardware-report.yml lost its fullscreen field"
    field = text.split("id: fullscreen", 1)[1].split("- type:", 1)[0]
    rows = re.findall(r"^\s+- (.+): not run$", field, re.MULTILINE)
    assert rows, "no '<row>: not run' lines found in the fullscreen field of hardware-report.yml"
    return rows


class HardwareChecklistTest(unittest.TestCase):
    def test_hardware_md_lists_every_release_checklist_row(self) -> None:
        self.assertEqual(hardware_md_rows(), release_rows())

    def test_hardware_report_form_prefills_every_release_checklist_row(self) -> None:
        self.assertEqual(form_rows(), release_rows())


if __name__ == "__main__":
    unittest.main()
