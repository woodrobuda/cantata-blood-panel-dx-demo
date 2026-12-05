# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
"""Load the saved glyph network and run it once per visit."""
from __future__ import annotations

from pathlib import Path
from typing import Iterable

from .glyphnet import Network
from .glyphs import GLYPHS, Ingest, Report

NETWORK_FILE = Path(__file__).resolve().parent / "data" / "pipeline.gnet"


class Pipeline:
    def __init__(self, network_path: Path = NETWORK_FILE):
        self.net = Network(Path(network_path).read_text(encoding="utf-8"), GLYPHS)
        src, sink = self.net.of_kind("ingest"), self.net.of_kind("report")
        if len(src) != 1 or len(sink) != 1:
            raise ValueError("network needs exactly one ingest and one report glyph")
        self.source: Ingest = src[0]
        self.report: Report = sink[0]
        self.visits = 0

    def push(self, visit: dict) -> None:
        self.source.current = visit
        self.net.run()
        self.visits += 1

    def run(self, visits: Iterable[dict]) -> int:
        for v in visits:
            self.push(v)
        return self.visits
