# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
"""Write rust/goldens/expected.json from the Python reference.

The source commit is the latest commit that touched the Python sources. No git
tags are created.
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import threading
import urllib.error
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))

from blood_panel_dx.glyphs import egfr_ckd_epi_2021  # noqa: E402
from blood_panel_dx.panels import load_panels  # noqa: E402
from blood_panel_dx.report import format_markdown, format_text  # noqa: E402
from blood_panel_dx.runtime import Pipeline  # noqa: E402
from blood_panel_dx.server import start_server  # noqa: E402
from blood_panel_dx.__main__ import main as py_main  # noqa: E402

OUT = ROOT / "rust" / "goldens" / "expected.json"
PYTHON_PATHS = [
    "blood_panel_dx",
    "tests",
    "scripts/generate_fixtures.py",
    "scripts/gen_rules_doc.py",
    "pyproject.toml",
]


def source_commit() -> str:
    return subprocess.check_output(
        ["git", "log", "-1", "--format=%H", "--", *PYTHON_PATHS],
        cwd=ROOT,
        text=True,
    ).strip()


def snap():
    p = Pipeline()
    p.run(load_panels("sample"))
    return p.report.snapshot()


def fired(s):
    return {
        pid: [[m["rule_id"] for m in r["matches"]] for r in recs]
        for pid, recs in s["patients"].items()
    }


def capture_cli(argv):
    import io

    buf, err = io.StringIO(), io.StringIO()
    old_out, old_err = sys.stdout, sys.stderr
    sys.stdout, sys.stderr = buf, err
    code = 0
    try:
        try:
            code = py_main(argv)
        except SystemExit as e:
            code = int(e.code) if isinstance(e.code, int) else 1
    finally:
        sys.stdout, sys.stderr = old_out, old_err
    return {"code": code, "stdout": buf.getvalue(), "stderr": err.getvalue()}


def http_get(base, path):
    try:
        with urllib.request.urlopen(base + path) as r:
            return r.status, r.read().decode()
    except urllib.error.HTTPError as e:
        return e.code, e.read().decode()


def build() -> dict:
    s = snap()
    cases = []

    def add(case):
        cases.append(case)

    add({"id": "snapshot.sample", "op": "snapshot", "expect": s})
    add({"id": "panels.sample", "op": "fired", "expect": fired(s)})
    add({"id": "rules.expected", "op": "fired", "expect": fired(s)})
    add({"id": "report.text", "op": "report_text", "expect": format_text(s)})
    add({"id": "report.markdown", "op": "report_markdown", "expect": format_markdown(s)})
    add({
        "id": "report.text.ida",
        "op": "report_text",
        "patient": "SYNTH-IDA",
        "expect": format_text(s, "SYNTH-IDA"),
    })
    add({
        "id": "report.markdown.glu",
        "op": "report_markdown",
        "patient": "SYNTH-GLU",
        "visit": "2026-03-23",
        "expect": format_markdown(s, "SYNTH-GLU", "2026-03-23"),
    })
    for creat, age, sex, tag in (
        (1.0, 50, "M", "m50"),
        (0.8, 50, "F", "f50"),
        (2.1, 72, "M", "m72"),
    ):
        add({
            "id": f"egfr.{tag}",
            "op": "egfr",
            "creat": creat,
            "age": age,
            "sex": sex,
            "expect": egfr_ckd_epi_2021(creat, age, sex),
        })

    hdr = "patient_id,age,sex,visit_date,analyte,value\n"
    for i, body in enumerate([
        "bad id!,40,F,2025-01-01,HGB,13\n",
        "P1,40,X,2025-01-01,HGB,13\n",
        "P1,12,F,2025-01-01,HGB,13\n",
        "P1,40,F,2025-01-01,TSAT,13\n",
        "",
    ]):
        add({
            "id": f"csv.{i}",
            "op": "csv_error",
            "body": hdr + body,
            "expect_error": "line" if body else "no data",
        })

    text = capture_cli(["--no-server"])
    add({
        "id": "cli.text",
        "op": "cli",
        "args": ["--no-server"],
        "expect_code": 0,
        "expect_contains": ["NOT MEDICAL ADVICE", "SYNTH-IDA"],
        "expect_stdout": text["stdout"],
    })
    md = capture_cli(["--format", "markdown", "--patient", "SYNTH-KID"])
    add({
        "id": "cli.markdown",
        "op": "cli",
        "args": ["--format", "markdown", "--patient", "SYNTH-KID"],
        "expect_code": 0,
        "expect_stdout": md["stdout"],
    })
    js = capture_cli(["--format", "json"])
    add({
        "id": "cli.json",
        "op": "cli",
        "args": ["--format", "json"],
        "expect_code": 0,
        "expect_contains": ["NOT MEDICAL ADVICE"],
    })
    visit = capture_cli(["--no-server", "--patient", "SYNTH-GLU", "--visit", "2026-03-23"])
    add({
        "id": "cli.visit_filter",
        "op": "cli",
        "args": ["--no-server", "--patient", "SYNTH-GLU", "--visit", "2026-03-23"],
        "expect_code": 0,
        "expect_stdout": visit["stdout"],
    })
    help_out = capture_cli(["--help"])
    add({
        "id": "cli.help",
        "op": "cli",
        "args": ["--help"],
        "expect_code": 0,
        "expect_contains": ["NOT A DIAGNOSTIC DEVICE"],
    })
    import tempfile
    with tempfile.TemporaryDirectory() as td:
        custom = Path(td) / "x.csv"
        custom.write_text(hdr + "P1,40,F,2025-01-01,HGB,9\nP1,40,F,2025-01-01,MCV,70\nP1,40,F,2025-01-01,FERRITIN,4\n")
        custom_out = capture_cli(["--csv", str(custom), "--no-server"])
        add({
            "id": "cli.custom_csv",
            "op": "cli_custom",
            "body": custom.read_text(),
            "expect_code": 0,
            "expect_contains": ["R-ANEM-IDA", "synthetic data only"],
            "expect_stdout": custom_out["stdout"],
        })
    add({
        "id": "cli.unknown_patient",
        "op": "cli",
        "args": ["--patient", "REAL-PERSON", "--no-server"],
        "expect_code": 2,
        "expect_contains": ["unknown patient"],
    })
    add({
        "id": "cli.missing_csv",
        "op": "cli",
        "args": ["--csv", "/no/such/file.csv", "--no-server"],
        "expect_code": 2,
        "expect_contains": ["cannot read"],
    })

    srv = start_server(s, port=0)
    try:
        host, port = srv.server_address
        base = f"http://127.0.0.1:{port}"
        st, body = http_get(base, "/api/state")
        add({
            "id": "http.state",
            "op": "http",
            "path": "/api/state",
            "expect_status": st,
            "expect": json.loads(body),
            "expect_json": True,
        })
        st, body = http_get(base, "/")
        add({
            "id": "http.index",
            "op": "http",
            "path": "/",
            "expect_status": st,
            "expect_contains": ["NOT MEDICAL ADVICE", "app.js"],
        })
        for ext in ("md", "txt"):
            st, body = http_get(base, f"/report/SYNTH-IDA.{ext}")
            add({
                "id": f"http.report_{ext}",
                "op": "http",
                "path": f"/report/SYNTH-IDA.{ext}",
                "expect_status": st,
                "expect": body,
            })
        st, _ = http_get(base, "/report/NOBODY.md")
        add({
            "id": "http.nobody",
            "op": "http",
            "path": "/report/NOBODY.md",
            "expect_status": st,
        })
    finally:
        srv.shutdown()

    return {
        "copyright": "Copyright 2026 Roy Woods",
        "source_commit": source_commit(),
        "cases": cases,
    }


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    doc = build()
    text = json.dumps(doc, indent=2) + "\n"
    if args.check:
        current = OUT.read_text() if OUT.exists() else ""
        if current != text:
            print("goldens are stale; run rust/scripts/gen_goldens.py", file=sys.stderr)
            return 1
        print(f"goldens match Python at {doc['source_commit']} ({len(doc['cases'])} cases)")
        return 0
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(text)
    print(f"wrote {OUT} ({len(doc['cases'])} cases) from {doc['source_commit']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
