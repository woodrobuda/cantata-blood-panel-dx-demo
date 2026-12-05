# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
"""CLI: python -m blood_panel_dx [--csv FILE] [--patient ID] [--format text|markdown|json] [--no-server]"""
from __future__ import annotations

import argparse
import json
import signal
import sys
import threading

from . import NOTICE_FULL
from .panels import load_panels
from .report import format_markdown, format_text
from .runtime import Pipeline
from .server import start_server


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(
        prog="blood_panel_dx",
        description="Rule-based blood-panel pattern reasoning on a glyph pipeline. " + NOTICE_FULL)
    ap.add_argument("--csv", default="sample", help="'sample' (built-in synthetic data) or a SYNTHETIC panel CSV. Never use real patient data.")
    ap.add_argument("--patient", help="limit the report to one patient id")
    ap.add_argument("--visit", help="limit the report to one visit date (YYYY-MM-DD)")
    ap.add_argument("--format", choices=("text", "markdown", "json"), default="text")
    ap.add_argument("--port", type=int, default=8767, help="viewer port on 127.0.0.1")
    ap.add_argument("--no-server", action="store_true", help="print the report and exit")
    a = ap.parse_args(argv)
    try:
        visits = load_panels(a.csv)
        if a.patient and a.patient not in {v["patient"] for v in visits}:
            ap.error(f"unknown patient {a.patient!r}")
        pipe = Pipeline(); pipe.run(visits)
    except ValueError as e:
        ap.error(str(e))
    if a.csv != "sample":
        print("WARNING: synthetic data only; do not load real patient information.", file=sys.stderr)
    snap = pipe.report.snapshot()
    if a.format == "json":
        print(NOTICE_FULL, file=sys.stderr)   # stdout stays valid JSON; JSON also carries a "notice" field
        print(json.dumps(snap, indent=1)); return 0
    print((format_markdown if a.format == "markdown" else format_text)(snap, a.patient, a.visit))
    if a.no_server or a.format != "text":
        return 0
    srv = start_server(snap, a.port)
    print(f"viewer: http://127.0.0.1:{srv.server_address[1]}/  (Ctrl-C to stop)")
    stop = threading.Event(); signal.signal(signal.SIGINT, lambda *_: stop.set())
    while not stop.is_set():
        stop.wait(0.5)
    srv.shutdown()
    return 0


if __name__ == "__main__":
    sys.exit(main())
