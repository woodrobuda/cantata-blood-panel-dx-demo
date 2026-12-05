# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
"""A tiny glyph-network engine (written fresh for this repo; no third-party runtime).

A *glyph* is a small unit with named input and output ports and a ``step(inputs) -> outputs``
method.  A *network* is a saved text file of glyphs and connections, run once per record::

    glyph 1 ingest
    glyph 3 flag -margin 0.1
    connect 1.o -> 3.i

Format rules: one statement per line; ``#`` starts a comment; parameters are ``-name value``
(numbers or bare words).  The graph must be acyclic, every input port of a glyph must be fed
exactly once, and only known glyph kinds are accepted.
"""
from __future__ import annotations

import re
from collections import defaultdict, deque
from typing import Any

MAX_GLYPHS = 64
MAX_LINES = 512
_ID = re.compile(r"^[A-Za-z0-9_]{1,16}$")


class Glyph:
    kind = ""
    inputs: tuple[str, ...] = ("i",)
    outputs: tuple[str, ...] = ("o",)

    def __init__(self, params: dict[str, Any] | None = None):
        self.params = dict(params or {})

    def step(self, inputs: dict[str, Any]) -> dict[str, Any]:  # pragma: no cover
        raise NotImplementedError


def _value(tok: str) -> Any:
    try:
        return int(tok)
    except ValueError:
        pass
    try:
        return float(tok)
    except ValueError:
        return tok


def parse_network(text: str, registry: dict[str, type[Glyph]]):
    """Return (nodes, edges): nodes {id: Glyph}, edges [(src, out_port, dst, in_port)]."""
    lines = text.splitlines()
    if len(lines) > MAX_LINES:
        raise ValueError("network file too long")
    nodes: dict[str, Glyph] = {}
    edges: list[tuple[str, str, str, str]] = []
    for n, raw in enumerate(lines, start=1):
        line = raw.split("#", 1)[0].strip()
        if not line:
            continue
        tok = line.split()
        if tok[0] == "glyph":
            if len(tok) < 3 or not _ID.match(tok[1]) or tok[1] in nodes:
                raise ValueError(f"line {n}: bad or duplicate glyph id")
            if tok[2] not in registry:
                raise ValueError(f"line {n}: unknown glyph kind {tok[2][:20]!r}")
            rest, params = tok[3:], {}
            if len(rest) % 2 or any(not r.startswith("-") for r in rest[::2]):
                raise ValueError(f"line {n}: parameters must be '-name value' pairs")
            for k, v in zip(rest[::2], rest[1::2]):
                params[k[1:]] = _value(v)
            if len(nodes) >= MAX_GLYPHS:
                raise ValueError("too many glyphs")
            g = registry[tok[2]](params)
            g.kind = tok[2]
            nodes[tok[1]] = g
        elif tok[0] == "connect":
            m = re.fullmatch(r"connect (\w+)\.(\w+) -> (\w+)\.(\w+)", " ".join(tok))
            if not m:
                raise ValueError(f"line {n}: expected 'connect A.port -> B.port'")
            edges.append(m.groups())
        else:
            raise ValueError(f"line {n}: unknown statement {tok[0][:20]!r}")
    fed: dict[tuple[str, str], int] = defaultdict(int)
    for s, op, d, ip in edges:
        if s not in nodes or d not in nodes:
            raise ValueError(f"connection refers to unknown glyph: {s}->{d}")
        if op not in nodes[s].outputs or ip not in nodes[d].inputs:
            raise ValueError(f"unknown port in connection {s}.{op} -> {d}.{ip}")
        fed[(d, ip)] += 1
    for nid, g in nodes.items():
        for ip in g.inputs:
            if fed[(nid, ip)] != 1:
                raise ValueError(f"input {nid}.{ip} must be connected exactly once")
    return nodes, edges


class Network:
    def __init__(self, text: str, registry: dict[str, type[Glyph]]):
        self.nodes, self.edges = parse_network(text, registry)
        self.order = self._toposort()

    def _toposort(self) -> list[str]:
        indeg = {n: 0 for n in self.nodes}
        out = defaultdict(list)
        for s, _, d, _ in self.edges:
            indeg[d] += 1; out[s].append(d)
        q = deque(sorted(n for n, k in indeg.items() if k == 0))
        order = []
        while q:
            n = q.popleft(); order.append(n)
            for d in out[n]:
                indeg[d] -= 1
                if indeg[d] == 0:
                    q.append(d)
        if len(order) != len(self.nodes):
            raise ValueError("network has a cycle")
        return order

    def of_kind(self, kind: str) -> list[Glyph]:
        return [g for g in self.nodes.values() if g.kind == kind]

    def run(self) -> None:
        """One dataflow pass: every glyph steps once, in dependency order."""
        results: dict[str, dict[str, Any]] = {}
        for nid in self.order:
            ins = {ip: results[s][op] for s, op, d, ip in self.edges if d == nid}
            results[nid] = self.nodes[nid].step(ins)
