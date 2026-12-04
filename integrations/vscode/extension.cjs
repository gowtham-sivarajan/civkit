// Provenance: OpenAI Codex (GPT-6, runtime model ID unavailable), last edited 2026-12-04 23:18 IST.
const { execFile } = require("node:child_process");
const fs = require("node:fs/promises");
const path = require("node:path");
const { randomBytes } = require("node:crypto");
const vscode = require("vscode");

const interpreterKey = "civkit.pythonPath";
const maxRequestBytes = 1024 * 1024;
const desktop = path.resolve(__dirname, "../../apps/desktop");

function readReferences() {
  return fs.readFile(path.join(__dirname, "ui", "reference-examples.json"), "utf8")
    .catch(error => {
      if (error.code !== "ENOENT") throw error;
      return fs.readFile(path.join(desktop, "src", "reference-examples.json"), "utf8");
    });
}

function runEngine(python, message) {
  if (!python) throw new Error("Select a Python interpreter with the CivKit wheel installed.");
  const input = JSON.stringify(message);
  if (Buffer.byteLength(input) > maxRequestBytes) throw new Error("The calculation request exceeds 1 MiB.");
  return new Promise((resolve, reject) => {
    const child = execFile(python, ["-I", "-X", "utf8", path.join(__dirname, "engine.py")], {
      cwd: __dirname, windowsHide: true, timeout: 20_000, maxBuffer: 8 * 1024 * 1024,
    }, (error, stdout, stderr) => {
      if (error) {
        reject(new Error(error.killed
          ? "Python did not return a result within the time or output limit."
          : `Could not run CivKit with the selected interpreter. ${stderr.trim() || error.message}`));
        return;
      }
      try {
        const reply = JSON.parse(stdout);
        if (reply.error) throw new Error(reply.error);
        resolve(reply.value);
      } catch (failure) {
        reject(failure);
      }
    });
    child.stdin.on("error", () => {}); // The exit callback handles a failed or early Python exit.
    child.stdin.end(input, "utf8");
  });
}

function parseRequest(value) {
  if (typeof value === "string" && Buffer.byteLength(value) > maxRequestBytes) {
    throw new Error("The calculation request exceeds 1 MiB.");
  }
  const request = typeof value === "string" ? JSON.parse(value) : value;
  if (!request || typeof request.id !== "string" || !request.inputs || typeof request.inputs !== "object" || Array.isArray(request.inputs)) {
    throw new Error("Use a JSON object with a calculation id and an inputs object.");
  }
  return request;
}

function activate(context) {
  let panel;
  const python = () => context.globalState.get(interpreterKey);
  async function choosePython() {
    const paths = await vscode.window.showOpenDialog({
      title: "Select the Python executable with CivKit installed",
      canSelectMany: false, openLabel: "Select Python",
      filters: process.platform === "win32" ? { Executables: ["exe"] } : undefined,
    });
    if (paths?.[0]?.scheme === "file") await context.globalState.update(interpreterKey, paths[0].fsPath);
    return python();
  }

  async function postCatalog(view) {
    const interpreter = python();
    await view.postMessage({ type: "interpreter", interpreter: interpreter || "" });
    if (!interpreter) return;
    const [catalog, references] = await Promise.all([
      runEngine(interpreter, { operation: "catalog" }),
      readReferences(),
    ]);
    if (interpreter === python()) {
      await view.postMessage({ type: "catalog", ...catalog, examples: JSON.parse(references).examples });
    }
  }

  async function openOutput(language, content) {
    if (typeof content !== "string" || Buffer.byteLength(content) > 8 * maxRequestBytes) {
      throw new Error("The report exceeds the document size limit.");
    }
    const document = await vscode.workspace.openTextDocument({ language, content });
    await vscode.window.showTextDocument(document, { viewColumn: vscode.ViewColumn.Beside, preview: false });
  }

  async function copyOutput(view, values) {
    if (!Array.isArray(values) || !values.length || values.some(value =>
      typeof value?.label !== "string" || typeof value?.text !== "string")) return;
    const picked = values.length === 1 ? values[0] : await vscode.window.showQuickPick(
      values.map(value => ({ ...value, description: value.text.length <= 80 ? value.text : "List output" })),
      { placeHolder: "Choose a CivKit result to copy" },
    );
    if (!picked) return;
    await vscode.env.clipboard.writeText(picked.text);
    await view.postMessage({ type: "handoff", text: picked.label + " copied." });
  }

  async function openWorkbench() {
    if (panel) {
      panel.reveal();
      return panel.webview;
    }
    const [template, packagedOrb] = await Promise.all([
      fs.readFile(path.join(__dirname, "ui", "workbench.html"), "utf8"),
      fs.access(path.join(__dirname, "ui", "orb.png")).then(() => true, () => false),
    ]);
    if (panel) {
      panel.reveal();
      return panel.webview;
    }
    const ui = vscode.Uri.joinPath(context.extensionUri, "ui");
    const orb = packagedOrb ? vscode.Uri.joinPath(ui, "orb.png") : vscode.Uri.file(path.join(desktop, "public", "orb", "poster.png"));
    panel = vscode.window.createWebviewPanel("civkit.workbench", "CivKit Workbench", vscode.ViewColumn.Active, {
      enableScripts: true, localResourceRoots: packagedOrb ? [ui] : [ui, vscode.Uri.file(path.dirname(orb.fsPath))],
      retainContextWhenHidden: true,
    });
    const view = panel.webview;
    panel.onDidDispose(() => { panel = undefined; });
    view.onDidReceiveMessage(async message => {
      try {
        if (message.type === "ready") await postCatalog(view);
        if (message.type === "select") {
          await choosePython();
          await postCatalog(view);
        }
        if (message.type === "calculate") {
          const request = parseRequest(message.request);
          const result = await runEngine(python(), { operation: "calculate", worksheet: true, request });
          await view.postMessage({ type: "result", run: message.run, result });
        }
        if (message.type === "copy") await copyOutput(view, message.values);
        if (message.type === "markdown") await openOutput("markdown", message.text);
        if (message.type === "python") {
          const request = parseRequest(message.request);
          const literal = JSON.stringify(JSON.stringify(request));
          await openOutput("python", [
            "import json",
            "import civkit",
            "",
            "request = json.loads(" + literal + ")",
            "result = civkit.call(",
            '    request["id"], version=request.get("version"),',
            '    output_units=request.get("output_units"), **request["inputs"],',
            ")",
            "print(json.dumps(result.to_dict(), indent=2))",
            "",
          ].join("\n"));
        }
      } catch (error) {
        const handoff = ["copy", "markdown", "python"].includes(message.type);
        await view.postMessage({ type: handoff ? "handoff" : "error", run: message.run, text: error.message });
      }
    });
    const nonce = randomBytes(18).toString("base64");
    view.html = template
      .replace("{{policy}}", `default-src 'none'; img-src ${view.cspSource}; style-src ${view.cspSource}; script-src 'nonce-${nonce}'`)
      .replace("{{style}}", view.asWebviewUri(vscode.Uri.joinPath(ui, "workbench.css")).toString())
      .replace("{{orb}}", view.asWebviewUri(orb).toString())
      .replace("{{script}}", `<script type="module" nonce="${nonce}" src="${view.asWebviewUri(vscode.Uri.joinPath(ui, "workbench.js"))}"></script>`);
    return view;
  }

  function command(name, action) {
    context.subscriptions.push(vscode.commands.registerCommand(name, async () => {
      try { await action(); }
      catch (error) { vscode.window.showErrorMessage(`CivKit: ${error.message}`); }
    }));
  }

  command("civkit.workbench", openWorkbench);
  command("civkit.selectPython", async () => {
    await choosePython();
    if (panel) await postCatalog(panel.webview);
  });
  command("civkit.calculateSelection", async () => {
    const editor = vscode.window.activeTextEditor;
    if (!editor || editor.selection.isEmpty) throw new Error("Select a CivKit calculation request in the editor.");
    const request = parseRequest(editor.document.getText(editor.selection));
    const interpreter = python();
    const catalog = await runEngine(interpreter, { operation: "catalog" });
    const result = await vscode.window.withProgress({ location: vscode.ProgressLocation.Notification, title: "CivKit calculation" },
      () => runEngine(interpreter, { operation: "calculate", request }));
    const document = await vscode.workspace.openTextDocument({
      language: "markdown",
      content: ["# CivKit calculation", "", catalog.disclaimer, "", "```json", JSON.stringify(result, null, 2), "```", ""].join("\n"),
    });
    await vscode.window.showTextDocument(document, { viewColumn: vscode.ViewColumn.Beside });
  });
}

module.exports = { activate };
