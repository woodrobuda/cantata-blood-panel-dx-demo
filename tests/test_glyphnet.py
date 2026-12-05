# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
import pytest

from blood_panel_dx.glyphnet import Glyph, Network, parse_network
from blood_panel_dx.glyphs import GLYPHS
from blood_panel_dx.runtime import NETWORK_FILE, Pipeline

GOOD = NETWORK_FILE.read_text()


class Dbl(Glyph):
    def step(self, inputs):
        return {"o": inputs["i"] * 2}


class Src(Glyph):
    inputs = ()
    def step(self, inputs):
        return {"o": 3}


class Cap(Glyph):
    outputs = ()
    got = None
    def step(self, inputs):
        Cap.got = inputs["i"]; return {}


REG = {"src": Src, "dbl": Dbl, "cap": Cap}


def test_engine_runs_in_dependency_order():
    n = Network("glyph c cap\nglyph b dbl\nglyph a src\nconnect a.o -> b.i\nconnect b.o -> c.i\n", REG)
    assert n.order == ["a", "b", "c"]
    n.run(); assert Cap.got == 6


@pytest.mark.parametrize("text", [
    "glyph a src\nglyph a src\n",                                   # duplicate id
    "glyph a nope\n",                                               # unknown kind
    "glyph a src -x\n",                                             # odd params
    "glyph a src\nglyph b dbl\nconnect a.o -> b.zz\n",              # bad port
    "glyph a src\nglyph b dbl\n",                                   # unfed input
    "glyph a src\nglyph b dbl\nconnect a.o -> b.i\nconnect a.o -> b.i\n",  # fed twice
    "glyph a src\nconnect a.o -> ghost.i\n",                        # unknown glyph
    "run everything\n", "glyph bad-id! src\n", "connect a.o b.i\n",
])
def test_network_rejects_bad_files(text):
    with pytest.raises(ValueError):
        parse_network(text, REG)


def test_cycle_detected():
    with pytest.raises(ValueError):
        Network("glyph a dbl\nglyph b dbl\nconnect a.o -> b.i\nconnect b.o -> a.i\n", REG)


def test_size_limits():
    with pytest.raises(ValueError):
        parse_network("# x\n" * 600, REG)
    with pytest.raises(ValueError):
        parse_network("".join(f"glyph g{i} src\n" for i in range(70)), REG)


def test_shipped_network_is_valid_and_has_one_source_and_sink(tmp_path):
    Pipeline()
    bad = tmp_path / "n.gnet"; bad.write_text(GOOD + "glyph 9 ingest\n")
    with pytest.raises(ValueError):
        Pipeline(bad)


def test_glyph_params_are_validated(tmp_path):
    bad = tmp_path / "n.gnet"; bad.write_text(GOOD.replace("-margin 0.1", "-margin 7"))
    with pytest.raises(ValueError):
        Pipeline(bad)
    assert set(GLYPHS) == {"ingest", "normalize", "flag", "pattern", "report"}
