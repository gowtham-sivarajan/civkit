import workbench from "../../../integrations/vscode/ui/workbench.html?raw";
import workbenchStyle from "../../../integrations/vscode/ui/workbench.css?raw";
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
      <span>Editor</span><span aria-hidden="true">›</span><strong>CivKit</strong>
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
    const { request } = examples.examples.find(example => example.key === "average_end_area:wikibooks-ex1");
    const template = new DOMParser().parseFromString(workbench.replace("{{script}}", ""), "text/html");
    const sample = template.querySelector("main");
    sample.querySelector("#select-python").disabled = true;
    sample.querySelector("#connection").textContent = "Local Python environment";
    sample.querySelector("#method option").textContent = "Earthwork volumes";
    sample.querySelector("#request").value = JSON.stringify(request, null, 2);
    sample.querySelector("#status").textContent = "Earthwork reference result";
    sample.querySelector("#outputs").innerHTML = "<dt>Total cut</dt><dd>4,900 m³</dd><dt>Total fill</dt><dd>0 m³</dd>";
    sample.querySelector("#disclaimer").textContent = "CivKit results support, and do not replace, the judgement of a qualified engineer.";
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
  }
  screen.querySelector("h1").focus();
}
