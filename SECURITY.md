# Security notes

> **NOT MEDICAL ADVICE. NOT A DIAGNOSTIC DEVICE. For educational and illustrative use only, with synthetic data. Do not use for any clinical decision. Consult a licensed clinician. This software is not FDA-cleared or FDA-approved and is not a medical device.**

## Reporting

This is an educational demo. Please report security issues through GitHub's private vulnerability reporting
for this repository (Security tab), or open an issue for non-sensitive problems.

## Data and privacy

* **Synthetic data only.** The repository ships only fictional patients (`SYNTH-*`). Do not load real patient
  information, which could be protected health information under laws such as HIPAA. The CLI prints a warning when
  you supply your own CSV. This project does not provide the controls a real clinical system would need
  (authentication, audit logging, encryption at rest, access control).
* **Offline.** There is no network client code at runtime, no telemetry, no CDN assets and no API keys.
  A test fails if network-client modules, `subprocess`, `eval`/`exec` or third-party runtime imports appear.

## Attack surface and mitigations

| Surface | Mitigation |
|---|---|
| CSV input | Exact header; analyte whitelist; sex whitelist; adult-age bound; finite, bounded numbers; ISO dates; patient-id pattern; duplicate and identity-change checks; 1 MB, 20,000-row and 500-patient caps |
| Network file (`.gnet`) | Parsed by a strict line grammar; only registered glyph kinds; ports and wiring validated; cycles rejected; size limits; no code execution |
| Viewer server | Binds to 127.0.0.1 only; GET only; serves a fixed set of files; strict Content-Security-Policy (`default-src 'self'`, no inline script/style); `nosniff`, `no-referrer`, `no-store`, `X-Frame-Options: DENY`; report URLs accept only exact known patient ids (never used as file paths) |
| Browser rendering | Uses `textContent` and SVG attributes only; no HTML-string injection |
| Supply chain | Python runtime has no third-party dependencies. The optional Rust port uses crates recorded in `rust/Cargo.lock`. CI uses pinned major versions of first-party GitHub actions with read-only token permissions, plus `cargo audit`, `cargo deny` and `pip-audit`. |
| Optional AI layer | Off by default. With AI off, nothing AI-related starts or listens. When enabled, the chat and MCP server bind to loopback, require a bearer value, and expose read-only tools. A human approves every draft. |

## Not covered

No clinical validation, no penetration test, and no guarantee of correctness of ranges or rules. See the notice above.
