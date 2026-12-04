const vscode = acquireVsCodeApi();
const byId = id => document.getElementById(id);
const method = byId("method");
const request = byId("request");
const calculate = byId("calculate");
const selectPython = byId("select-python");
const outputs = byId("outputs");
const record = byId("record");
const status = byId("status");
let catalog = [];
let pending = false;

const earthwork = "quantities.earthwork.average_end_area";
const earthworkInputs = {
  method: { value: "average_end_area" },
  chainages: { value: [0, 50, 100, 150], unit: "m" },
  cut_areas: { value: [40, 42, 19, 34], unit: "m^2" },
  fill_areas: { value: [0, 0, 0, 0], unit: "m^2" },
};

function setPending(value) {
  pending = value;
  method.disabled = request.disabled = calculate.disabled = value || !catalog.length;
  selectPython.disabled = value;
}

function showStatus(message, isError = false) {
  status.textContent = message;
  status.toggleAttribute("data-error", isError);
}

function clearResult() {
  outputs.replaceChildren();
  record.hidden = true;
  record.open = false;
}

function loadMethod() {
  const descriptor = catalog[Number(method.value)];
  if (!descriptor) return;
  const inputs = descriptor.id === earthwork ? earthworkInputs : Object.fromEntries(
    descriptor.inputs.filter(input => input.required).map(input => {
      const value = input.kind === "list" ? [] : input.choices?.[0] ?? null;
      const unit = input.display_unit || input.si_unit;
      return [input.name, unit ? { value, unit } : { value }];
    })
  );
  request.value = JSON.stringify({ id: descriptor.id, version: descriptor.version, inputs }, null, 2);
  clearResult();
  showStatus("Run a calculation to see the result.");
}

selectPython.addEventListener("click", () => vscode.postMessage({ type: "select" }));
method.addEventListener("change", loadMethod);
request.addEventListener("input", () => {
  if (!record.hidden) showStatus("Previous result. Calculate again to apply edits.");
});
byId("worksheet").addEventListener("submit", event => {
  event.preventDefault();
  if (pending) return;
  setPending(true);
  clearResult();
  showStatus("Calculating…");
  vscode.postMessage({ type: "calculate", text: request.value });
});

window.addEventListener("message", ({ data }) => {
  if (data.type === "interpreter") {
    const connection = byId("connection");
    const previous = connection.dataset.interpreter;
    connection.dataset.interpreter = data.interpreter || "";
    connection.textContent = data.interpreter || "Select a Python interpreter to connect to CivKit.";
    if (previous !== data.interpreter) {
      catalog = [];
      method.replaceChildren(new Option("Calculations", ""));
      request.value = "";
      byId("disclaimer").textContent = "";
      clearResult();
      setPending(false);
    }
  } else if (data.type === "catalog") {
    catalog = data.calculations;
    const next = catalog.map((item, index) => new Option(item.title, String(index)));
    const hadRequest = Boolean(request.value);
    const previous = method.value;
    method.replaceChildren(...next);
    const example = catalog.findIndex(item => item.id === earthwork);
    method.value = hadRequest ? previous : String(Math.max(example, 0));
    byId("disclaimer").textContent = data.disclaimer;
    if (!hadRequest) loadMethod();
    setPending(false);
  } else if (data.type === "result") {
    const result = data.result;
    for (const [key, output] of Object.entries(result.outputs)) {
      const name = document.createElement("dt");
      const value = document.createElement("dd");
      name.textContent = key.replaceAll("_", " ");
      value.textContent = `${output.value}${output.unit ? ` ${output.unit}` : ""}`;
      outputs.append(name, value);
    }
    byId("response").textContent = JSON.stringify(result, null, 2);
    record.hidden = false;
    showStatus("Calculation complete.");
    setPending(false);
  } else if (data.type === "error") {
    showStatus(data.text, true);
    setPending(false);
  }
});
vscode.postMessage({ type: "ready" });
