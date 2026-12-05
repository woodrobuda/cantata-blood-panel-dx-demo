# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
import json
import re
import urllib.error
import urllib.request
from pathlib import Path

import pytest

from blood_panel_dx import NON_AFFILIATION, NOTICE, NOTICE_FULL
from blood_panel_dx.__main__ import main
from blood_panel_dx.analytes import ANALYTES
from blood_panel_dx.panels import SAMPLE, load_panels
from blood_panel_dx.report import format_markdown, format_text
from blood_panel_dx.rules import REFERENCES, rules_markdown
from blood_panel_dx.runtime import Pipeline
from blood_panel_dx.server import start_server

ROOT = Path(__file__).resolve().parents[1]
EXACT = ("NOT MEDICAL ADVICE. NOT A DIAGNOSTIC DEVICE. For educational and illustrative use only, "
         "with synthetic data. Do not use for any clinical decision. Consult a licensed clinician.")


def snap():
    p = Pipeline(); p.run(load_panels("sample")); return p.report.snapshot()


def test_notice_wording_is_exact():
    assert NOTICE == EXACT and NOTICE_FULL.startswith(EXACT) and "not FDA-cleared" in NOTICE_FULL
    assert "Khoros" in NON_AFFILIATION and "Khoral Research" in NON_AFFILIATION


def test_sample_data_is_synthetic_and_complete():
    v = load_panels("sample")
    assert len(v) == 17 and {x["patient"] for x in v} == {x["patient"] for x in v if x["patient"].startswith("SYNTH-")}
    text = SAMPLE.read_text()
    assert not re.search(r"@|\d{3}-\d{2}-\d{4}", text)


def test_fixture_generator_reproduces_committed_csv(tmp_path, monkeypatch):
    import importlib.util
    spec = importlib.util.spec_from_file_location("gen", ROOT / "scripts/generate_fixtures.py")
    gen = importlib.util.module_from_spec(spec); spec.loader.exec_module(gen)
    out = tmp_path / "o.csv"; monkeypatch.setattr(gen, "OUT", out); gen.main()
    assert out.read_text() == SAMPLE.read_text()


def test_rules_doc_in_sync():
    assert (ROOT / "docs/RULES.md").read_text() == rules_markdown()


HDR = "patient_id,age,sex,visit_date,analyte,value\n"


@pytest.mark.parametrize("body", [
    "bad id!,40,F,2025-01-01,HGB,13\n", "P1,40,X,2025-01-01,HGB,13\n", "P1,abc,F,2025-01-01,HGB,13\n",
    "P1,12,F,2025-01-01,HGB,13\n", "P1,130,F,2025-01-01,HGB,13\n", "P1,40,F,01/01/2025,HGB,13\n",
    "P1,40,F,2025-01-01,XYZ,13\n", "P1,40,F,2025-01-01,TSAT,13\n", "P1,40,F,2025-01-01,EGFR,90\n",
    "P1,40,F,2025-01-01,HGB,abc\n", "P1,40,F,2025-01-01,HGB,nan\n", "P1,40,F,2025-01-01,HGB,-1\n",
    "P1,40,F,2025-01-01,HGB,13\nP1,40,F,2025-01-01,HGB,14\n", "P1,40,F,2025-01-01,HGB,13\nP1,41,F,2025-02-01,HGB,14\n", ""])
def test_csv_validation(tmp_path, body):
    f = tmp_path / "x.csv"; f.write_text(HDR + body)
    with pytest.raises(ValueError):
        load_panels(f)


def test_csv_header_size_missing(tmp_path):
    f = tmp_path / "x.csv"; f.write_text("a,b\n1,2\n")
    with pytest.raises(ValueError):
        load_panels(f)
    f.write_text(HDR + "P1,40,F,2025-01-01,HGB,13\n" + "#" * 1_000_001)
    with pytest.raises(ValueError):
        load_panels(f)
    with pytest.raises(ValueError):
        load_panels(tmp_path / "missing.csv")


def test_custom_csv_runs_and_cli_warns(tmp_path, capsys):
    f = tmp_path / "x.csv"; f.write_text(HDR + "P1,40,F,2025-01-01,HGB,9\nP1,40,F,2025-01-01,MCV,70\nP1,40,F,2025-01-01,FERRITIN,4\n")
    assert main(["--csv", str(f), "--no-server"]) == 0
    cap = capsys.readouterr()
    assert "R-ANEM-IDA" in cap.out and "synthetic data only" in cap.err


def test_cli_text_markdown_json_all_carry_the_notice(capsys):
    assert main(["--no-server"]) == 0
    out = capsys.readouterr().out
    assert out.startswith(NOTICE_FULL) and out.rstrip().endswith(NOTICE_FULL) and NON_AFFILIATION in out
    assert main(["--format", "markdown", "--patient", "SYNTH-KID"]) == 0
    md = capsys.readouterr().out
    assert md.startswith("> **" + NOTICE_FULL) and md.rstrip().endswith(NOTICE_FULL + "**")
    assert main(["--format", "json"]) == 0
    cap = capsys.readouterr()
    assert json.loads(cap.out)["notice"] == NOTICE_FULL and EXACT in cap.err
    assert main(["--no-server", "--patient", "SYNTH-GLU", "--visit", "2026-03-23"]) == 0
    only = capsys.readouterr().out
    assert "R-GLU-PRE" in only and "R-GLU-DM" not in only and "SYNTH-IDA" not in only


def test_cli_help_has_notice(capsys):
    with pytest.raises(SystemExit):
        main(["--help"])
    assert "NOT A DIAGNOSTIC DEVICE" in capsys.readouterr().out.replace("\n", " ")


def test_cli_rejects_bad_input(tmp_path):
    with pytest.raises(SystemExit):
        main(["--csv", str(tmp_path / "nope.csv"), "--no-server"])
    with pytest.raises(SystemExit):
        main(["--patient", "REAL-PERSON", "--no-server"])


def test_server_localhost_read_only_and_notice_everywhere():
    srv = start_server(snap(), port=0)
    try:
        host, port = srv.server_address
        assert host == "127.0.0.1"
        base = f"http://127.0.0.1:{port}"
        with urllib.request.urlopen(base + "/api/state") as r:
            data = json.loads(r.read())
            csp = r.headers["Content-Security-Policy"]
        assert "default-src 'self'" in csp and "unsafe-inline" not in csp and data["notice"] == NOTICE_FULL
        with urllib.request.urlopen(base + "/") as r:
            page = r.read().decode()
        assert EXACT in page and "app.js" in page and page.count("NOT MEDICAL ADVICE") >= 2   # banner and footer
        for ext in ("md", "txt"):
            with urllib.request.urlopen(f"{base}/report/SYNTH-IDA.{ext}") as r:
                body = r.read().decode()
            assert body.count(EXACT) >= 2 and "R-ANEM-IDA" in body and "SYNTH-ACD" not in body
        for bad in ("/../../etc/passwd", "/api/other", "/report/..%2f..%2fetc%2fpasswd.md", "/report/NOBODY.md", "/report/SYNTH-IDA.exe"):
            with pytest.raises(urllib.error.HTTPError):
                urllib.request.urlopen(base + bad)
        with pytest.raises(urllib.error.HTTPError) as e:
            urllib.request.urlopen(urllib.request.Request(base + "/api/state", data=b"x", method="POST"))
        assert e.value.code in (501, 405)
    finally:
        srv.shutdown()


# ---- wording and publication-safety guards ---------------------------------------------------

BANNED = re.compile(
    r"\b(you have|you are diagnosed|diagnosed with|has been diagnosed|confirms?|definitive(ly)?|proves?|"
    r"treat(ed|ment|ing)?|therapy|prescri\w+|medicat\w+ (to|for)|take (an?|your|the)|should (take|start|stop)|"
    r"dos(e|age)|supplement\w*|start taking|cure[sd]?)\b", re.I)


def scrub(text: str) -> str:
    text = text.replace(NOTICE_FULL, "")
    for v in REFERENCES.values():
        text = text.replace(v, "")
    return text


def test_generated_output_never_gives_diagnosis_or_treatment_language():
    s = snap()
    blobs = [json.dumps(s, ensure_ascii=False), format_text(s), format_markdown(s)]
    for b in blobs:
        assert not BANNED.search(scrub(b)), BANNED.search(scrub(b))
    for m in (m for recs in s["patients"].values() for r in recs for m in r["matches"]):
        assert m["wording"].startswith("Pattern consistent with ") and "licensed clinician" in m["wording"]
    for a in ANALYTES.values():
        assert not BANNED.search(a.name)
    ui = " ".join((ROOT / "blood_panel_dx/static" / n).read_text() for n in ("index.html", "app.js"))
    assert not BANNED.search(scrub(ui))


def test_notice_in_readme_ui_docs_and_package():
    readme = (ROOT / "README.md").read_text()
    assert readme.lstrip().splitlines()[0].startswith("# ") and EXACT in readme[:1200]
    for doc in ("docs/USER_MANUAL.md", "docs/DEVELOPER_SPEC.md", "SECURITY.md", "docs/REFERENCES.md", "docs/RULES.md"):
        assert EXACT in (ROOT / doc).read_text(), doc
    assert "Khoral Research" in readme and "Apache" in readme and "Copyright 2026 Roy Woods" in readme


def test_docx_manual_exists_with_notice_and_roles():
    import zipfile
    z = zipfile.ZipFile(ROOT / "docs/USER_MANUAL.docx")
    xml = z.read("word/document.xml").decode()
    txt = re.sub(r"<[^>]+>", "", xml)
    assert EXACT in txt and "Educator" in txt and "Developer" in txt and "Data reviewer" in txt
    from blood_panel_dx.rules import RULES
    md = (ROOT / "docs/USER_MANUAL.md").read_text()
    assert all(r.id in txt and r.id in md for r in RULES)
    assert len(z.namelist()) > 5


def test_license_and_notice_files():
    assert "Apache License" in (ROOT / "LICENSE").read_text() and "Version 2.0" in (ROOT / "LICENSE").read_text()
    n = (ROOT / "NOTICE").read_text()
    assert "Copyright 2026 Roy Woods" in n and "synthetic" in n.lower() and "Khoral Research" in n


def repo_files():
    for p in ROOT.rglob("*"):
        if p.is_file() and not set(p.parts) & {".venv", ".git", "__pycache__", ".pytest_cache"} \
                and not any(x.endswith(".egg-info") for x in p.parts) and p.suffix not in {".png", ".docx", ".pyc"}:
            yield p


def test_no_network_or_dangerous_code_and_no_third_party_runtime_imports():
    src = "\n".join(p.read_text() for p in (ROOT / "blood_panel_dx").rglob("*.py"))
    for word in ("urllib.request", "import requests", "import socket", "http.client", "subprocess", "os.system",
                 "eval(", "exec(", "pickle", "khoros_cantata", "visroutine"):
        assert word not in src, word
    assert "innerHTML" not in (ROOT / "blood_panel_dx/static/app.js").read_text()
    imports = set(re.findall(r"^\s*(?:from|import)\s+([A-Za-z_][\w]*)", src, re.M))
    import sys
    assert all(m in sys.stdlib_module_names or m == "blood_panel_dx" for m in imports), imports


def test_no_secrets_and_no_private_references_in_tree():
    secret = re.compile(r"(AKIA[0-9A-Z]{16}|gh[pousr]_[A-Za-z0-9]{20,}|-----BEGIN [A-Z ]*PRIVATE KEY|"
                        r"(api[_-]?key|secret|token|passw(or)?d)\s*[:=]\s*[\"']?[A-Za-z0-9_\-]{12,})", re.I)
    private = ("_scratch", "funet", "khoros-src", "/workspace/", "cleanroom", "visroutine", "curata", "carethread",
               "patcom", "sapphire", "booz")
    for p in repo_files():
        if p.name == "test_app.py":
            continue
        t = p.read_text(errors="ignore")
        assert not secret.search(t), p
        for w in private:
            assert w not in t.lower(), (p, w)
