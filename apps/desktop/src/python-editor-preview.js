// Provenance: OpenAI Codex (GPT-6, runtime model ID unavailable), last edited 2026-12-10 22:50 IST by Google Gemini (runtime model ID unavailable).
import { invoke } from "@tauri-apps/api/core";
import workbench from "../../../integrations/vscode/ui/workbench.html?raw";
import workbenchStyle from "../../../integrations/vscode/ui/workbench.css?raw";
import { mountWorkbench } from "../../../integrations/vscode/ui/workbench.js";
import earthwork from "../../../integrations/xcode/CivKitSourceEditor/earthwork.py?raw";
import examples from "./reference-examples.json";

const isMac = /Macintosh|MacIntel/i.test(navigator.userAgent + navigator.platform);
export const pythonEditor = isMac ? "Xcode" : "VS Code";

export function renderPythonPreview(screen) {
  screen.innerHTML = `<p class="eyebrow host-caption">Interface preview</p>
    <h1 tabindex="-1">CivKit in ${pythonEditor}</h1>
    <div class="editor-preview"></div>`;
  const frame = screen.querySelector(".editor-preview");
  if (isMac) {
    frame.classList.add("xcode-preview");
    frame.innerHTML = `<div class="editor-menu" aria-label="Xcode menu path">
      <span>Editor</span><span aria-hidden="true">></span><strong>CivKit</strong>
    </div>
    <div class="xcode-preview-body">
      <ul aria-label="CivKit source editor commands">
        <li>Insert CivKit Import</li>
        <li class="editor-current">Insert Earthwork Worksheet</li>
        <li>Insert DXF Review</li>
      </ul>
      <div class="editor-buffer"><span>earthwork.py</span><pre><code></code></pre></div>
    </div>`;
    frame.querySelector("code").textContent = earthwork.trimEnd();
  } else {
    const template = new DOMParser().parseFromString(workbench.replace("{{script}}", ""), "text/html");
    const sample = template.querySelector("main");
    const preview = document.createElement("div");
    const shadow = preview.attachShadow({ mode: "open" });
    const style = document.createElement("style");
    style.textContent = workbenchStyle;
    const content = document.createElement("div");
    content.className = "workbench-body";
    content.append(sample);
    shadow.append(style, content);
    const tab = document.createElement("div");
    tab.className = "editor-menu";
    tab.textContent = "VS Code / CivKit Workbench";
    frame.append(tab, preview);
    populateVsCodePreview(shadow);
  }
  screen.querySelector("h1").focus();
}

async function populateVsCodePreview(shadow) {
  const example = examples.examples.find(item => item.key === "average_end_area:wikibooks-ex1");
  const { request } = example;
  const preview = mountWorkbench(shadow, () => {}, { preview: true, orb: "/orb/poster.png" });
  preview.receive({ type: "interpreter", interpreter: "Local sample" });
  try {
    const [catalog, result] = await Promise.all([
      invoke("calculations"),
      invoke("calculate", { request: JSON.stringify(request), saveToHistory: false }),
    ]);
    const calculation = catalog.find(item => item.id === request.id && item.version === request.version);
    const response = JSON.parse(result.response);
    if (!calculation || !response.outputs) throw new Error("The Earthwork sample is unavailable.");
    preview.receive({
      type: "catalog", version: response.civkit_version, calculations: catalog, examples: examples.examples,
      disclaimer: "CivKit results support, and do not replace, the judgement of a qualified engineer.",
    });
    preview.showPreview({ request, response });
  } catch (error) {
    preview.receive({ type: "error", text: String(error) });
  }
}
