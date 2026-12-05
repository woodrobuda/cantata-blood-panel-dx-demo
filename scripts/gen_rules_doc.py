# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
"""Write docs/RULES.md from the rule table. Use --check to fail if the committed file is stale."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from blood_panel_dx.rules import rules_markdown  # noqa: E402

OUT = Path(__file__).resolve().parents[1] / "docs" / "RULES.md"
if "--check" in sys.argv:
    sys.exit(0 if OUT.read_text() == rules_markdown() else "docs/RULES.md is out of date")
OUT.write_text(rules_markdown()); print("wrote", OUT)
