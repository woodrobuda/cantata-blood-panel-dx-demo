<!-- Copyright 2026 Roy Woods -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# Security scan

**NOT MEDICAL ADVICE. NOT A DIAGNOSTIC DEVICE. For educational and illustrative use only, with synthetic data. Do not use for any clinical decision. Consult a licensed clinician. This software is not FDA-cleared or FDA-approved and is not a medical device.**

Scanned on 19 December 2026 from this branch. No credentials are stored in the tree. The advisory layer is off unless the `ai` feature and `BLOOD_PANEL_DX_AI` are both enabled.

## What was run

| check | result |
|---|---|
| `cargo audit` 0.23.0 | passed. 182 crate dependencies. No vulnerability advisories. |
| `cargo deny check` 0.22.3 | passed (`advisories ok, bans ok, licenses ok, sources ok`). |
| `pip-audit . --skip-editable` | passed. `No known vulnerabilities found`. |
| `pytest -q` | 55 passed |
| `cargo test --workspace` | 33 passed |
| `cargo run -p parity` | 29 match, 0 gap, 0 fail |

`cargo audit` and `cargo deny check` use `rust/Cargo.lock` and `rust/deny.toml`. The same commands are the `security` job in `.github/workflows/ci.yml`.

## `cargo deny`

Warnings that do not fail the check: duplicate versions of `base64`, `windows-link` and `windows-sys`, and unused license allowances.

## AI layer

The audit log is not written unless `BLOOD_PANEL_DX_AI_AUDIT` is set. HTTP on loopback rejects a missing bearer value. Tests use a mock backend and do not contact a model.
