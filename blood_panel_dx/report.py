# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
"""Text and Markdown reports. Every report starts and ends with the notice."""
from __future__ import annotations

from . import NON_AFFILIATION, NOTICE_FULL

MARK = {"below range": "v", "within range": " ", "above range": "^"}


def _criteria(m: dict, snap: dict) -> list[str]:
    rows = []
    for title, key in (("required", "required"), ("any of", "any_of"), ("supporting", "supporting")):
        for c in m[key]:
            if c["met"] is None:
                rows.append((title, c["criterion"], "not measured"))
                continue
            meta = snap["analytes"][c["code"]]
            val = f"{c['value']:.{meta['decimals']}f} {meta['unit']} (range {c['low']:g}-{c['high']:g})"
            rows.append((title, c["criterion"], f"{val}: {'met' if c['met'] else 'not met'}"))
    return [f"      [{t}] {crit} -> {res}" for t, crit, res in rows]


def format_text(snap: dict, patient: str | None = None, visit: str | None = None) -> str:
    out = [NOTICE_FULL, NON_AFFILIATION, ""]
    for pid, recs in snap["patients"].items():
        if patient and pid != patient:
            continue
        for r in recs:
            if visit and r["date"] != visit:
                continue
            c = r["counts"]
            out.append(f"== {pid} (synthetic, {r['sex']}, age {r['age']}), visit {r['date']}: "
                       f"{c['below range']} below, {c['within range']} within, {c['above range']} above range ==")
            for code, a in r["flags"].items():
                if a["status"] != "within range":
                    m = snap["analytes"][code]
                    out.append(f"  {MARK[a['status']]} {m['name']:<36} {a['value']:>8.{m['decimals']}f} {m['unit']:<14} "
                               f"[{a['low']:g}-{a['high']:g}] {a['status']}")
            if not r["matches"]:
                out.append("  No candidate patterns matched the rule table (this says nothing about health).")
            for m in r["matches"]:
                met, tot = m["supporting_met"], m["supporting_total"]
                out.append(f"  * {m['wording']}")
                out.append(f"      rule {m['rule_id']} ({m['family']})" + (f"; supporting criteria present: {met} of {tot}" if tot else ""))
                out += _criteria(m, snap)
                if m["not_measured"]:
                    out.append(f"      not measured in this panel: {', '.join(m['not_measured'])}")
                out.append(f"      limitations: {m['limitations']}")
                out.append(f"      sources: {', '.join(m['refs'])}")
            out.append("")
    out.append(NOTICE_FULL)
    return "\n".join(out)


def format_markdown(snap: dict, patient: str | None = None, visit: str | None = None) -> str:
    out = [f"> **{NOTICE_FULL}**", "", f"*{NON_AFFILIATION}*", ""]
    for pid, recs in snap["patients"].items():
        if patient and pid != patient:
            continue
        for r in recs:
            if visit and r["date"] != visit:
                continue
            out += [f"## {pid} (synthetic; {r['sex']}, age {r['age']}) - visit {r['date']}", ""]
            out += ["| Analyte | Value | Reference range | Status |", "|---|---|---|---|"]
            for code, a in r["flags"].items():
                m = snap["analytes"][code]
                out.append(f"| {m['name']} | {a['value']:.{m['decimals']}f} {m['unit']} | {a['low']:g}-{a['high']:g} | {a['status']} |")
            out += ["", "### Candidate patterns", ""]
            if not r["matches"]:
                out.append("No candidate patterns matched the rule table (this says nothing about health).")
            for m in r["matches"]:
                out += [f"**{m['wording']}**", "", f"* Rule `{m['rule_id']}` ({m['family']})" + (f"; supporting criteria present: "
                        f"{m['supporting_met']} of {m['supporting_total']}" if m['supporting_total'] else "")]
                out += [f"* {line.strip()}" for line in _criteria(m, snap)]
                out += [f"* Limitations: {m['limitations']}", f"* Sources: {', '.join(m['refs'])}", ""]
            out.append("")
    out += ["---", f"**{NOTICE_FULL}**", ""]
    return "\n".join(out)
