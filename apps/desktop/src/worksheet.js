// Provenance: OpenAI Codex (GPT-6, runtime model ID unavailable), last edited 2026-12-10 22:55 IST by Google Gemini (runtime model ID unavailable).
// Worksheet form and trace presentation adapted from the approved desktop prototype.
import { invoke } from "@tauri-apps/api/core";
import CivKitMath from "./equations";
import reference from "./reference-examples.json";
import "./worksheet.css";

const main = document.getElementById("worksheet-screen");
const $ = (selector, root = main) => root.querySelector(selector);
let catalogue;
let CAT = [];
let byId = new Map();
let reportActivity = () => ({ finish() {} });
let reportValue = () => {};
export const EARTHWORK = "quantities.earthwork.average_end_area";

export function loadCalculations() {
  if (!catalogue) catalogue = invoke("calculations").catch(error => { catalogue = undefined; throw error; });
  return catalogue;
}

export function clearWorksheets() {
  calcState.clear();
  delete main.dataset.calculation;
  main.replaceChildren();
  worksheetRequest++;
}

let worksheetRequest = 0;

export async function openWorksheet(id = EARTHWORK, { reset = false, beginWork, holdValue, saved = null } = {}) {
  const request = ++worksheetRequest;
  reportActivity = beginWork ?? reportActivity;
  reportValue = holdValue ?? reportValue;
  try {
    CAT = await loadCalculations();
    if (request !== worksheetRequest) return;
    byId = new Map(CAT.map(descriptor => [descriptor.id, descriptor]));
    if (reset) {
      calcState.delete(id);
      reportValue(id, null);
    }
    if (saved) {
      const descriptor = byId.get(id);
      if (!descriptor || descriptor.version !== saved.response.version) {
        delete main.dataset.calculation;
        reportValue(id, calculationValue("Saved calculation", saved.response));
        main.innerHTML = `<section class="panel"><h1 tabindex="-1">Saved calculation</h1><p>${esc(id)}</p>
          <p>The original worksheet version is unavailable. This is the stored result.</p><pre class="saved-json">${esc(JSON.stringify(saved.response, null, 2))}</pre></section>`;
        main.querySelector("h1").focus();
        return;
      }
      calcState.set(id, {
        form: formFromRequest(descriptor, saved.request),
        result: { request: saved.request, response: saved.response, saved: true },
        scenario: null,
      });
    }
    renderCalc(byId.has(id) ? id : EARTHWORK);
    if (!main.hidden) main.querySelector("h1")?.focus();
  } catch (error) {
    if (request === worksheetRequest) main.textContent = `Could not load calculations. ${String(error)}`;
  }
}

const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
// ---------- formatting ----------
const SUP = { "2": "²", "3": "³", "4": "⁴", "-1": "⁻¹" };
function unitText(u) {
  if (!u) return "";
  return u.replace(/\^(-?\d)/g, (_, p) => SUP[p] ?? `^${p}`).replace(/\*/g, "·");
}
function num(v, opts = {}) {
  if (v === null || v === undefined) return "—";
  if (typeof v !== "number") return esc(v);
  if (v === 0) return "0";
  const a = Math.abs(v);
  let digits;
  if (Math.abs(v - Math.round(v)) < 1e-9 * Math.max(1, a)) digits = 0;
  else if (a >= 1000) digits = 1;
  else if (a >= 1) digits = 3;
  else digits = Math.min(6, 3 - Math.floor(Math.log10(a)));
  if (opts.digits !== undefined) digits = opts.digits;
  const s = v.toLocaleString("en-US", { minimumFractionDigits: 0, maximumFractionDigits: digits });
  return s.replace(/^-/, "−");
}
const full = (v) => (typeof v === "number" ? String(v) : "");
const words = (name) => name.replace(/_/g, " ");
const prose = (s) => CivKitMath.proseHtml(s); // `code` spans and typeset equations (equations.js)

// Unit choices by base unit. The engine converts any unit of the right dimension; these are the likely ones.
const UNIT_CHOICES = {
  "m": ["m", "mm", "cm", "km", "ft", "in", "yd"],
  "m^2": ["m^2", "mm^2", "ft^2", "ha", "acre"],
  "m^3": ["m^3", "ft^3", "yd^3"],
  "m^4": ["mm^4", "m^4", "in^4"],
  "m/s": ["m/s", "ft/s"],
  "m^2/s": ["m^2/s", "mm^2/s", "cm^2/s", "ft^2/s", "in^2/s"],
  "m^3/s": ["m^3/s", "L/s", "ft^3/s", "gal_us/min", "gal_imp/min"],
  "N": ["kN", "N", "kip", "lbf"],
  "N/m": ["kN/m", "N/m", "kip/ft"],
  "N*m": ["kN*m", "N*m", "MN*m", "kip*ft", "lbf*ft", "lbf*in"],
  "Pa": ["GPa", "MPa", "kPa", "Pa", "psi", "ksi"],
  "rad": ["deg", "rad", "grad"],
};
function unitChoices(spec) {
  const base = spec.si_unit;
  const list = UNIT_CHOICES[base] ? [...UNIT_CHOICES[base]] : [];
  const d = spec.display_unit || base;
  if (d && !list.includes(d)) list.unshift(d);
  return list;
}
function domainHint(spec) {
  const d = spec.domain;
  if (!d) return "";
  const parts = [];
  if (d.min) parts.push(`${d.min.inclusive ? "≥" : ">"} ${d.min.value}`);
  if (d.max) parts.push(`${d.max.inclusive ? "≤" : "<"} ${d.max.value}`);
  return parts.join(" and ");
}

const ICON = {
  folder: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/></svg>',
  plus: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M12 5v14M5 12h14"/></svg>',
  sheet: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><path d="M6 3h9l4 4v14H6z"/><path d="M9 12h7M9 16h7M14 3v5h5"/></svg>',
  chev: '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="m9 6 6 6-6 6"/></svg>',
  warn: '<svg class="glyph" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round" aria-hidden="true"><path d="M12 3 2 20h20z"/><path d="M12 10v4M12 17v.5"/></svg>',
  error: '<svg class="glyph" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="M12 7v6M12 16v.5" stroke-linecap="round"/></svg>',
  info: '<svg class="glyph" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="M12 11v6M12 7.5v.5" stroke-linecap="round"/></svg>',
  calc: '<svg class="glyph" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M12 6v6l4 2"/><circle cx="12" cy="12" r="9"/></svg>',
  x: '<svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M6 6l12 12M18 6 6 18"/></svg>',
  flag: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><path d="M5 21V4h11l-2 4 2 4H5"/></svg>',
};

let noticeTimer;
function notice(text) {
  const n = document.getElementById("app-notice");
  n.textContent = text;
  n.classList.add("show");
  clearTimeout(noticeTimer);
  noticeTimer = setTimeout(() => n.classList.remove("show"), 3800);
}

const RUNS = reference.examples;
const runsFor = (id) => RUNS.filter((r) => r.request.id === id);
const LEGACY_REVIEWED_IDS = new Set([
  "quantities.earthwork.average_end_area",
  "fluids.open_channel.manning_trapezoidal",
  "surveying.traverse.compass_rule",
  "surveying.levelling.height_of_instrument",
  "surveying.levelling.rise_and_fall",
  "surveying.levelling.closure_adjustment",
]);
const HUMAN_REVIEWED_IDS = new Set([
  ...LEGACY_REVIEWED_IDS,
  "structural.beam.simply_supported",
  "fluids.open_channel.manning_normal_depth",
  "quantities.earthwork.prismoidal",
  "transportation.roadway.parabolic_vertical_curve",
  "fluids.pipe.darcy_weisbach_head_loss",
  "structural.beam.cantilever",
  "structural.beam.overhanging",
  "structural.beam.fixed_ended",
  "structural.beam.continuous",
]);

export function reviewMeta(id) {
  if (!HUMAN_REVIEWED_IDS.has(id)) {
    return {
      pillClass: "caution",
      badge: "Pending human review",
      detail: "Automated reference checks pass; awaiting human engineering review",
    };
  }
  if (LEGACY_REVIEWED_IDS.has(id)) {
    return {
      pillClass: "ok",
      badge: "Human-reviewed",
      detail: "Human engineering review completed 2026-11-29 (C1–C9)",
    };
  }
  if (id === "structural.beam.simply_supported") {
    return {
      pillClass: "ok",
      badge: "Human-reviewed",
      detail: "C6–C8 reviewed 2026-11-29; C10 maxima reviewed 2026-12-16",
    };
  }
  if (id === "structural.beam.overhanging") {
    return {
      pillClass: "ok",
      badge: "Human-reviewed",
      detail: "Human engineering review completed 2026-12-16; N-1 support-load fix applied",
    };
  }
  return {
    pillClass: "ok",
    badge: "Human-reviewed",
    detail: "Human engineering review completed 2026-12-16",
  };
}

const SCENARIO_LABEL = {
  "c1-edited": "C1 edited: 100 m area 19 → 25 m²",
  "c1-us-units": "C1 in feet, volumes in yd³",
  "err-not-increasing": "Error: repeated chainage",
  "err-wrong-unit": "Error: area entered in m",
  "err-missing-method": "Error: no method, negative area",
  "manning_normal_depth:hds4-ex4-2-inverse": "HDS-4 Ex.4.2 inverse",
  "prismoidal:usda-lagoon-example-1": "USDA Lagoon Ex.1",
  "vertical_curve:fhwa-hif-22034-ex3-3": "FHWA Ex.3.3–3.4",
  "pipe_head_loss:usda-neh-example-4-7": "USDA NEH Ex.4-7",
  "simply_supported:dupen-ch11-ex3-combined": "C10 · Dupen Ch.11 Ex.3",
  "cantilever:udoeyo-ex4-2": "C11 · Udoeyo Ex.4.2",
  "cantilever:udoeyo-ex7-11": "C12 · Udoeyo Ex.7.11",
  "overhanging:udoeyo-ex4-4": "C13 · Udoeyo Ex.4.4",
  "overhanging:tip-deflection": "C14 · Tip deflection",
  "fixed_ended:udoeyo-ex11-1-udl": "C15 · Udoeyo Ex.11.1 UDL",
  "fixed_ended:udoeyo-ex11-3-offcenter": "C16 · Udoeyo Ex.11.3 point",
  "fixed_ended:mit-ocw-combined": "C17 · MIT 2.080J combined",
  "continuous:udoeyo-ex10-4": "C18 · Udoeyo Ex.10.4",
  "continuous:udoeyo-ex11-1": "C19 · Udoeyo Ex.11.1",
  "continuous:udoeyo-ex12-2": "C20 · Udoeyo Ex.12.2",
};
const isError = (resp) => !!(resp.error || resp.errors);
const errorsOf = (resp) => (resp.errors ? resp.errors : resp.error ? [resp.error] : []);
function scenarioLabel(run) {
  if (SCENARIO_LABEL[run.key]) return SCENARIO_LABEL[run.key];
  const m = /case (C\d+)/.exec(run.title || "");
  return (m ? `${m[1]} · ` : "Reference · ") + run.key.split(":").pop();
}

// ---------- calculation state (in memory only) ----------
const calcState = new Map(); // id -> { form, result: {run|null, request, response}, scenario }

function blankForm(d) {
  const form = { scalar: {}, choice: {}, groups: {}, outUnits: {} };
  for (const i of d.inputs) {
    if (i.kind === "choice") form.choice[i.name] = i.default ?? null;
    else if (i.kind === "list") {
      const g = i.group || i.name;
      form.groups[g] ??= { rows: [], units: {} };
      form.groups[g].units[i.name] = i.display_unit || i.si_unit || null;
    } else form.scalar[i.name] = { value: "", placeholder: i.default != null ? String(i.default) : "", unit: i.display_unit || i.si_unit || null };
  }
  for (const g of Object.keys(form.groups)) {
    const min = (d.groups || []).find((x) => x.name === g)?.min_len ?? 2;
    for (let k = 0; k < min; k++) form.groups[g].rows.push({});
  }
  for (const o of d.outputs) if (o.display_unit) form.outUnits[o.name] = o.display_unit;
  return form;
}
function formFromRequest(d, req) {
  const form = blankForm(d);
  const reqInputs = req.inputs && typeof req.inputs === "object" ? req.inputs : {};
  for (const i of d.inputs) {
    const v = Object.hasOwn(reqInputs, i.name) ? reqInputs[i.name] : undefined;
    if (i.kind === "choice") form.choice[i.name] = v ? v.value : null;
    else if (i.kind === "list") {
      const g = form.groups[i.group || i.name];
      if (!v) continue;
      g.units[i.name] = v.unit ?? g.units[i.name];
      v.value.forEach((x, k) => { (g.rows[k] ??= {})[i.name] = String(x); });
    } else if (v) form.scalar[i.name] = { ...form.scalar[i.name], value: String(v.value), unit: v.unit ?? form.scalar[i.name].unit };
  }
  for (const [o, u] of Object.entries(req.output_units || {})) form.outUnits[o] = u;
  return form;
}
const toNumber = (s) => (s === "" || s === undefined ? undefined : isNaN(Number(s)) ? s : Number(s));
function requestFromForm(d, form) {
  const inputs = {};
  for (const i of d.inputs) {
    if (i.kind === "choice") { if (form.choice[i.name]) inputs[i.name] = { value: form.choice[i.name] }; continue; }
    if (i.kind === "list") {
      const g = form.groups[i.group || i.name];
      const vals = g.rows.map((r) => toNumber(r[i.name]));
      if (vals.every((x) => x === undefined)) continue;
      inputs[i.name] = { value: vals.map((x) => (x === undefined ? null : x)) };
      if (g.units[i.name]) inputs[i.name].unit = g.units[i.name];
      continue;
    }
    const s = form.scalar[i.name];
    if (s.value === "") continue;
    inputs[i.name] = { value: toNumber(s.value) };
    if (s.unit) inputs[i.name].unit = s.unit;
  }
  const req = { id: d.id, version: d.version, inputs };
  const outUnits = {};
  for (const o of d.outputs) if (form.outUnits[o.name] && form.outUnits[o.name] !== o.display_unit) outUnits[o.name] = form.outUnits[o.name];
  if (Object.keys(outUnits).length) req.output_units = outUnits;
  return req;
}
function canon(x) {
  if (Array.isArray(x)) return x.map(canon);
  if (x && typeof x === "object") return Object.fromEntries(Object.keys(x).sort().map((k) => [k, canon(x[k])]));
  return x;
}
const sameRequest = (a, b) => JSON.stringify(canon({ i: a.inputs, o: a.output_units || {} })) === JSON.stringify(canon({ i: b.inputs, o: b.output_units || {} }));

function stateFor(id) {
  if (!calcState.has(id)) {
    const d = byId.get(id);
    const first = runsFor(id).find((r) => !r.refused);
    calcState.set(id, first
      ? { form: formFromRequest(d, first.request), result: null, scenario: first.key, initial: true }
      : { form: blankForm(d), result: null, scenario: null });
  }
  return calcState.get(id);
}

function renderCalc(id) {
  const d = byId.get(id);
  if (!d) return;
  const st = stateFor(id);
  main.dataset.calculation = id;
  const isEarthwork = id === EARTHWORK;
  const domains = new Map();
  for (const c of CAT) {
    const dom = c.id.split(".")[0];
    if (!domains.has(dom)) domains.set(dom, []);
    domains.get(dom).push(c);
  }
  const review = reviewMeta(id);
  const currentRun = runsFor(id).find((r) => r.key === st.scenario);
  main.innerHTML = `
    <div class="page-head">
      <div class="grow">
        <p class="eyebrow">Calculations / ${esc(id.split(".")[0])}</p>
        <h1 id="h-calc" tabindex="-1">${esc(isEarthwork ? "Earthwork volume" : worksheetTitle(d.title))}</h1>
        <div class="sub-meta">
          <p class="sub">${isEarthwork ? "Average end area" : esc(d.title)}${currentRun && !currentRun.refused ? ` · ${esc(scenarioLabel(currentRun))}` : ""}</p>
          <span class="pill ${review.pillClass}" title="${esc(review.detail)}">${esc(review.badge)}</span>
        </div>
      </div>
      ${isEarthwork ? '<button class="btn" id="edit-areas" type="button" aria-haspopup="dialog">Edit areas</button>' : ""}
    </div>
    <div class="calc-layout">
      <aside class="panel catalogue" aria-label="Calculations">
        <nav>${[...domains.entries()].map(([dom, list]) => `<div class="domain">${esc(dom)}</div>` + list.map((c) =>
          `<a href="#calc/${encodeURIComponent(c.id)}" data-worksheet="${esc(c.id)}" ${c.id === id ? 'aria-current="page"' : ""}>${esc(worksheetTitle(c.title))}</a>`).join("")).join("")}</nav>
      </aside>
      <section class="panel" aria-labelledby="h-inputs">
        <h2 id="h-inputs">${isEarthwork ? "Station inputs" : "Inputs"}</h2>
        <form id="calc-form" novalidate>
          <div id="fields"></div>
          ${isEarthwork ? '<div id="earthwork-profile"></div>' : ""}
          <details id="out-units"><summary>Result units <span class="count">optional</span></summary><div id="out-unit-fields"></div></details>
        </form>
        <details><summary>Sample scenarios</summary>
          <div class="scenarios" role="group" aria-label="Sample scenarios">
            ${runsFor(id).map((r) => `<button type="button" class="chip ${r.refused ? "err" : ""}" data-scenario="${esc(r.key)}" aria-pressed="${st.scenario === r.key}" title="${esc(r.title || r.key)}">${esc(scenarioLabel(r))}</button>`).join("")}
            <button type="button" class="chip" data-scenario="" aria-pressed="false">Clear form</button>
          </div>
        </details>
        <details><summary>Method</summary><p class="summary">${prose(d.summary)}</p></details>
        ${equationsBlock(id)}
      </section>
      <section class="panel result" aria-labelledby="h-result">
        <div id="result" aria-live="polite"></div>
        <div class="actions"><button class="btn primary" type="submit" form="calc-form" ${st.pending ? "disabled" : ""}>Calculate</button></div>
      </section>
    </div>`;
  renderFields(d, st);
  renderResult(d, st);
  if (isEarthwork) $("#edit-areas").addEventListener("click", () => editAreas(d, st));
  main.querySelector(".scenarios").addEventListener("click", (e) => {
    const b = e.target.closest("[data-scenario]");
    if (!b) return;
    st.pending = undefined;
    const run = RUNS.find((r) => r.key === b.dataset.scenario);
    if (run) {
      st.form = formFromRequest(d, run.request);
      st.result = null;
      st.initial = true;
      st.scenario = run.key;
      notice("Reference inputs loaded.");
    } else {
      st.form = blankForm(d); st.result = null; st.scenario = null;
      notice("Form cleared.");
    }
    renderCalc(id);
  });
  $("#calc-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    if (st.pending) return;
    const submission = Symbol();
    st.pending = submission;
    const req = requestFromForm(d, st.form);
    const btn = e.submitter || $('button[form="calc-form"]');
    btn.disabled = true;
    const box = $("#result");
    box.setAttribute("aria-busy", "true");
    box.querySelector(".panel-head")?.insertAdjacentHTML("afterend", `<div class="state-banner note" id="busy">${ICON.calc}<div><strong>Calculating…</strong>The local engine is checking the inputs.</div></div>`);
    const run = runsFor(id).find((example) => sameRequest(example.request, req));
    const title = isEarthwork ? "Earthwork volume" : worksheetTitle(d.title);
    const { finish } = reportActivity(`Calculating ${title}`);
    reportValue(id, null);
    let response;
    let responseHistoryWarning;
    try {
      const result = await invoke("calculate", {
        request: JSON.stringify(req),
        saveToHistory: Boolean(e.submitter),
      });
      response = JSON.parse(result.response);
      if (result.history_warning) responseHistoryWarning = result.history_warning;
    } catch (error) {
      response = { error: { code: "ENGINE_UNAVAILABLE", message: String(error) } };
    }
    let failure;
    try {
      if (calcState.get(id) !== st || st.pending !== submission) return;
      st.pending = undefined;
      st.result = { run, request: req, response };
      st.scenario = run?.key ?? null;
      if (isError(response) && sameRequest(req, requestFromForm(d, st.form))) failure = "Calculation refused";
      if (main.dataset.calculation !== id) {
        updateHeldValue(d, st);
        return;
      }
      $("#result").removeAttribute("aria-busy");
      $('button[form="calc-form"]').disabled = false;
      for (const b of main.querySelectorAll(".scenarios .chip")) {
        b.setAttribute("aria-pressed", String(Boolean(run) && b.dataset.scenario === st.scenario));
      }
      const activeId = document.activeElement?.id;
      renderFields(d, st);
      renderResult(d, st);
      if (activeId && !main.hidden) document.getElementById(activeId)?.focus();
      notice(isError(response) ? "Not calculated: see the errors." :
        responseHistoryWarning ? `Calculated. History could not be saved. ${responseHistoryWarning}` : "Calculated.");
    } finally {
      finish(failure);
    }
  });
  if (st.initial) {
    st.initial = false;
    $("#calc-form").requestSubmit();
  }
}
// The equations this calculation's trace uses, typeset. Taken from the sample runs' traces (equations.js).
function equationsBlock(id) {
  const traces = reference.equations[id] || [];
  const eqs = CivKitMath.methodEquations(traces);
  if (!eqs.length) return "";
  return `<details class="equations"><summary>Equations <span class="count">${eqs.length}, as in the engine's trace</span></summary>
    <ol class="eq-list">${eqs.map((e) => `<li title="Engine text: ${esc(e)}">${CivKitMath.tex2mathml(CivKitMath.TRACE_TEX[e], { display: true })}</li>`).join("")}</ol></details>`;
}
export function worksheetTitle(t, descriptors = CAT) {
  const head = t.split(/[:,]/)[0];
  const shared = descriptors.filter((c) => c.title.split(/[:,]/)[0] === head).length > 1;
  const tail = t.split(":")[1]?.trim();
  return shared && tail ? tail.charAt(0).toUpperCase() + tail.slice(1) : head;
}

function fieldErrors(st) {
  const r = st.result;
  if (!r || !r.response || !isError(r.response) || !sameRequest(r.request, requestFromForm(byId.get(r.request.id), st.form))) return [];
  return errorsOf(r.response);
}

function editAreas(d, st) {
  const stations = st.form.groups.stations;
  const keys = ["cut_areas", "fill_areas"];
  const dialog = document.createElement("dialog");
  dialog.className = "settings-dialog area-dialog";
  dialog.setAttribute("aria-labelledby", "area-title");
  dialog.innerHTML = `<h2 id="area-title">Edit station areas</h2>
    <form>
      ${stations.rows.map((row, index) => `<fieldset>
        <legend>Station ${esc(row.chainages ?? index + 1)} ${esc(row.chainages ? unitText(stations.units.chainages) : "")}</legend>
        ${keys.map(key => `<label>${key === "cut_areas" ? "Cut" : "Fill"} (${esc(unitText(stations.units[key]))})
          <input class="num" required type="number" min="0" step="any" name="${key}-${index}" value="${esc(row[key] ?? "")}"/>
        </label>`).join("")}
      </fieldset>`).join("")}
      <div class="actions">
        <button class="btn" type="button" data-close>Close</button>
        <button class="btn primary" type="submit">Apply</button>
      </div>
    </form>`;
  const form = dialog.querySelector("form");
  form.addEventListener("submit", event => {
    event.preventDefault();
    stations.rows.forEach((row, index) => {
      for (const key of keys) row[key] = form.elements.namedItem(`${key}-${index}`).value;
    });
    renderFields(d, st);
    renderResult(d, st);
    dialog.close();
  });
  dialog.querySelector("[data-close]").addEventListener("click", () => dialog.close());
  dialog.addEventListener("close", () => dialog.remove(), { once: true });
  main.append(dialog);
  dialog.showModal();
}

function renderEarthworkProfile(d, st) {
  if (d.id !== EARTHWORK) return;
  const profile = $("#earthwork-profile");
  const stations = st.form.groups.stations;
  if (!stations) return;
  const { rows, units } = stations;
  const fields = ["chainages", "cut_areas", "fill_areas"];
  const points = rows.map(row => fields.map(key => toNumber(row[key])));
  if (points.length < 2 || points.some((p, i) => p.some(value => !Number.isFinite(value)) || (i > 0 && p[0] <= points[i - 1][0]))) {
    profile.textContent = "";
    return;
  }
  if (units.cut_areas !== units.fill_areas) {
    profile.textContent = "Use the same area unit for cut and fill to see a combined profile.";
    return;
  }
  const first = points[0][0];
  const span = points.at(-1)[0] - first;
  const peak = points.reduce((max, point) => Math.max(max, point[1], point[2]), 1);
  if (!Number.isFinite(span) || points.some(point => point[1] < 0 || point[2] < 0)) {
    profile.textContent = "";
    return;
  }
  const series = index => points.map(point => `${32 + 440 * ((point[0] - first) / span)},${110 - 90 * (point[index] / peak)}`).join(" ");
  profile.innerHTML = `<div class="station-profile">
    <h3>Area profile</h3>
    <svg viewBox="0 0 500 133" role="img" aria-label="Station profile with cut and fill cross-sectional areas">
      <path d="M32 20V110H472" fill="none" stroke="#303a32"/>
      <polyline points="${series(1)}" fill="none" stroke="#9bff69" stroke-width="2"/>
      <polyline points="${series(2)}" fill="none" stroke="#8bc9ff" stroke-width="2" stroke-dasharray="5 3"/>
      <text x="32" y="128">${num(first)}</text><text x="472" y="128" text-anchor="end">${num(points.at(-1)[0])}</text>
    </svg>
    <p class="meta">Station (${esc(unitText(units.chainages))}) · Area (${esc(unitText(units.cut_areas))}) · <span class="profile-cut">Cut</span> · <span class="profile-fill">Fill</span></p>
  </div>`;
}

function renderFields(d, st) {
  const errs = fieldErrors(st);
  const errFor = (name, index) => errs.filter((e) => e.input === name && (index === undefined ? e.index === undefined || e.index === null : e.index === index));
  const errMsg = (list, idBase) => list.map((e, k) => `<div class="field-error" id="${idBase}-err${k}">${ICON.error.replace('class="glyph"', 'width="14" height="14"')}<span><code>${esc(e.code)}</code> ${esc(e.message)}</span></div>`).join("");
  const unitSelect = (spec, cur, attrs) => {
    if (!spec.si_unit && !spec.display_unit) return `<span class="unit fixed" title="Dimensionless">—</span>`;
    return `<select class="unit" ${attrs} aria-label="${esc(words(spec.name))} unit">${unitChoices(spec).map((u) => `<option value="${esc(u)}" ${u === cur ? "selected" : ""}>${esc(unitText(u))}</option>`).join("")}</select>`;
  };
  let html = "";
  const doneGroups = new Set();
  for (const i of d.inputs) {
    if (i.kind === "list") {
      const gName = i.group || i.name;
      if (doneGroups.has(gName)) continue;
      doneGroups.add(gName);
      const gDesc = (d.groups || []).find((g) => g.name === gName);
      const cols = d.inputs.filter((x) => x.kind === "list" && (x.group || x.name) === gName);
      const g = st.form.groups[gName];
      const groupErrs = cols.flatMap((c) => errs.filter((e) => e.input === c.name));
      html += `<div class="group" role="group" aria-labelledby="g-${gName}">
        <div class="group-head"><span class="label mono grow" id="g-${gName}"><strong>${esc(words(gName))}</strong></span>
          <button type="button" class="btn small ghost" data-addrow="${esc(gName)}">${ICON.plus.replace("<svg", '<svg width="16" height="16"')}Add ${esc(gDesc?.item || "row")}</button></div>
        ${gDesc ? `<div class="desc meta" style="margin-bottom:6px">${prose(gDesc.description)}</div>` : ""}
        <table class="grid"><thead><tr><th scope="col">${esc(gDesc?.item || "#")}</th>
          ${cols.map((c) => `<th scope="col" title="${esc(c.description)}">${esc(words(c.name))}${domainHint(c) ? ` <span class="meta">${esc(domainHint(c))}</span>` : ""}<br>${unitSelect(c, g.units[c.name], `data-gunit="${esc(gName)}|${esc(c.name)}"`)}</th>`).join("")}
          <th><span class="sr-only">Remove</span></th></tr></thead>
        <tbody>${g.rows.map((row, k) => `<tr><td class="idx">${k + 1}</td>
          ${cols.map((c) => { const bad = errFor(c.name, k).length > 0; return `<td><input class="num" inputmode="decimal" id="in-${c.name}-${k}" data-cell="${esc(gName)}|${esc(c.name)}|${k}" value="${esc(row[c.name] ?? "")}" aria-label="${esc(words(c.name))}, ${esc(gDesc?.item || "row")} ${k + 1}" ${bad ? 'aria-invalid="true"' : ""}></td>`; }).join("")}
          <td><button type="button" class="icon-btn" data-delrow="${esc(gName)}|${k}" aria-label="Remove ${esc(gDesc?.item || "row")} ${k + 1}" ${g.rows.length <= (gDesc?.min_len ?? 1) ? "disabled" : ""}>${ICON.x}</button></td></tr>`).join("")}
        </tbody></table>
        ${errMsg(groupErrs, `g-${gName}`)}
      </div>`;
      continue;
    }
    const e = errFor(i.name);
    const desc = prose(i.description);
    const reqLabel = i.required ? "required" : /required when /i.test(i.description) ? "conditional" : "optional";
    const hint = [reqLabel, domainHint(i)].filter(Boolean).join(" · ");
    if (i.kind === "choice") {
      html += `<div class="field"><div><span class="label" id="lb-${i.name}">${esc(words(i.name))}</span><div class="desc">${desc}</div><div class="hint">${esc(hint)}${i.required && !i.default ? " · no default" : ""}</div></div>
        <div class="seg" role="radiogroup" aria-labelledby="lb-${i.name}" id="in-${i.name}" ${e.length ? 'aria-invalid="true"' : ""}>
          ${i.choices.map((c) => `<label><input type="radio" name="${esc(i.name)}" value="${esc(c)}" ${st.form.choice[i.name] === c ? "checked" : ""}><span>${esc(words(c))}</span></label>`).join("")}
        </div>${errMsg(e, `f-${i.name}`)}</div>`;
      continue;
    }
    const s = st.form.scalar[i.name];
    html += `<div class="field"><div><label for="in-${i.name}">${esc(words(i.name))}</label><div class="desc">${desc}</div><div class="hint">${esc(hint)}</div></div>
      <div><div class="qty"><input class="num" inputmode="decimal" id="in-${i.name}" data-scalar="${esc(i.name)}" value="${esc(s.value)}" ${s.placeholder ? `placeholder="default ${esc(s.placeholder)}"` : ""} ${e.length ? 'aria-invalid="true"' : ""} ${i.required ? 'aria-required="true"' : ""}>
      ${unitSelect(i, s.unit, `data-sunit="${esc(i.name)}"`)}</div></div>${errMsg(e, `f-${i.name}`)}</div>`;
  }
  $("#fields").innerHTML = html;
  $("#out-unit-fields").innerHTML = d.outputs.filter((o) => o.display_unit).map((o) => `
    <div class="field"><div><span class="label">${esc(words(o.name))}</span><div class="desc">${prose(o.description)}</div></div>
    <div class="qty">${unitSelectOut(o, st.form.outUnits[o.name])}</div></div>`).join("");
  wireFields(d, st);
  renderEarthworkProfile(d, st);
}
function unitSelectOut(o, cur) {
  return `<select class="unit" data-ounit="${esc(o.name)}" aria-label="${esc(words(o.name))} result unit">${unitChoices(o).map((u) => `<option value="${esc(u)}" ${u === cur ? "selected" : ""}>${esc(unitText(u))}</option>`).join("")}</select>`;
}

function wireFields(d, st) {
  const form = $("#calc-form");
  form.oninput = form.onchange = (e) => {
    const t = e.target;
    if (t.dataset.scalar) st.form.scalar[t.dataset.scalar].value = t.value.trim();
    else if (t.dataset.sunit) st.form.scalar[t.dataset.sunit].unit = t.value;
    else if (t.dataset.cell) { const [g, n, k] = t.dataset.cell.split("|"); st.form.groups[g].rows[+k][n] = t.value.trim(); }
    else if (t.dataset.gunit) { const [g, n] = t.dataset.gunit.split("|"); st.form.groups[g].units[n] = t.value; }
    else if (t.dataset.ounit) st.form.outUnits[t.dataset.ounit] = t.value;
    else if (t.type === "radio") st.form.choice[t.name] = t.value;
    else return;
    renderResult(d, st);
    renderEarthworkProfile(d, st);
  };
  form.onclick = (e) => {
    const add = e.target.closest("[data-addrow]");
    const del = e.target.closest("[data-delrow]");
    if (add) { st.form.groups[add.dataset.addrow].rows.push({}); renderFields(d, st); renderResult(d, st); $(`#fields [data-addrow="${add.dataset.addrow}"]`).focus(); }
    if (del) { const [g, k] = del.dataset.delrow.split("|"); st.form.groups[g].rows.splice(+k, 1); renderFields(d, st); renderResult(d, st); }
  };
}

function calculationValue(title, response, order = Object.keys(response?.outputs ?? {})) {
  const outputs = order.flatMap(name => {
    const output = response?.outputs?.[name];
    if (output?.value == null) return [];
    const label = words(name);
    const list = Array.isArray(output.value);
    return [{
      label: label.charAt(0).toUpperCase() + label.slice(1),
      value: list ? JSON.stringify(output.value) : String(output.value),
      unit: output.unit || "",
      list,
    }];
  });
  return outputs.length ? { title, outputs } : null;
}

function updateHeldValue(d, st, stale = st.result && !sameRequest(st.result.request, requestFromForm(d, st.form))) {
  const response = st.result?.response;
  const title = d.id === EARTHWORK ? "Earthwork volume" : worksheetTitle(d.title);
  const value = st.pending || stale || !response || isError(response)
    ? null
    : calculationValue(title, response, d.outputs.map(output => output.name));
  reportValue(d.id, value);
}

function renderResult(d, st) {
  const box = $("#result");
  const r = st.result;
  const head = `<div class="panel-head"><h2 id="h-result" class="grow">${d.id === EARTHWORK ? "Calculation record" : "Result"}</h2>${resultPill(d, st)}</div>`;
  const stale = r && !sameRequest(r.request, requestFromForm(d, st.form));
  updateHeldValue(d, st, stale);
  if (!r) { box.innerHTML = head + `<div class="empty">Choose a sample scenario, or fill in the inputs and press <strong>Calculate</strong>.</div>`; return; }
  if (isError(r.response)) {
    const errs = errorsOf(r.response);
    box.innerHTML = head + `<div class="state-banner error">${ICON.error}<div><strong>Not calculated</strong>
      The engine refused ${errs.length === 1 ? "one input" : `${errs.length} inputs`}. Nothing was computed, so no number is shown.</div></div>
      ${stale ? staleBanner("The inputs changed since this check.") : ""}
      <ul class="err-list">${errs.map((e) => `<li><code>${esc(e.code)}</code><span>${esc(e.message)}</span>
        <span class="where">${esc(e.input || "")}${e.index != null ? `[${e.index}]` : ""}</span>
        ${e.input ? `<button type="button" data-focus="${esc(e.input)}${e.index != null ? `-${e.index}` : ""}">Go to the input</button>` : ""}</li>`).join("")}</ul>
      ${provenance(d, r)}`;
    box.querySelectorAll("[data-focus]").forEach((b) => b.addEventListener("click", () => {
      const el = document.getElementById(`in-${b.dataset.focus}`);
      if (el) { el.scrollIntoView({ block: "center" }); (el.matches("input,select") ? el : el.querySelector("input"))?.focus(); }
    }));
    return;
  }
  const resp = r.response;
  const outs = d.outputs;
  const scalars = outs.filter((o) => o.kind !== "list" && resp.outputs[o.name]);
  const lists = outs.filter((o) => o.kind === "list" && resp.outputs[o.name]);
  const traceItems = resp.trace;
  box.innerHTML = head + `
    ${stale ? staleBanner("Inputs changed: calculate again. The numbers below are the previous result.") : ""}
    <div class="${stale ? "stale-result" : ""}">
      <div class="tiles">${scalars.map((o) => { const q = resp.outputs[o.name]; return `<div class="tile"><div class="k">${esc(words(o.name))}</div>
        <div class="v" title="${esc(full(q.value))} ${esc(q.unit || "")}">${num(q.value)}<small>${esc(unitText(q.unit))}</small></div></div>`; }).join("")}</div>
      <h3 class="mt">Warnings</h3>
      ${resp.warnings.length
        ? resp.warnings.map((w) => `<div class="state-banner stale">${ICON.warn}<div><strong>${esc(w.code)} · ${esc(w.level)}</strong>${esc(w.message)}</div></div>`).join("")
        : `<p class="meta" style="margin:0">None for this result.</p>`}
      ${lists.length ? listTable(d, r, lists) : ""}
      <details open><summary>Trace (SI) <span class="count">${traceItems.length} steps</span></summary>
        <ol class="trace">${traceItems.map((t) => `<li ${t.item ? `data-item="${esc(`${t.item.label || "item"}:${t.item.index}`)}"` : ""}><span class="step">${CivKitMath.traceStepHtml(t.step)}</span>
          <span class="val">${t.choice !== undefined ? `<span class="choice">${esc(words(t.choice))}</span>` : `<span title="${esc(full(t.value))}">${num(t.value)}</span> ${esc(unitText(t.unit))}`}</span></li>`).join("")}</ol>
      </details>
      <details><summary>Assumptions <span class="count">${resp.assumptions.length}</span></summary><ul class="plain">${resp.assumptions.map((a) => `<li>${prose(a)}</li>`).join("")}</ul></details>
      <details><summary>Full values <span class="count">unrounded</span></summary>
        <p class="meta" style="margin:10px 0 6px">The tiles and tables round for display only. These are the engine's values.</p>
        <table class="data"><tbody>${Object.entries(resp.outputs).map(([k, q]) => `<tr><td>${esc(words(k))}</td>
          <td style="white-space:normal;overflow-wrap:anywhere">${esc(JSON.stringify(q.value))}</td><td>${esc(unitText(q.unit))}</td></tr>`).join("")}</tbody></table>
        <button type="button" class="btn small mt" id="copy-json">Copy result as JSON</button>
      </details>
      <details><summary>References <span class="count">${resp.references.length}</span></summary><ul class="plain">${resp.references.map((a) => `<li>${esc(a)}</li>`).join("")}</ul></details>
      ${provenance(d, r)}
      <p class="meta mt">CivKit results support, and do not replace, the judgement of a qualified engineer.</p>
    </div>`;
  $("#copy-json", box)?.addEventListener("click", async () => {
    try { await navigator.clipboard.writeText(JSON.stringify(resp, null, 2)); notice("Full result copied as JSON."); }
    catch { notice("Copy is not available here."); }
  });
  // Link trace steps and table rows for the same item.
  const hl = (k, on) => box.querySelectorAll(`[data-item="${k}"]`).forEach((el) => el.classList.toggle("hl", on));
  box.querySelectorAll("[data-item]").forEach((el) => {
    el.addEventListener("mouseenter", () => hl(el.dataset.item, true));
    el.addEventListener("mouseleave", () => hl(el.dataset.item, false));
  });
}
function resultPill(d, st) {
  const r = st.result;
  if (!r) return "";
  if (!sameRequest(r.request, requestFromForm(d, st.form))) return `<span class="pill caution">Stale</span>`;
  if (isError(r.response)) return `<span class="pill error">Refused</span>`;
  return r.response.warnings.length ? `<span class="pill caution">${r.response.warnings.length} warning${r.response.warnings.length > 1 ? "s" : ""}</span>` : `<span class="pill ok">Calculated</span>`;
}
const staleBanner = (text) => `<div class="state-banner stale">${ICON.calc}<div><strong>Previous result</strong>${esc(text)}</div></div>`;
function provenance(d, r) {
  const v = r.response.civkit_version;
  const review = reviewMeta(d.id);
  return `<div class="prov"><span>${esc(d.id)} v${d.version}</span><span>engine ${esc(v)}</span><span>${esc(review.badge)}</span>${r.saved ? "<span>Saved result</span>" : ""}${r.run ? `<span title="${esc(r.run.title || "")}">sample: ${esc(r.run.source || r.run.key)}</span>` : ""}</div>`;
}
function listTable(d, r, lists) {
  const groups = new Map();
  for (const o of lists) {
    const l = o.length || {};
    const k = `${l.group || ""}|${l.offset ?? 0}|${l.item || "item"}`;
    if (!groups.has(k)) groups.set(k, { len: l, cols: [] });
    groups.get(k).cols.push(o);
  }
  return [...groups.values()].map(({ len, cols }) => {
    const n = r.response.outputs[cols[0].name].value.length;
    const gIn = d.inputs.filter((i) => i.kind === "list" && i.group === len.group);
    const keyCol = len.offset === -1 || len.offset === 0 ? gIn[0] : null;
    const keyVals = keyCol ? r.request.inputs[keyCol.name] : null;
    const label = (k) => {
      if (!keyVals) return String(k + 1);
      const u = unitText(keyVals.unit);
      const at = (j) => `${num(keyVals.value[j])}${u ? " " + u : ""}`;
      return len.offset === -1 ? `${at(k)} – ${at(k + 1)}` : at(k);
    };
    return `<h3 class="mt">By ${esc(len.item || "item")}</h3>
      <div style="overflow-x:auto"><table class="data"><thead><tr><th scope="col">${esc(len.item || "#")}${keyCol ? `<span class="unit-h">${esc(words(keyCol.name))}</span>` : ""}</th>
        ${cols.map((o) => `<th scope="col">${esc(words(o.name))}<span class="unit-h">${esc(unitText(r.response.outputs[o.name].unit))}</span></th>`).join("")}</tr></thead>
      <tbody>${Array.from({ length: n }, (_, k) => `<tr data-item="${esc(`${len.item || "item"}:${k}`)}"><td>${k + 1}${keyCol ? ` <span class="meta">${esc(label(k))}</span>` : ""}</td>
        ${cols.map((o) => { const v = r.response.outputs[o.name].value[k]; return `<td class="${v === null ? "dim" : ""}" title="${esc(full(v))}">${num(v)}</td>`; }).join("")}</tr>`).join("")}</tbody></table></div>`;
  }).join("");
}
