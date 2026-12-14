// Regression tests for CodeQL js/prototype-polluting-assignment fixes (2026-12-14).
import assert from "node:assert/strict";
import fs from "node:fs";
import { registerHooks } from "node:module";
import path from "node:path";
import test from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";

import { blankDraft, buildRequest, mountWorkbench } from "../../../integrations/vscode/ui/workbench.js";

const desktopDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const srcDir = path.join(desktopDir, "src");

function makeElement(tag = "div") {
  const listeners = new Map();
  const children = [];
  const el = {
    tagName: tag.toUpperCase(),
    id: "",
    className: "",
    textContent: "",
    value: "",
    hidden: false,
    disabled: false,
    open: false,
    dataset: {},
    style: {},
    children,
    set innerHTML(html) {
      this._html = html;
      this.children = [];
    },
    get innerHTML() {
      return this._html || "";
    },
    setAttribute(name, value) {
      if (name === "id") this.id = String(value);
      this[`_attr_${name}`] = String(value);
    },
    getAttribute(name) {
      return this[`_attr_${name}`] ?? null;
    },
    removeAttribute(name) {
      delete this[`_attr_${name}`];
    },
    toggleAttribute() {},
    addEventListener(type, fn) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(fn);
    },
    querySelector(selector) {
      if (selector.startsWith("#")) return el.ownerDocument?.getElementById(selector.slice(1)) ?? null;
      return makeElement("div");
    },
    querySelectorAll() {
      return [];
    },
    append(...nodes) {
      children.push(...nodes);
    },
    before() {},
    after() {},
    replaceChildren(...nodes) {
      children.splice(0, children.length, ...nodes);
    },
    focus() {},
    remove() {},
    requestSubmit() {},
    closest() {
      return null;
    },
    insertAdjacentHTML() {},
    scrollIntoView() {},
    matches() {
      return false;
    },
    showModal() {
      this.open = true;
    },
    close() {
      this.open = false;
    },
    createTHead() {
      return { insertRow: () => ({ append() {}, insertCell: () => makeElement("td") }) };
    },
    createTBody() {
      return { insertRow: () => ({ insertCell: () => makeElement("td") }) };
    },
    get childElementCount() {
      return children.length;
    },
  };
  return el;
}

function makeDocument(ids) {
  const byId = new Map();
  for (const id of ids) {
    const el = makeElement(id === "method" ? "select" : "div");
    el.id = id;
    if (id === "method") el.options = [];
    byId.set(id, el);
  }
  const doc = {
    activeElement: null,
    getElementById(id) {
      if (!byId.has(id)) {
        const el = makeElement("div");
        el.id = id;
        byId.set(id, el);
      }
      return byId.get(id);
    },
    querySelector(selector) {
      if (selector.startsWith("#")) return this.getElementById(selector.slice(1));
      return makeElement("div");
    },
    createElement(tag) {
      const el = makeElement(tag);
      el.ownerDocument = doc;
      return el;
    },
  };
  for (const el of byId.values()) el.ownerDocument = doc;
  return doc;
}

function assertCleanObjectPrototype(fn) {
  const before = Object.getOwnPropertyNames(Object.prototype).slice().sort();
  try {
    fn();
    assert.deepEqual(Object.getOwnPropertyNames(Object.prototype).slice().sort(), before);
    const probe = {};
    for (const key of ["unit", "value", "pending", "form", "result", "scenario", "initial"]) {
      assert.equal(probe[key], undefined, `Object.prototype.${key} must remain undefined`);
    }
  } finally {
    for (const key of Object.getOwnPropertyNames(Object.prototype)) {
      if (!before.includes(key)) delete Object.prototype[key];
    }
  }
}

test("VS Code workbench ignores prototype-polluting input and group names", () => {
  const maliciousDescriptor = {
    id: "test.calc",
    version: "1",
    title: "Test calc",
    groups: [{ name: "__proto__", item: "row", min_len: 1 }],
    inputs: [
      { name: "__proto__", kind: "scalar", si_unit: "m", required: false },
      { name: "constructor", kind: "scalar", si_unit: "m", required: false },
      { name: "prototype", kind: "scalar", si_unit: "m", required: false },
      { name: "length", kind: "scalar", si_unit: "m", required: true },
      { name: "__proto__", kind: "list", group: "__proto__", si_unit: "m", required: false },
      { name: "stations", kind: "list", group: "stations", si_unit: "m", required: true },
    ],
  };

  assertCleanObjectPrototype(() => {
    const draft = blankDraft(maliciousDescriptor, {
      inputs: {
        __proto__: { value: 99, unit: "km" },
        length: { value: 12, unit: "m" },
        stations: { value: [0, 50], unit: "m" },
      },
    });
    assert.equal(Object.getPrototypeOf(draft.values), null);
    assert.equal(Object.getPrototypeOf(draft.units), null);
    assert.equal(Object.getPrototypeOf(draft.rows), null);
    assert.equal(draft.values.length, "12");
    assert.equal(draft.rows.stations.length, 2);

    const { request, errors } = buildRequest(maliciousDescriptor, draft);
    assert.deepEqual(errors, []);
    assert.equal(Object.getPrototypeOf(request.inputs), null);
    assert.deepEqual(JSON.parse(JSON.stringify(request)), {
      id: "test.calc",
      version: "1",
      inputs: {
        length: { value: 12, unit: "m" },
        stations: { value: [0, 50], unit: "m" },
      },
    });
  });

  const previousOption = globalThis.Option;
  const previousDocument = globalThis.document;
  globalThis.Option = class Option {
    constructor(text = "", value = "") {
      this.text = text;
      this.value = value;
    }
  };
  try {
    assertCleanObjectPrototype(() => {
      const doc = makeDocument([
        "method", "inputs", "worksheet-fields", "select-python", "result", "status",
        "connection", "paste-dialog", "paste-data", "connection-error", "handoff-status",
        "validation-summary", "inputs-title", "worksheet-title", "method-summary",
        "load-example", "worksheet", "developer", "record", "disclaimer", "outputs",
        "warnings", "result-table", "calculation-record", "handoff", "create-python",
        "request", "response", "copy-value", "create-markdown", "cancel-paste", "paste-form",
      ]);
      globalThis.document = doc;
      const workbench = mountWorkbench(doc, () => {});
      workbench.receive({
        type: "catalog",
        version: "0.3.0",
        disclaimer: "Check results.",
        calculations: [maliciousDescriptor],
        examples: [],
      });
    });
  } finally {
    if (previousOption === undefined) delete globalThis.Option;
    else globalThis.Option = previousOption;
    if (previousDocument === undefined) delete globalThis.document;
    else globalThis.document = previousDocument;
  }
});

test("Desktop worksheet safely falls back on __proto__, constructor, and toString ids", async () => {
  const referenceJson = fs.readFileSync(path.join(srcDir, "reference-examples.json"), "utf8");
  const earthworkDescriptor = {
    id: "quantities.earthwork.average_end_area",
    version: "1",
    title: "Earthwork volume: average end area",
    groups: [{ name: "stations", item: "station", min_len: 2, description: "Stations" }],
    inputs: [
      { name: "method", kind: "choice", choices: ["average_end_area"], default: "average_end_area", required: true, description: "Method" },
      { name: "chainages", kind: "list", group: "stations", si_unit: "m", required: true, description: "Chainages" },
      { name: "cut_areas", kind: "list", group: "stations", si_unit: "m^2", required: true, description: "Cut" },
      { name: "fill_areas", kind: "list", group: "stations", si_unit: "m^2", required: true, description: "Fill" },
    ],
    outputs: [{ name: "cut_volume", kind: "scalar", display_unit: "m^3", description: "Cut volume" }],
    summary: "Average end area",
  };

  registerHooks({
    resolve(specifier, context, nextResolve) {
      if (specifier === "@tauri-apps/api/core") return { shortCircuit: true, url: "stub:tauri-core" };
      if (specifier === "./worksheet.css") return { shortCircuit: true, url: "stub:worksheet-css" };
      if (specifier === "./equations" && context.parentURL?.startsWith(pathToFileURL(srcDir).href)) {
        return { shortCircuit: true, url: pathToFileURL(path.join(srcDir, "equations.js")).href };
      }
      if (specifier === "./reference-examples.json" && context.parentURL?.startsWith(pathToFileURL(srcDir).href)) {
        return { shortCircuit: true, url: "stub:reference-json" };
      }
      return nextResolve(specifier, context);
    },
    load(url, context, nextLoad) {
      if (url === "stub:tauri-core") {
        return {
          shortCircuit: true,
          format: "module",
          source: `export async function invoke(cmd) {
            if (cmd === "calculations") return ${JSON.stringify([earthworkDescriptor])};
            return { response: "{}" };
          }`,
        };
      }
      if (url === "stub:worksheet-css") return { shortCircuit: true, format: "module", source: "export default '';" };
      if (url === "stub:reference-json") return { shortCircuit: true, format: "module", source: `export default ${referenceJson};` };
      return nextLoad(url, context);
    },
  });

  const prevDocument = globalThis.document;
  const doc = makeDocument(["worksheet-screen", "app-notice", "fields", "out-unit-fields", "earthwork-profile", "calc-form", "result"]);
  globalThis.document = doc;
  try {
    const { openWorksheet, clearWorksheets, EARTHWORK } = await import(`../src/worksheet.js?test=${Date.now()}`);
    for (const badId of ["__proto__", "constructor", "toString"]) {
      await openWorksheet(badId, { reset: true });
      assert.equal(doc.getElementById("worksheet-screen").dataset.calculation, EARTHWORK);
      assert.equal(({}).pending, undefined);
      assert.equal(({}).form, undefined);
      assert.equal(({}).result, undefined);
      assert.equal(({}).scenario, undefined);
      assert.equal(({}).initial, undefined);
    }
    clearWorksheets();
  } finally {
    if (prevDocument === undefined) delete globalThis.document;
    else globalThis.document = prevDocument;
  }
});
