// Provenance: OpenAI Codex (GPT-6.2 Sol, gpt-6.2-sol), last edited 2026-12-10 22:55 IST by Google Gemini (runtime model ID unavailable).
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { pythonEditor } from "./python-editor-preview";

const dialog = document.getElementById("integration-dialog");
const title = document.getElementById("integration-title");
const body = document.getElementById("integration-body");

const action = (id, label, extra = "") =>
  `<button type="button" class="button button-secondary button-small" id="${id}" ${extra}>${label}</button>`;

function panel(heading, markup) {
  title.textContent = heading;
  body.innerHTML = markup + '<p class="integration-status" role="status" data-tool-status></p>';
  if (!dialog.open) dialog.showModal();
  return {
    field: selector => body.querySelector(selector),
    status: body.querySelector("[data-tool-status]"),
  };
}

function task(button, status, work) {
  button.addEventListener("click", async () => {
    button.disabled = true;
    status.textContent = "";
    status.classList.remove("integration-error");
    try {
      await work();
    } catch (error) {
      status.textContent = String(error);
      status.classList.add("integration-error");
    } finally {
      button.disabled = false;
    }
  });
}

function packageAction({ field, status }, id, packageName, unavailable = "") {
  const button = field(`#${id}`);
  const payload = { package: packageName };
  task(button, status, async () => {
    status.textContent = `Saved to ${await invoke("save_integration_package", payload)}`;
  });
  invoke("integration_package", payload).then(path => {
    button.hidden = !path;
    if (!path && unavailable) status.textContent = unavailable;
  }).catch(error => { status.textContent = String(error); });
}

export function cadSetup(civil) {
  const name = civil ? "Civil 3D" : "AutoCAD";
  const dll = civil ? "CivKit.Civil3D.dll" : "CivKit.AutoCAD.dll";
  const setup = panel(`${name} setup & install`, `
    <div class="integration-form">
      <p>This CivKit 0.2.0 candidate (refreshed 2026-12-10 against AutoCAD 2027 managed SDK and updated engine DLL) targets ${name} 2027 on Windows x64. Live Autodesk host verification remains pending.</p>
      <div class="host-actions">${action("cad-save", "Save plugin ZIP", "hidden")}</div>
      <ol>
        <li>Extract the ZIP to a folder already trusted by ${name}. Keep <code>civkit_ffi.dll</code> beside <code>${dll}</code>.</li>
        <li>In ${name}, run <code>NETLOAD</code> and select <code>${dll}</code>. Load one CivKit plugin per CAD session.</li>
        <li>Run <code>CIVKITANALYZE</code> to review the active drawing.</li>
      </ol>
    </div>`);
  packageAction(setup, "cad-save", civil ? "civil3d" : "auto_cad", "This plugin ZIP is available in the Windows x64 desktop installer.");
}

export function idleSettings(getPython, setPython, enabled) {
  const { field, status } = panel("CivKit for IDLE", `
    <div class="integration-form">
      <p>Install the CivKit wheel with the IDLE extension in a Python environment that has IDLE and Tk. Then launch IDLE here or run <code>python -m civkit_idle</code>.</p>
      <label for="idle-python">Python executable</label>
      <div class="host-actions">
        <input id="idle-python" type="text" spellcheck="false" autocomplete="off" placeholder="Detect automatically" />
        ${action("idle-browse", "Browse")}
      </div>
      <p>At the IDLE shell prompt, run <code>civkit.version()</code> or <code>civkit.list()</code>.</p>
      <div class="host-actions">
        ${action("idle-wheel", "Save CivKit Python wheel", "hidden")}
        ${action("idle-check", "Check environment")}
        ${action("idle-start", "Launch IDLE", enabled ? "" : "disabled")}
      </div>
    </div>`);
  packageAction({ field, status }, "idle-wheel", "python_wheel");
  const python = field("#idle-python");
  python.value = getPython();
  const savePython = () => setPython(python.value.trim());
  python.addEventListener("change", savePython);
  task(field("#idle-browse"), status, async () => {
    const selected = await open({ title: "Choose the Python executable for IDLE" });
    if (selected) {
      python.value = selected;
      savePython();
    }
  });
  task(field("#idle-check"), status, async () => {
    savePython();
    const check = await invoke("check_idle", { python: getPython() || null });
    const detail = !check.idle_available ? "IDLE or Tk is missing."
      : !check.idle_extension || !check.civkit_version ? "Install the CivKit wheel with the IDLE extension."
      : `Ready. CivKit ${check.civkit_version} and the IDLE extension are available.`;
    status.textContent = `${detail} Python: ${check.python}`;
  });
  task(field("#idle-start"), status, async () => {
    savePython();
    await invoke("launch_idle", { python: getPython() || null });
    status.textContent = "IDLE is open with CivKit loaded in its shell.";
  });
}

export function pythonEditorSetup() {
  const isXcode = pythonEditor === "Xcode";
  const instructions = isXcode
    ? `<ol>
        <li>Extract the archive and open <code>CivKitEditor.xcodeproj</code>.</li>
        <li>Select your development team for both targets, then build and run <strong>CivKitEditor</strong>.</li>
        <li>Enable CivKit under <strong>Xcode Source Editor</strong> extensions in System Settings.</li>
        <li>Open a Python file in Xcode and choose <strong>Editor → CivKit</strong>. Run the inserted script with a CivKit-enabled Python interpreter.</li>
      </ol>`
    : `<ol>
        <li>In VS Code Extensions, choose <strong>Install from VSIX…</strong> and select the package.</li>
        <li>Install the CivKit wheel into a local Python environment. Run <strong>CivKit: Select Python Interpreter</strong> from the Command Palette and choose that executable.</li>
        <li>Run <strong>CivKit: Open Workbench</strong>.</li>
      </ol>`;
  const { field, status } = panel(`${pythonEditor} setup & install`, `
    <div class="integration-form">
      <label for="editor-package">${isXcode ? "Xcode source archive" : "VS Code extension (.vsix)"}</label>
      <input id="editor-package" readonly placeholder="Package unavailable" />
      <div class="host-actions">
        ${action("editor-save", "Save package copy", "disabled")}
        ${action("editor-copy", "Copy path", "disabled")}
        ${action("editor-wheel", "Save CivKit Python wheel", "hidden")}
      </div>
      ${instructions}
    </div>`);
  packageAction({ field, status }, "editor-wheel", "python_wheel");
  const path = field("#editor-package");
  const saveButton = field("#editor-save");
  const copyButton = field("#editor-copy");
  task(saveButton, status, async () => {
    path.value = await invoke("save_python_editor_package");
    status.textContent = `Saved to ${path.value}`;
  });
  task(copyButton, status, () => copy(path, status));
  invoke("python_editor_package").then(source => {
    path.value = source || "";
    saveButton.disabled = copyButton.disabled = !source;
    if (!source) status.textContent = "The CivKit editor package is unavailable in this installation.";
  }).catch(error => { status.textContent = String(error); });
}

async function copy(field, status) {
  if (!field.value) return;
  try {
    await navigator.clipboard.writeText(field.value);
    status.textContent = "Copied.";
  } catch {
    field.focus();
    field.select();
    status.textContent = "Text selected. Use your system copy shortcut.";
  }
}

export function mcpSettings() {
  const { field, status } = panel("MCP integration", `
    <div class="integration-form">
      <label for="mcp-client">AI app</label>
      <select id="mcp-client">
        <option value="codex">Codex</option>
        <option value="vscode">VS Code</option>
        <option value="claude">Claude Desktop</option>
        <option value="stdio">Other local MCP client</option>
      </select>
      <label for="mcp-path">CivKit MCP executable</label>
      <div class="host-actions">
        <input id="mcp-path" type="text" spellcheck="false" autocomplete="off" placeholder="Full path to civkit-mcp" />
        ${action("mcp-browse", "Browse")}
      </div>
      <p id="mcp-config-location"></p>
      <textarea id="mcp-config" rows="8" readonly aria-label="MCP configuration"></textarea>
      <div class="host-actions">${action("mcp-copy", "Copy configuration")}</div>
    </div>`);
  const client = field("#mcp-client");
  const path = field("#mcp-path");
  const location = field("#mcp-config-location");
  const config = field("#mcp-config");
  const copyButton = field("#mcp-copy");
  function refresh() {
    const command = path.value.trim();
    const args = [];
    const server = { command, args };
    const formats = {
      codex: ["Add this section to your Codex config.toml.", `[mcp_servers.civkit]\ncommand = ${JSON.stringify(command)}\nargs = []`],
      vscode: ["Merge the civkit entry into the servers object in VS Code's mcp.json.", JSON.stringify({ servers: { civkit: { type: "stdio", ...server } } }, null, 2)],
      claude: ["Merge the civkit entry into the mcpServers object in claude_desktop_config.json.", JSON.stringify({ mcpServers: { civkit: server } }, null, 2)],
      stdio: ["Add a local stdio server in your AI client's settings.", JSON.stringify({ type: "stdio", ...server }, null, 2)],
    };
    [location.textContent, config.value] = formats[client.value];
    if (!command) config.value = "";
    copyButton.disabled = !command;
  }
  client.addEventListener("change", refresh);
  path.addEventListener("input", refresh);
  task(field("#mcp-browse"), status, async () => {
    const selected = await open({ title: "Choose the CivKit MCP executable" });
    if (selected) path.value = selected;
    refresh();
  });
  task(copyButton, status, () => copy(config, status));
  refresh();
  invoke("host_paths").then(({ mcp }) => {
    if (!path.value) path.value = mcp || "";
    if (!mcp && !path.value) status.textContent = "Choose an existing CivKit MCP executable to generate the configuration.";
    refresh();
  }).catch(error => { status.textContent = String(error); });
}

export function jupyterSettings(enabled, setEnabled, getPython, setPython) {
  const { field, status } = panel("Jupyter setup & settings", `
    <label class="settings-row" for="jupyter-enabled">
      <span>Jupyter integration</span>
      <input id="jupyter-enabled" type="checkbox" ${enabled ? "checked" : ""} />
    </label>
    <div class="integration-form">
      <p>Use a Python environment with JupyterLab or Jupyter Notebook installed. Install the CivKit wheel there and use the same environment for the notebook kernel.</p>
      <label for="jupyter-python">Python executable</label>
      <div class="host-actions">
        <input id="jupyter-python" type="text" spellcheck="false" autocomplete="off" placeholder="Detect automatically" />
        ${action("jupyter-browse", "Browse")}
      </div>
      <div class="host-actions">
        ${action("jupyter-wheel", "Save CivKit Python wheel", "hidden")}
        ${action("jupyter-notebooks", "Save example notebooks", "hidden")}
        ${action("jupyter-check", "Troubleshoot")}
      </div>
      <dl id="jupyter-results" class="integration-checks" hidden></dl>
      <p id="jupyter-guidance" hidden></p>
    </div>`);
  packageAction({ field, status }, "jupyter-wheel", "python_wheel");
  packageAction({ field, status }, "jupyter-notebooks", "jupyter_notebooks");
  const python = field("#jupyter-python");
  const checkbox = field("#jupyter-enabled");
  const results = field("#jupyter-results");
  const guidance = field("#jupyter-guidance");
  python.value = getPython();
  checkbox.addEventListener("change", () => {
    setEnabled(checkbox.checked);
    status.textContent = checkbox.checked ? "Launch Jupyter is enabled." : "Launch Jupyter is disabled.";
  });
  function updatePython() {
    setPython(python.value.trim());
    results.hidden = true;
    guidance.hidden = true;
    status.textContent = "";
  }
  python.addEventListener("change", updatePython);
  task(field("#jupyter-browse"), status, async () => {
    const selected = await open({ title: "Choose the Python executable for Jupyter" });
    if (selected) {
      python.value = selected;
      updatePython();
    }
  });
  task(field("#jupyter-check"), status, async () => {
    updatePython();
    status.textContent = "Checking the Python environment…";
    const check = await invoke("check_jupyter", { python: getPython() || null });
    const names = { jupyterlab: "JupyterLab", notebook: "Jupyter Notebook" };
    const items = [
      ["Python", check.python],
      ["Notebook frontend", names[check.frontend] || "Missing"],
      ["CivKit", check.civkit_version || "Unavailable in this environment"],
    ];
    results.replaceChildren(...items.flatMap(([name, value]) => {
      const term = document.createElement("dt");
      const description = document.createElement("dd");
      term.textContent = name;
      description.textContent = value;
      return [term, description];
    }));
    results.hidden = false;
    guidance.textContent = !check.frontend
      ? "Select an environment with JupyterLab or Notebook installed, then run the check again."
      : !check.civkit_version
        ? "Install the CivKit wheel into this environment, then select its Python kernel in Jupyter."
        : "If a notebook cannot import CivKit, check that its kernel uses this Python environment.";
    guidance.hidden = false;
    status.textContent = "";
  });
}

export function matlabSetup() {
  const { field, status } = panel("MATLAB setup & install", `
    <div class="integration-form">
      <label for="matlab-toolbox">CivKit toolbox (.mltbx)</label>
      <div class="host-actions">
        <input id="matlab-toolbox" type="text" readonly placeholder="No toolbox selected" />
        ${action("matlab-browse", "Browse")}
      </div>
      <div class="host-actions">
        ${action("matlab-save", "Save toolbox copy", "hidden")}
        ${action("matlab-save-bundle", "Save offline bundle", "hidden")}
        ${action("matlab-save-source", "Save MATLAB source ZIP", "hidden")}
      </div>
      <p>Install the toolbox using the command below. To use the source ZIP, extract it and add its <code>matlab</code> folder to the MATLAB path. Configure MATLAB to use a compatible Python environment with the CivKit wheel, then run <code>CivKit</code>.</p>
      <textarea id="matlab-install" rows="3" readonly aria-label="MATLAB install command"></textarea>
      <div class="host-actions">${action("matlab-copy", "Copy install command", "disabled")}</div>
    </div>`);
  packageAction({ field, status }, "matlab-save-source", "matlab_source");
  const toolbox = field("#matlab-toolbox");
  const command = field("#matlab-install");
  const copyButton = field("#matlab-copy");
  function refresh(path) {
    toolbox.value = path;
    command.value = path ? `matlab.addons.install('${path.replaceAll("'", "''")}')` : "";
    copyButton.disabled = !path;
  }
  task(field("#matlab-browse"), status, async () => {
    const path = await open({ title: "Choose a CivKit toolbox", filters: [{ name: "MATLAB toolbox", extensions: ["mltbx"] }] });
    if (path) refresh(path);
  });
  task(copyButton, status, () => copy(command, status));
  for (const [id, offline] of [["#matlab-save", false], ["#matlab-save-bundle", true]]) {
    task(field(id), status, async () => {
      const saved = await invoke("save_matlab_package", { offline });
      if (saved) {
        if (!offline) refresh(saved);
        status.textContent = `Saved to ${saved}`;
      }
    });
  }
  invoke("host_paths").then(paths => {
    if (!toolbox.value) refresh(paths.toolbox || "");
    field("#matlab-save").hidden = !paths.toolbox;
    field("#matlab-save-bundle").hidden = !paths.bundle;
    if (!paths.toolbox && !toolbox.value) status.textContent = "Use the source ZIP or browse for a CivKit toolbox package.";
  }).catch(error => { status.textContent = String(error); });
}

export function matlabTroubleshoot() {
  const { field, status } = panel("Troubleshoot MATLAB", `
    <div class="integration-form">
      <p id="matlab-detected">Looking for MATLAB on PATH…</p>
      <p>Run these commands in the MATLAB Command Window to check the add-on and its Python connection.</p>
      <textarea id="matlab-checks" rows="4" readonly aria-label="MATLAB diagnostic commands">which CivKit -all
pyenv
civkit.version()</textarea>
      <div class="host-actions">${action("matlab-copy-checks", "Copy commands")}</div>
      <ul>
        <li>If <code>which</code> cannot find CivKit, install the toolbox from Setup &amp; install.</li>
        <li>If several copies appear, remove the source checkout from the MATLAB path to use the installed toolbox.</li>
        <li>If the version check fails, set <code>pyenv</code> to a Python release supported by your MATLAB version and install the CivKit wheel into that environment. Then select Reconnect in the workbench.</li>
      </ul>
    </div>`);
  task(field("#matlab-copy-checks"), status, () => copy(field("#matlab-checks"), status));
  invoke("host_paths").then(({ matlab }) => {
    field("#matlab-detected").textContent = matlab ? `MATLAB on PATH: ${matlab}` : "MATLAB was not found on PATH. Open it from its usual shortcut to run the checks.";
  }).catch(error => { status.textContent = String(error); });
}

export function renderMatlabPreview(container) {
  container.innerHTML = `
    <p class="eyebrow host-caption">MATLAB workbench preview</p>
    <section class="matlab-preview" aria-label="MATLAB CivKit workbench preview">
      <header class="matlab-preview-header">
        <h1 tabindex="-1">CivKit</h1>
        <span>Engine 0.2.0 | 15 calculations | Offline</span>
        <button type="button" disabled>Reconnect</button>
      </header>
      <div class="matlab-preview-tabs" role="group" aria-label="Workbench views">
        <button type="button" aria-pressed="true" data-matlab-tab="calculations">Calculations</button>
        <button type="button" aria-pressed="false" data-matlab-tab="dxf">DXF review</button>
      </div>
      <div class="matlab-preview-pane" data-matlab-pane="calculations">
        <div class="matlab-preview-toolbar">
          <label for="matlab-preview-method">Calculation</label>
          <select id="matlab-preview-method" disabled><option>Loading calculations…</option></select>
          <button type="button" disabled>Run calculation</button>
        </div>
        <div class="matlab-preview-columns">
          <fieldset><legend>Inputs</legend></fieldset>
          <div class="matlab-preview-result">
            <div class="matlab-preview-tabs" role="group" aria-label="Calculation results">
              <button type="button" aria-pressed="true" data-matlab-result="outputs">Outputs</button>
              <button type="button" aria-pressed="false" data-matlab-result="trace">Method and trace</button>
            </div>
            <table data-result-pane="outputs"><thead><tr><th>Output</th><th>Value</th><th>Unit</th></tr></thead></table>
            <textarea data-result-pane="trace" rows="5" aria-label="Method and trace" readonly hidden></textarea>
          </div>
        </div>
      </div>
      <div class="matlab-preview-pane" data-matlab-pane="dxf" hidden>
        <div class="matlab-preview-toolbar">
          <span>Open a DXF to review quantities and findings.</span>
          <button type="button" disabled>Open DXF</button>
          <button type="button" disabled>Export CSV</button>
        </div>
        <table><thead><tr><th>Layer</th><th>Quantity</th><th>Value</th><th>Unit</th></tr></thead></table>
        <table><thead><tr><th>Level</th><th>Code</th><th>Layer</th><th>Count</th><th>Message</th></tr></thead></table>
      </div>
      <footer><div>Ready</div><div>CivKit results support, and do not replace, the judgement of a qualified engineer.</div></footer>
    </section>`;
  const methodSelect = container.querySelector("#matlab-preview-method");
  invoke("calculations").then(descriptors => {
    if (!container.isConnected || !methodSelect) return;
    methodSelect.replaceChildren(...descriptors.map(d => {
      const opt = document.createElement("option");
      opt.value = d.id;
      opt.textContent = d.title;
      return opt;
    }));
  }).catch(() => {});
  for (const [buttonKey, paneKey] of [["matlabTab", "matlabPane"], ["matlabResult", "resultPane"]]) {
    const attribute = key => key.replace(/[A-Z]/g, match => `-${match.toLowerCase()}`);
    const buttons = container.querySelectorAll(`[data-${attribute(buttonKey)}]`);
    const panes = container.querySelectorAll(`[data-${attribute(paneKey)}]`);
    for (const button of buttons) {
      button.addEventListener("click", () => {
        for (const tab of buttons) tab.setAttribute("aria-pressed", String(tab === button));
        for (const pane of panes) pane.hidden = pane.dataset[paneKey] !== button.dataset[buttonKey];
      });
    }
  }
  container.querySelector("h1").focus();
}
