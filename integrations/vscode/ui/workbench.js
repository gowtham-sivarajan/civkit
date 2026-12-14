// Provenance: OpenAI Codex (GPT-6, runtime model ID unavailable), last edited 2026-12-10 22:50 IST by Google Gemini (runtime model ID unavailable).
const earthwork = "quantities.earthwork.average_end_area";
const closure = "surveying.levelling.closure_adjustment";
const titles = {
  [earthwork]: "Earthwork volume",
  [closure]: "Levelling closure",
  "fluids.open_channel.manning_normal_depth": "Trapezoidal channel normal depth",
  "fluids.open_channel.manning_trapezoidal": "Trapezoidal channel flow",
  "fluids.pipe.darcy_weisbach_head_loss": "Single-pipe head loss",
  "quantities.earthwork.prismoidal": "Prismoidal earthwork volume",
  "structural.beam.cantilever": "Cantilever beam",
  "structural.beam.continuous": "Continuous multi-span beam",
  "structural.beam.fixed_ended": "Fixed-ended beam",
  "structural.beam.overhanging": "Overhanging beam",
  "structural.beam.simply_supported": "Simply supported beam",
  "surveying.levelling.height_of_instrument": "Height-of-instrument levelling",
  "surveying.levelling.rise_and_fall": "Rise-and-fall levelling",
  "surveying.traverse.compass_rule": "Closed traverse",
  "transportation.roadway.parabolic_vertical_curve": "Parabolic vertical curve",
};
const labels = {
  chainages: "Chainage", cut_areas: "Cut area", fill_areas: "Fill area",
  lengths: "Span / segment length", start_areas: "Start area", midpoint_areas: "Midpoint area", end_areas: "End area",
  stations: "Station", elevations: "Observed elevation", section_lengths: "Section length",
  bearings: "Bearing", distances: "Distance", backsights: "Backsight", foresights: "Foresight",
  udl: "Uniformly distributed load", udls: "UDL per span", manning_n: "Manning roughness",
  average_end_area: "Average end area", pyramid_at_zero_end: "Pyramid at zero end",
  left_support: "Left outer support", right_support: "Right outer support",
  pinned: "Pinned / roller", fixed: "Fixed",
  second_moments: "Second moment I", point_loads: "Point load", point_load_positions: "Point load position",
};
const groupTitles = {
  stations: "Station inputs",
  segments: "Segment inputs",
  spans: "Span inputs",
  points: "Observations",
  setups: "Instrument setups",
  legs: "Traverse legs",
};
const unitChoices = {
  m: ["m", "mm", "cm", "km", "ft", "in", "yd"],
  "m^2": ["m^2", "mm^2", "ft^2", "ha", "acre"],
  "m^3": ["m^3", "ft^3", "yd^3"],
  "m^4": ["m^4", "mm^4", "in^4"],
  "m/s": ["m/s", "ft/s"],
  "m^2/s": ["m^2/s", "mm^2/s", "cm^2/s", "ft^2/s", "in^2/s"],
  "m^3/s": ["m^3/s", "L/s", "ft^3/s", "gal_us/min", "gal_imp/min"],
  "N/m": ["N/m", "kN/m", "kip/ft"],
  N: ["N", "kN", "kip", "lbf"],
  "N*m": ["kN*m", "N*m", "MN*m", "kip*ft", "lbf*ft", "lbf*in"],
  Pa: ["Pa", "kPa", "MPa", "GPa", "psi", "ksi"],
  rad: ["rad", "deg", "grad"],
};
const numberText = new Intl.NumberFormat("en-US", { maximumSignificantDigits: 12 });
const label = name => labels[name] || (name ? name[0].toUpperCase() + name.slice(1).replaceAll("_", " ") : "");
const displayUnit = unit => (unit || "").replaceAll("^2", "²").replaceAll("^3", "³").replaceAll("^4", "⁴");
const withUnit = (value, unit) => [value, unit].filter(part => part !== "").join(" ");
const quantity = ({ value, unit }) => withUnit(numberText.format(value), displayUnit(unit));
const defaultUnit = input => input.display_unit || input.si_unit || "";
const orderedOutputs = (descriptor, response) => descriptor.outputs
  .filter(output => Object.hasOwn(response.outputs, output.name))
  .map(output => ({ ...response.outputs[output.name], name: output.name }));
const FORBIDDEN_KEYS = new Set(["__proto__", "constructor", "prototype"]);
const isSafeKey = key => typeof key === "string" && key.length > 0 && !FORBIDDEN_KEYS.has(key);
const ownValue = (obj, key) => (obj && typeof obj === "object" && isSafeKey(key) && Object.hasOwn(obj, key) ? obj[key] : undefined);

/** Build a prototype-less row object keyed only by safe field names. */
function buildRow(specs, valueFor) {
  const row = Object.create(null);
  for (let index = 0; index < specs.length; index++) {
    const spec = specs[index];
    if (isSafeKey(spec?.name)) row[spec.name] = valueFor(spec, index);
  }
  return row;
}

function node(tag, text, props = {}) {
  const element = Object.assign(document.createElement(tag), props);
  if (text !== undefined) element.textContent = text;
  return element;
}

function groupsFor(descriptor) {
  const groups = new Map((descriptor.groups || [])
    .filter(group => isSafeKey(group?.name))
    .map(group => [group.name, { ...group, specs: [] }]));
  for (const spec of (descriptor.inputs || []).filter(input => input?.kind === "list" && isSafeKey(input.name))) {
    const name = spec.group || spec.name;
    if (!isSafeKey(name)) continue;
    if (!groups.has(name)) groups.set(name, { name, item: "row", min_len: 1, specs: [] });
    groups.get(name).specs.push(spec);
  }
  return [...groups.values()].filter(group => group.specs.length);
}

export function blankDraft(descriptor, request) {
  const inputs = request?.inputs;
  const values = Object.create(null);
  const units = Object.create(null);
  for (const spec of descriptor.inputs || []) {
    if (!isSafeKey(spec?.name)) continue;
    const existing = ownValue(inputs, spec.name);
    if (spec.kind !== "list") {
      // The engine expects the method to be explicit. Other required choices start empty.
      values[spec.name] = String(existing?.value ?? (descriptor.id === earthwork && spec.name === "method" ? "average_end_area" : ""));
    }
    units[spec.name] = existing?.unit ?? defaultUnit(spec);
  }
  const rows = Object.create(null);
  for (const { name, specs, min_len } of groupsFor(descriptor)) {
    const length = Math.max(min_len ?? 1, ...specs.map(spec => ownValue(inputs, spec.name)?.value?.length || 0));
    rows[name] = Array.from({ length }, (_, index) =>
      buildRow(specs, spec => String(ownValue(inputs, spec.name)?.value?.[index] ?? "")));
  }
  return { values, units, rows, result: null };
}

function readValue(spec, text, unit) {
  const value = text.trim();
  if (value === "") return undefined;
  if (spec.kind === "choice" || (spec.accepts_bearing && unit === "bearing")) return value;
  return /^[+-]?(?:\d+\.?\d*|\.\d+)(?:e[+-]?\d+)?$/i.test(value) ? Number(value) : NaN;
}

export function buildRequest(descriptor, draft) {
  const inputs = Object.create(null);
  const errors = [];
  function valueFor(spec, text, index) {
    const value = readValue(spec, text, ownValue(draft.units, spec.name));
    if (value === undefined && (spec.required || index !== undefined)) {
      errors.push({ input: spec.name, index, message: "Enter " + (spec.kind === "choice" ? "a choice." : "a value.") });
    } else if (typeof value === "number" && !Number.isFinite(value)) {
      errors.push({ input: spec.name, index, message: "Enter a finite number." });
    }
    return value;
  }
  function assign(spec, value) {
    if (spec.name === "__proto__" || spec.name === "constructor" || spec.name === "prototype" || !isSafeKey(spec.name)) return;
    const unit = ownValue(draft.units, spec.name);
    inputs[spec.name] = unit ? { value, unit } : { value };
  }
  for (const spec of (descriptor.inputs || []).filter(input => input?.kind !== "list")) {
    if (!isSafeKey(spec?.name)) continue;
    const value = valueFor(spec, ownValue(draft.values, spec.name) ?? "");
    if (value !== undefined) assign(spec, value);
  }
  for (const group of groupsFor(descriptor)) {
    const rows = ownValue(draft.rows, group.name) || [];
    for (const spec of group.specs) {
      if (!spec.required && rows.every(row => !String(ownValue(row, spec.name) ?? "").trim())) continue;
      assign(spec, rows.map((row, index) => valueFor(spec, String(ownValue(row, spec.name) ?? ""), index)));
    }
  }
  return { request: { id: descriptor.id, version: descriptor.version, inputs }, errors };
}

function resultTables(descriptor, request, outputs) {
  const list = outputs.filter(output => Array.isArray(output.value));
  if (!list.length) return [];
  if (descriptor.id === earthwork) {
    const chainages = request.inputs.chainages;
    return [{ title: "Segment volumes",
      headings: [withUnit("Chainage", "(" + displayUnit(chainages.unit) + ")"), ...list.map(out => label(out.name))],
      rows: list[0].value.map((_, index) => [
        numberText.format(chainages.value[index]) + "–" + numberText.format(chainages.value[index + 1]),
        ...list.map(out => quantity({ value: out.value[index], unit: out.unit })),
      ]),
    }];
  }
  return list.map(out => {
    const item = descriptor.outputs.find(spec => spec.name === out.name)?.length?.item;
    return { title: label(out.name), headings: [item ? label(item) : "Row", "Value"],
      rows: out.value.map((value, index) => [String(index + 1), quantity({ value, unit: out.unit })]) };
  });
}

function reportMarkdown(descriptor, record, disclaimer) {
  const outputs = orderedOutputs(descriptor, record.response);
  const method = record.request.inputs.method?.value;
  const escapeCell = text => String(text).replaceAll("|", "\\|").replace(/[\r\n]/g, " ");
  const table = (headings, rows) => [
    "| " + headings.map(escapeCell).join(" | ") + " |",
    "| " + headings.map(() => "---").join(" | ") + " |",
    ...rows.map(row => "| " + row.map(escapeCell).join(" | ") + " |"),
    "",
  ];
  const lines = ["# " + (titles[descriptor.id] || descriptor.title), ""];
  if (method) lines.push(label(method), "");
  const scalars = outputs.filter(out => !Array.isArray(out.value));
  if (scalars.length) lines.push(...table(["Quantity", "Result"], scalars.map(out => [label(out.name), quantity(out)])));
  for (const result of resultTables(descriptor, record.request, outputs)) {
    lines.push("## " + result.title, "", ...table(result.headings, result.rows));
  }
  for (const [heading, entries] of [["Warnings", record.response.warnings], ["Assumptions", record.response.assumptions], ["References", record.response.references]]) {
    if (entries?.length) lines.push("## " + heading, "", ...entries.map(entry => "- " + (entry.message || entry)), "");
  }
  return [...lines, disclaimer, ""].join("\n");
}

export function mountWorkbench(root, send, { preview = false, orb } = {}) {
  const byId = id => root.querySelector("#" + id);
  const method = byId("method");
  const inputs = byId("inputs");
  const fieldset = byId("worksheet-fields");
  const selectPython = byId("select-python");
  const result = byId("result");
  const status = byId("status");
  const connection = byId("connection");
  const pasteDialog = byId("paste-dialog");
  const pasteData = byId("paste-data");
  const drafts = new Map();
  const fields = new Map();
  let catalog = [];
  let examples = [];
  let interpreter;
  let descriptor;
  let draft;
  let disclaimer = "";
  let pending = false;
  let connecting = false;
  let requestSequence = 0;
  let activeRequest;
  let pasteGroup;
  let badge;
  if (orb) {
    badge = node("img", undefined, { src: orb, alt: "", width: 26, height: 26 });
    connection.before(badge);
  }

  const phase = name => { if (badge) badge.dataset.phase = name; };
  function showStatus(text, state) {
    status.textContent = text;
    status.dataset.phase = state;
    phase(state === "stale" ? "waiting" : state);
  }

  function setBusy() {
    fieldset.disabled = preview || pending || connecting;
    selectPython.disabled = preview || pending || connecting;
  }

  function showEngineError(text = "") {
    const target = byId("connection-error");
    target.hidden = !text;
    target.textContent = text;
  }

  function showHandoff(text = "") {
    byId("handoff-status").hidden = !text;
    byId("handoff-status").textContent = text;
  }

  function exampleFor(item) {
    return examples.find(entry => !entry.refused && entry.request.id === item.id && entry.request.version === item.version)?.request;
  }

  function fieldKey(name, index) {
    return index === undefined ? name : name + ":" + index;
  }

  function clearErrors() {
    for (const { input, error } of fields.values()) {
      input.removeAttribute("aria-invalid");
      error.remove();
      error.textContent = "";
    }
    byId("validation-summary").hidden = true;
  }

  function showErrors(errors) {
    const unresolved = [];
    let first;
    for (const issue of errors) {
      const control = fields.get(fieldKey(issue.input, issue.index)) || fields.get(fieldKey(issue.input, 0));
      if (!control) {
        unresolved.push(issue.message);
        continue;
      }
      control.input.setAttribute("aria-invalid", "true");
      const text = [control.error.textContent, issue.message].filter(Boolean).join(" ");
      control.error.textContent = text;
      control.input.after(control.error);
      first ||= control.input;
    }
    const banner = byId("validation-summary");
    banner.hidden = false;
    banner.textContent = "Check the highlighted inputs and calculate again.";
    if (unresolved.length) banner.textContent = unresolved.join(" ");
    if (first) first.focus();
    else if (!banner.hidden) { banner.tabIndex = -1; banner.focus(); }
  }

  function edited() {
    clearErrors();
    if (draft.result) draft.result.stale = true;
    if (descriptor.id === earthwork) byId("method-summary").textContent = label(draft.values.method);
    renderResult();
  }

  function field(spec, index) {
    const key = fieldKey(spec.name, index);
    const id = "input-" + spec.name + (index === undefined ? "" : "-" + index);
    const input = spec.kind === "choice" ? node("select", undefined, { id }) : node("input", undefined, {
      id, type: "text", inputMode: spec.accepts_bearing && draft.units[spec.name] === "bearing" ? "text" : "decimal",
      spellcheck: false, autocomplete: "off",
    });
    if (spec.kind === "choice") input.append(new Option("Choose a method", ""), ...spec.choices.map(value => new Option(label(value), value)));
    const values = index === undefined ? draft.values : draft.rows[spec.group || spec.name][index];
    input.value = values[spec.name];
    const error = node("span", undefined, { id: id + "-error", className: "field-error" });
    input.setAttribute("aria-describedby", error.id);
    if (index !== undefined) input.setAttribute("aria-label", label(spec.name) + ", row " + (index + 1));
    fields.set(key, { input, error });
    input.addEventListener("input", () => {
      values[spec.name] = input.value;
      edited();
    });
    return input;
  }

  function unitSelect(spec) {
    const unit = draft.units[spec.name];
    if (!unit) return null;
    const select = node("select", undefined, { className: "unit" });
    select.setAttribute("aria-label", label(spec.name) + " unit");
    const choices = new Set([unit, defaultUnit(spec), ...(unitChoices[spec.si_unit] || []), ...(spec.accepts_bearing ? ["bearing"] : [])]);
    select.append(...[...choices].filter(Boolean).map(value => new Option(displayUnit(value), value)));
    select.value = unit;
    select.title = "Unit for " + label(spec.name).toLowerCase();
    select.addEventListener("change", () => {
      draft.units[spec.name] = select.value;
      if (spec.accepts_bearing) for (const [key, { input }] of fields) {
        if (key.startsWith(spec.name + ":")) input.inputMode = select.value === "bearing" ? "text" : "decimal";
      }
      edited();
    });
    return select;
  }

  function grid(group) {
    const section = node("div", undefined, { className: "group" });
    if (byId("inputs-title").textContent !== groupTitles[group.name]) {
      section.append(node("h3", groupTitles[group.name] || label(group.name)));
    }
    const table = node("table");
    table.setAttribute("aria-label", groupTitles[group.name] || label(group.name));
    const head = table.createTHead().insertRow();
    for (const spec of group.specs) {
      const heading = node("th", label(spec.name));
      heading.scope = "col";
      heading.title = spec.description;
      const unit = unitSelect(spec);
      if (unit) heading.append(unit);
      head.append(heading);
    }
    if (!preview) {
      const actionsHeading = node("th");
      actionsHeading.setAttribute("aria-label", "Row actions");
      head.append(actionsHeading);
    }
    const body = table.createTBody();
    const rows = draft.rows[group.name];
    rows.forEach((_, index) => {
      const row = body.insertRow();
      for (const spec of group.specs) row.insertCell().append(field(spec, index));
      if (preview) return;
      const remove = node("button", "×", { type: "button", disabled: rows.length <= (group.min_len ?? 1) });
      remove.setAttribute("aria-label", "Remove " + group.item + " " + (index + 1));
      remove.addEventListener("click", () => {
        rows.splice(index, 1);
        renderInputs();
        edited();
        fields.get(fieldKey(group.specs[0].name, Math.min(index, rows.length - 1)))?.input.focus();
      });
      const action = row.insertCell();
      action.className = "row-action";
      action.append(remove);
    });
    const scroll = node("div", undefined, { className: "table-scroll" });
    scroll.append(table);
    section.append(scroll);
    const actions = node("div", undefined, { className: "actions" });
    const add = node("button", "+ Add " + group.item, { type: "button" });
    add.addEventListener("click", () => {
      rows.push(buildRow(group.specs, () => ""));
      renderInputs();
      edited();
      fields.get(fieldKey(group.specs[0].name, rows.length - 1))?.input.focus();
    });
    const paste = node("button", "Paste rows", { type: "button" });
    paste.addEventListener("click", () => {
      pasteGroup = group;
      pasteData.value = "";
      byId("paste-label").textContent = "Paste tab- or comma-separated rows in column order: " + group.specs.map(spec => label(spec.name)).join(", ") + ".";
      byId("paste-error").hidden = true;
      pasteDialog.showModal();
      pasteData.focus();
    });
    actions.append(add, paste);
    section.append(actions);
    return section;
  }

  function renderInputs() {
    fields.clear();
    inputs.replaceChildren();
    byId("validation-summary").hidden = true;
    const groups = groupsFor(descriptor);
    const scalar = node("div", undefined, { className: "fields" });
    for (const spec of (descriptor.inputs || []).filter(item => item?.kind !== "list" && isSafeKey(item.name))) {
      const input = field(spec);
      const reqHint = spec.required ? "" : /required when /i.test(spec.description) ? " (conditional)" : " (optional)";
      const labelText = label(spec.name) + reqHint;
      const header = node("label", labelText, { htmlFor: input.id });
      const line = node("div", undefined, { className: "field-line" });
      line.append(input);
      const unit = unitSelect(spec);
      if (unit) line.append(unit);
      const item = node("div", undefined, { className: "field" });
      item.append(header, line);
      if (descriptor.id !== earthwork || spec.name !== "method") {
        item.append(node("p", spec.description, { className: "field-help" }));
      }
      scalar.append(item);
    }
    byId("inputs-title").textContent = descriptor.id === earthwork ? "Station inputs" : "Inputs";
    if (descriptor.id === earthwork) {
      for (const group of groups) inputs.append(grid(group));
      inputs.append(scalar);
    } else {
      inputs.append(scalar);
      for (const group of groups) inputs.append(grid(group));
    }
  }

  function createTable({ title, headings, rows }) {
    const section = node("section");
    const table = node("table");
    table.setAttribute("aria-label", title);
    const header = table.createTHead().insertRow();
    for (const heading of headings) header.append(node("th", heading, { scope: "col" }));
    const body = table.createTBody();
    for (const row of rows) {
      const tr = body.insertRow();
      for (const text of row) tr.insertCell().textContent = text;
    }
    const scroll = node("div", undefined, { className: "table-scroll" });
    scroll.append(table);
    section.append(node("h3", title), scroll);
    return section;
  }

  function showRecord(saved, tables) {
    const content = byId("calculation-record");
    content.replaceChildren(...tables.map(createTable));
    const steps = (saved.response.trace || []).map(step => {
      const value = step.value === undefined ? step.choice || "" : quantity(step);
      return value ? step.step + " = " + value : step.step;
    });
    for (const [heading, entries, tag] of [
      ["Calculation steps", steps, "ol"],
      ["Assumptions", saved.response.assumptions, "ul"],
      ["References", saved.response.references, "ul"],
    ]) {
      if (!entries?.length) continue;
      const list = node(tag);
      list.append(...entries.map(entry => node("li", entry)));
      content.append(node("h3", heading), list);
    }
  }

  function renderResult() {
    // Preserve the result DOM during edits. Only its status and handoff eligibility change.
    const saved = draft?.result;
    const shown = result.dataset.run === String(saved?.run);
    if (!shown) {
      result.dataset.run = String(saved?.run);
      const metrics = byId("outputs");
      const warnings = byId("warnings");
      const primaryTable = byId("result-table");
      metrics.replaceChildren();
      warnings.replaceChildren();
      primaryTable.replaceChildren();
      byId("response").value = saved ? JSON.stringify(saved.response, null, 2) : "";
      if (saved && !saved.response.errors) {
        const outputs = orderedOutputs(descriptor, saved.response);
        for (const value of outputs.filter(out => !Array.isArray(out.value))) {
          const metric = node("div", undefined, { className: "metric" });
          metric.append(node("dt", label(value.name)), node("dd", quantity(value)));
          metrics.append(metric);
        }
        for (const entry of saved.response.warnings || []) warnings.append(node("li", entry.message || entry));
        const tables = resultTables(descriptor, saved.request, outputs);
        const primary = descriptor.id === closure ? tables.findIndex(table => table.title === "Adjusted elevations") : -1;
        if (primary !== -1) primaryTable.append(createTable(tables.splice(primary, 1)[0]));
        showRecord(saved, tables);
      }
      warnings.hidden = !warnings.childElementCount;
      primaryTable.hidden = !primaryTable.childElementCount;
    }
    const valid = saved && !saved.response.errors;
    result.hidden = !descriptor;
    result.toggleAttribute("data-stale", Boolean(saved?.stale));
    byId("record").hidden = !valid;
    if (!valid) byId("record").open = false;
    byId("handoff").hidden = !valid;
    for (const button of byId("handoff").querySelectorAll("button")) button.disabled = preview || saved?.stale || pending;
    byId("create-python").hidden = !valid;
    byId("create-python").disabled = preview || saved?.stale || pending;
    const current = descriptor && buildRequest(descriptor, draft);
    byId("request").value = current && (!current.errors.length || saved)
      ? JSON.stringify(current.errors.length ? saved.request : current.request, null, 2) : "";
    if (pending) showStatus("Calculating…", "working");
    else if (saved?.stale) showStatus("Inputs changed · recalculate", "stale");
    else if (saved?.response.errors) showStatus("Calculation refused", "error");
    else if (saved) showStatus("Calculated", "ready");
    else showStatus("Calculate to see the result.", "idle");
    // Feedback belongs to this result, not the next worksheet or the next edits.
    showHandoff();
  }

  function load() {
    descriptor = catalog.find(item => item.id === method.value);
    if (!descriptor) return;
    draft = drafts.get(descriptor.id) || blankDraft(descriptor, descriptor.id === earthwork ? exampleFor(descriptor) : null);
    drafts.set(descriptor.id, draft);
    byId("worksheet-title").textContent = titles[descriptor.id] || descriptor.title;
    byId("method-summary").textContent = descriptor.id === earthwork
      ? label(draft.values.method) : descriptor.title === byId("worksheet-title").textContent ? "" : descriptor.title;
    byId("load-example").hidden = !exampleFor(descriptor);
    byId("worksheet").hidden = byId("developer").hidden = false;
    renderInputs();
    renderResult();
    if (draft.result?.response.errors && !draft.result.stale) showErrors(draft.result.response.errors);
    setBusy();
  }

  selectPython.addEventListener("click", () => {
    connecting = true;
    setBusy();
    phase("waiting");
    send({ type: "select" });
  });
  method.addEventListener("change", load);
  byId("load-example").addEventListener("click", () => {
    const example = exampleFor(descriptor);
    if (!example) return;
    drafts.set(descriptor.id, blankDraft(descriptor, example));
    load();
  });
  byId("cancel-paste").addEventListener("click", () => pasteDialog.close());
  byId("paste-form").addEventListener("submit", event => {
    event.preventDefault();
    const group = pasteGroup;
    const rows = pasteData.value.trim().split(/\r?\n/).filter(line => line.trim()).map(line => line.split(line.includes("\t") ? "\t" : ",").map(cell => cell.trim()));
    const minimum = group.min_len ?? 1;
    if (rows.length < minimum || rows.some(row => row.length !== group.specs.length || row.some(cell => !cell))) {
      const error = byId("paste-error");
      error.textContent = "Enter at least " + minimum + " complete " + (minimum === 1 ? "row" : "rows") + " with " + group.specs.length + " values per row.";
      error.hidden = false;
      return;
    }
    if (isSafeKey(group.name)) {
      draft.rows[group.name] = rows.map(row => buildRow(group.specs, (_, index) => row[index]));
    }
    pasteDialog.close();
    renderInputs();
    edited();
    fields.get(fieldKey(group.specs[0].name, 0))?.input.focus();
  });
  byId("worksheet").addEventListener("submit", event => {
    event.preventDefault();
    if (pending || connecting || preview) return;
    clearErrors();
    const { request, errors } = buildRequest(descriptor, draft);
    if (errors.length) {
      showErrors(errors);
      showStatus("Check inputs", "error");
      return;
    }
    pending = true;
    activeRequest = { run: ++requestSequence, request };
    draft.result = null;
    showEngineError();
    setBusy();
    renderResult();
    send({ type: "calculate", run: activeRequest.run, request });
  });
  function canShare() {
    return !preview && !pending && draft?.result && !draft.result.stale && !draft.result.response.errors;
  }
  byId("copy-value").addEventListener("click", () => {
    if (!canShare()) return;
    const values = orderedOutputs(descriptor, draft.result.response).map(out => ({
      label: label(out.name),
      text: withUnit(Array.isArray(out.value) ? JSON.stringify(out.value) : String(out.value), out.unit || ""),
    }));
    send({ type: "copy", values });
  });
  byId("create-markdown").addEventListener("click", () => {
    if (canShare()) send({ type: "markdown", text: reportMarkdown(descriptor, draft.result, disclaimer) });
  });
  byId("create-python").addEventListener("click", () => {
    if (canShare()) send({ type: "python", request: draft.result.request });
  });

  function receive(data) {
    if (!data || typeof data !== "object") return;
    if (data.type === "interpreter") {
      if (interpreter === data.interpreter) {
        if (!interpreter) { connecting = false; setBusy(); }
        return;
      }
      interpreter = data.interpreter;
      connecting = Boolean(interpreter);
      pending = false;
      activeRequest = undefined;
      descriptor = undefined;
      draft = undefined;
      catalog = [];
      drafts.clear();
      byId("worksheet").hidden = byId("developer").hidden = byId("record").hidden = result.hidden = true;
      byId("worksheet-title").textContent = "Engineering worksheets";
      byId("method-summary").textContent = "";
      connection.title = interpreter || "";
      connection.textContent = interpreter ? "Checking Python…" : "Select a local Python with CivKit installed.";
      selectPython.textContent = interpreter ? "Change" : "Select Python";
      showEngineError();
      phase("waiting");
      setBusy();
    } else if (data.type === "catalog") {
      const previous = method.value;
      catalog = Array.isArray(data.calculations) ? data.calculations : [];
      examples = Array.isArray(data.examples) ? data.examples : [];
      connecting = false;
      showEngineError();
      connection.textContent = preview ? "Python · Preview" : "CivKit " + data.version + " · Ready";
      disclaimer = data.disclaimer;
      byId("disclaimer").textContent = disclaimer;
      method.replaceChildren(...catalog.map(item => new Option(titles[item.id] || item.title, item.id)));
      method.value = catalog.some(item => item.id === previous) ? previous : catalog.find(item => item.id === earthwork)?.id || catalog[0]?.id || "";
      load();
      setBusy();
    } else if (data.type === "result" && activeRequest?.run === data.run) {
      draft.result = { ...activeRequest, response: data.result };
      activeRequest = undefined;
      pending = false;
      setBusy();
      renderResult();
      if (data.result.errors) showErrors(data.result.errors);
    } else if (data.type === "error") {
      if (data.run !== undefined && data.run !== activeRequest?.run) return;
      activeRequest = undefined;
      pending = connecting = false;
      setBusy();
      if (data.run === undefined) connection.textContent = "Python connection needs attention.";
      showEngineError(data.text);
      showStatus("Needs attention", "error");
    } else if (data.type === "handoff") {
      showHandoff(data.text);
    }
  }

  return {
    receive,
    showPreview(record) {
      draft.result = { ...record, run: ++requestSequence };
      renderResult();
    },
  };
}

if (typeof acquireVsCodeApi === "function") {
  const vscode = acquireVsCodeApi();
  const workbench = mountWorkbench(document, message => vscode.postMessage(message), {
    orb: document.querySelector(".workbench").dataset.orb,
  });
  window.addEventListener("message", ({ data }) => workbench.receive(data));
  vscode.postMessage({ type: "ready" });
}
