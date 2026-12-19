# Developer specification

**NOT MEDICAL ADVICE. NOT A DIAGNOSTIC DEVICE. For educational and illustrative use only, with synthetic data. Do not use for any clinical decision. Consult a licensed clinician. This software is not FDA-cleared or FDA-approved and is not a medical device.**

## 1. Goals and non-goals

Goals: a small, readable, fully offline example of a glyph (dataflow) pipeline that performs transparent,
rule-based pattern matching over synthetic lab panels, with exhaustive tests and conservative wording.
Non-goals: clinical use, validation, probability or risk scoring, real-data handling, treatment suggestions.

## 2. Architecture

```
CSV -> panels.load_panels -> visits[] -> Pipeline.push(visit)  (one network pass per visit)
        ingest -> normalize -> flag -> pattern ----> report -> snapshot -> {viewer, text, markdown, json}
                                  \------ flags --------^
```

| Module | Responsibility |
|---|---|
| `glyphnet.py` | Generic engine: `Glyph` base class, strict parser for `.gnet` files, topological scheduler (`Network.run`) |
| `glyphs.py` | The five glyph kinds and the CKD-EPI 2021 eGFR function |
| `analytes.py` | Analyte catalogue: code, name, unit, group, illustrative sex-specific ranges, derived flag |
| `rules.py` | Declarative rule table, evaluator, suppression, `rules_markdown()`, reference list |
| `panels.py` | CSV loading and validation |
| `report.py` | Text and Markdown renderers (notice first and last) |
| `server.py` | Read-only 127.0.0.1 viewer and report endpoints |
| `__main__.py` | CLI |
| `static/` | Viewer assets (no CDN, no inline script or style) |

The engine and rule table are written for this repository and use only the Python standard library. The code does not
include or import any third-party or vendor runtime.

### Rust port

Python in `blood_panel_dx/` is the reference and stays in place. The Rust workspace in `rust/` is a translation of that package.

| path | role |
|---|---|
| `rust/crates/blood_panel_dx` | library: analytes, glyph engine, rules, reports, axum viewer |
| `rust/crates/blood_panel_dx-cli` | binary `blood_panel_dx` with the same flags as `__main__.py` |
| `rust/crates/ai_access` | shared read-only AI layer: OpenAI-compatible backend, mock backend, MCP, loopback chat |
| `rust/crates/blood_panel_dx-ai` | adapter: rule-trace, educator summary, input-consistency hints |
| `rust/crates/parity` | compares Rust output to `rust/goldens/expected.json` and writes `docs/PARITY_REPORT.md` |
| `rust/scripts/gen_goldens.py` | regenerates those goldens from Python |

The viewer keeps `blood_panel_dx/static/` HTML, CSS and JavaScript. `serde` loads the same rule table and fixtures. Glyph scheduling follows the Python dataflow: ingest, normalize, flag, then pattern and report, with flags also feeding report.

The `source_commit` parity row runs `git diff --quiet <sha> HEAD -- blood_panel_dx tests scripts/generate_fixtures.py scripts/gen_rules_doc.py pyproject.toml`. HEAD itself is not required to equal the recorded SHA. CI checks out with `fetch-depth: 0`. No git tag is created. CI sets `CARGO_TARGET_DIR` outside the repository so the existing tree scan does not read build artifacts.

### AI layer

AI is advisory and read-only. A human approves every draft. There are no write or execute tools. The backend is OpenAI-compatible; a local model URL is the default. The cargo feature `ai` is off by default. With AI off, nothing AI-related starts or listens. Tests use a mock backend and do not open a network connection to a model.

MCP read tools: `list_panels`, `get_panel`, `list_rules`, `fired_rules`, `get_report`, plus `rule_trace` and `consistency_hints`. Features: (1) rule-trace explanation quoting the rule text; (2) plain-language report summary for educators that keeps the notice; (3) input-consistency hints for missing or out-of-range synthetic values. Hints do not start or block a run.

## 3. Glyph network file (`.gnet`)

```
# comment
glyph <id> <kind> [-param value ...]
connect <id>.<port> -> <id>.<port>
```

Rules: ids match `[A-Za-z0-9_]{1,16}`; kinds must be registered in `glyphs.GLYPHS`; parameters are `-name value` pairs;
every input port is fed exactly once; the graph is acyclic; at most 64 glyphs and 512 lines. Violations raise `ValueError`.
`Pipeline` additionally requires exactly one `ingest` and one `report` glyph.

Glyph contract: `inputs` and `outputs` are tuples of port names; `step(inputs: dict) -> dict` returns values keyed by output port.
Glyphs may hold state across passes (the `report` sink does), and must validate their own parameters.

## 4. Data model

Visit: `{"patient", "age", "sex", "date", "values": {code: float}}`.
After `normalize`: adds derived `TSAT = 100 * IRON / TIBC` and `EGFR` (CKD-EPI 2021 creatinine equation:
`142 * min(Scr/k,1)^a * max(Scr/k,1)^-1.200 * 0.9938^age * (1.012 if female)`, k = 0.7/0.9 and a = -0.241/-0.302 for F/M),
plus `ranges {code: (low, high)}` for the patient's sex.
After `flag`: `flags {code: {value, low, high, status, pos, near_edge}}` where status is one of
`below range`, `within range`, `above range` (limits inclusive) and `pos` is 0 at the low limit and 1 at the high limit.

## 5. Rule model

A `Rule` has `id`, `family`, `label` (completes "Pattern consistent with ..."), `required`, `any_of`, `supporting`,
`suppressed_by`, `limitations` and `refs`. A `Cond` is `(analyte, op[, threshold])` with ops
`low high normal not_low not_high` (status tests) and `ge gt le lt` (numeric thresholds, which require a threshold).
A condition on an analyte that was not measured evaluates to *unknown*: it never satisfies a rule and is listed under `not_measured`.
A rule fires when all `required` are true and (if `any_of` is non-empty) at least one `any_of` is true.
`supporting` criteria are evidence only. A rule is hidden when any rule in `suppressed_by` fires.
Evidence record: wording, each criterion with its value, range and met flag, supporting counts, not-measured list, limitations, reference ids.

### Adding a rule
1. Add a `Rule` to `RULES` with limitations and at least one reference id that exists in `REFERENCES`.
2. Keep the wording template; never add diagnostic, probability or treatment language (tests enforce a banned-word list).
3. Add or adjust a fictional patient in `scripts/generate_fixtures.py`; run it to regenerate the CSV.
4. Run `python scripts/gen_rules_doc.py` to refresh `docs/RULES.md`; add the rule to `docs/USER_MANUAL.md` and the README table.
5. Update `EXPECT` in `tests/test_rules.py`; run `pytest -q`.

## 6. Interfaces

* CLI: see the user manual. Text/Markdown/JSON reports always include the notice (JSON as a `notice` field; the CLI also prints it to stderr).
* Viewer: `GET /`, `/app.js`, `/style.css`, `/api/state`, `/report/<exact patient id>.md|.txt`. Everything else is 404; other methods are rejected.

## 7. Testing strategy

* `tests/test_glyphnet.py`: engine ordering, parser rejection cases, cycles, limits, parameter validation.
* `tests/test_rules.py`: expected rules per fictional patient, every rule exercised, suppression, missing analytes, inclusive
  boundaries, condition validation, rule-table integrity, eGFR reference points, derived values and sex-specific ranges.
* `tests/test_app.py`: CSV validation, CLI behaviour and notice placement, server hardening, deterministic fixtures, docs in sync,
  wording guards, notice in README/docs/UI, license files, no network or dangerous code, no third-party runtime imports,
  secret patterns, and absence of references to private projects.
* CI: GitHub Actions runs the suite on Python 3.11, 3.12 and 3.13, and also runs `cargo fmt`, `clippy -D warnings`, `cargo test`, the parity harness, golden `--check`, and a security scan (`cargo audit`, `cargo deny`, `pip-audit`).

## 8. Documentation build

`docs/USER_MANUAL.docx` is generated from `docs/USER_MANUAL.md` by `python scripts/build_manual_docx.py` (needs `python-docx`,
installed with `pip install -e ".[docs]"`). Regenerate it whenever the Markdown changes; a test checks it contains the notice and role sections.

## 9. Known limitations

Illustrative ranges; adult only; single-time-point reasoning (the viewer shows visits independently); no unit conversion;
no clinical validation. See `SECURITY.md` for security scope.
