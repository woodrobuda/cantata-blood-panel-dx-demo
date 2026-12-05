// Copyright 2026 Roy Woods. Apache-2.0. Renders only via textContent / SVG attributes (no HTML-string injection).
(async function () {
  const NS = "http://www.w3.org/2000/svg";
  const state = await (await fetch("/api/state")).json();
  const $ = (id) => document.getElementById(id);
  $("notice").textContent = state.notice;
  $("nonaff").textContent = state.non_affiliation;
  const pSel = $("patient"), vSel = $("visit");
  const el = (tag, text, cls) => { const e = document.createElement(tag); if (text != null) e.textContent = text; if (cls) e.className = cls; return e; };
  const svg = (tag, attrs) => { const e = document.createElementNS(NS, tag); for (const k in attrs) e.setAttribute(k, attrs[k]); return e; };
  const first = (s) => s.split(" ")[0];
  const fmt = (v, m) => v.toFixed(m.decimals);

  function rangeBar(a) {
    const W = 160, H = 16, lo = -0.5, hi = 1.5;
    const x = (p) => Math.max(0, Math.min(W, ((p - lo) / (hi - lo)) * W));
    const s = svg("svg", { width: W, height: H, viewBox: `0 0 ${W} ${H}`, role: "img", "aria-label": a.status });
    s.appendChild(svg("rect", { class: "track", x: 0, y: 5, width: W, height: 6 }));
    s.appendChild(svg("rect", { class: "band", x: x(0), y: 3, width: x(1) - x(0), height: 10 }));
    s.appendChild(svg("circle", { class: "mk-" + first(a.status), cx: x(a.pos), cy: 8, r: 5 }));
    return s;
  }
  function critList(items, title, rec) {
    if (!items.length) return null;
    const box = el("div"); box.appendChild(el("div", title, "small"));
    const ul = el("ul");
    for (const c of items) {
      let t = c.criterion;
      if (c.met === null) t += " - not measured";
      else { const m = state.analytes[c.code]; t += ` - this visit: ${fmt(c.value, m)} ${m.unit} (range ${c.low}-${c.high}), ${c.met ? "met" : "not met"}`; }
      ul.appendChild(el("li", t, c.met ? "met" : "unmet"));
    }
    box.appendChild(ul); return box;
  }
  function renderPatterns(r) {
    const root = $("patterns"); root.textContent = "";
    if (!r.matches.length) { root.appendChild(el("p", "No candidate patterns matched the rule table. This says nothing about anyone's health.")); return; }
    for (const m of r.matches) {
      const card = el("div", null, "card");
      card.appendChild(el("h3", m.wording));
      card.appendChild(el("div", `Rule ${m.rule_id} (${m.family}).` + (m.supporting_total ? ` Supporting criteria also present: ${m.supporting_met} of ${m.supporting_total}.` : ""), "small"));
      for (const [items, title] of [[m.required, "Required criteria"], [m.any_of, "At least one of"], [m.supporting, "Supporting criteria"]]) {
        const b = critList(items, title); if (b) card.appendChild(b);
      }
      if (m.not_measured.length) card.appendChild(el("div", "Not measured in this panel: " + m.not_measured.join(", "), "small"));
      card.appendChild(el("div", "Limitations: " + m.limitations, "small"));
      const d = el("details"); d.appendChild(el("summary", "Public sources: " + m.refs.join(", ")));
      const ul = el("ul"); m.refs.forEach((k) => ul.appendChild(el("li", state.references[k]))); d.appendChild(ul); card.appendChild(d);
      root.appendChild(card);
    }
  }
  function render() {
    const recs = state.patients[pSel.value], r = recs[Number(vSel.value)];
    const c = r.counts, sum = $("summary"); sum.textContent = "";
    sum.appendChild(el("strong", `${pSel.value} (fictional; ${r.sex}, age ${r.age}), visit ${r.date}: `));
    sum.appendChild(document.createTextNode(`${c["below range"]} below range, ${c["within range"]} within range, ${c["above range"]} above range. `));
    sum.appendChild(el("em", "Comparison with illustrative ranges plus teaching rules; not an interpretation."));
    renderPatterns(r);
    const tb = document.querySelector("#panel tbody"); tb.textContent = ""; let group = null;
    for (const code in r.flags) {
      const a = r.flags[code], m = state.analytes[code];
      if (m.group !== group) { group = m.group; const g = el("tr", null, "group"); const td = el("td", group); td.colSpan = 4; g.appendChild(td); tb.appendChild(g); }
      const tr = document.createElement("tr");
      tr.appendChild(el("td", m.name + (m.derived ? " (derived)" : "")));
      tr.appendChild(el("td", `${fmt(a.value, m)} ${m.unit}`));
      const pb = el("td"); pb.appendChild(rangeBar(a)); pb.appendChild(el("div", `range ${a.low}-${a.high}`, "near")); tr.appendChild(pb);
      const st = el("td", a.status, first(a.status)); if (a.near_edge) st.appendChild(el("div", "near edge of range", "near")); tr.appendChild(st);
      tb.appendChild(tr);
    }
    const ex = $("exports"); ex.textContent = "";
    for (const ext of ["md", "txt"]) { const a = el("a", "report." + ext); a.href = `/report/${encodeURIComponent(pSel.value)}.${ext}`; ex.appendChild(a); }
  }
  function fillVisits() {
    vSel.textContent = "";
    state.patients[pSel.value].forEach((r, i) => { const o = el("option", r.date); o.value = i; vSel.appendChild(o); });
    vSel.value = state.patients[pSel.value].length - 1; render();
  }
  Object.keys(state.patients).forEach((p) => { const o = el("option", p); o.value = p; pSel.appendChild(o); });
  pSel.addEventListener("change", fillVisits); vSel.addEventListener("change", render);
  fillVisits();
})();
