import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import previews from "./host-previews.json";
import { idleSettings, jupyterSettings, matlabSetup, matlabTroubleshoot, mcpSettings, pythonEditorSetup, renderMatlabPreview } from "./integration-tools";
import { pythonEditor, renderPythonPreview } from "./python-editor-preview";

const hosts = [
  { id: "cad", name: "AutoCAD", badge: "AC", detail: "Read-only drawing palette" },
  { id: "civil", name: "Civil 3D", badge: "C3", detail: "Drawing-unit review" },
  { id: "jupyter", name: "Jupyter", badge: "Ju", detail: "Local notebooks" },
  { id: "matlab", name: "MATLAB", badge: "Mx", detail: "CivKit workbench" },
  { id: "python", name: "Python", badge: "Py", detail: `IDLE shell and ${pythonEditor}` },
  { id: "mcp", name: "AI assistant", badge: "AI", detail: "Local MCP server and widget" },
];

const hostById = Object.fromEntries(hosts.map(host => [host.id, host]));
const hostList = document.getElementById("apps-screen");
const hostScreen = document.getElementById("host-screen");
const homePins = document.getElementById("home-pins");

function loadPreferences() {
  const defaults = { enabled: hosts.map(host => host.id), pins: ["cad", "jupyter", "matlab"], jupyterPython: "", idlePython: "" };
  try {
    const saved = JSON.parse(localStorage.getItem("civkit-preview-integrations"));
    if (!Array.isArray(saved?.enabled) || !Array.isArray(saved?.pins)) return defaults;
    const enabled = hosts.map(host => host.id).filter(id => id === "mcp" || saved.enabled.includes(id));
    const pins = [...new Set(saved.pins.filter(id => enabled.includes(id)))].slice(0, 3);
    return {
      enabled, pins,
      jupyterPython: typeof saved.jupyterPython === "string" ? saved.jupyterPython : "",
      idlePython: typeof saved.idlePython === "string" ? saved.idlePython : "",
    };
  } catch {
    return defaults;
  }
}
const preferences = loadPreferences();

export function integrationViews(navigate, detail, motion) {
  let widgetEnabled = false;
  let widgetBusy = false;
  let jupyterBusy = false;
  const isJupyterEnabled = () => preferences.enabled.includes("jupyter");
  const save = () => localStorage.setItem("civkit-preview-integrations", JSON.stringify(preferences));
  const update = () => {
    save();
    renderApps();
    renderPins();
  };

  const cardLabel = ({ badge, name, detail: description }) =>
    `<span class="host-badge" aria-hidden="true">${badge}</span><span><strong>${name}</strong><small>${description}</small></span>`;
  const tool = (id, label, attrs = "") =>
    `<button class="button button-secondary" data-tool="${id}" ${attrs}>${label}</button>`;

  function hostActions(id, enabled) {
    if (id === "jupyter") return `<div class="host-actions">${tool("jupyter-settings", "Settings")}${tool("jupyter-launch", "Launch Jupyter", !enabled || jupyterBusy ? "disabled" : "")}</div>`;
    if (id === "matlab") return `<div class="host-actions">
      <button class="button button-secondary" data-host="matlab">Preview interface ↗</button>
      ${tool("matlab-setup", "Setup &amp; install")}
      ${tool("matlab-help", "Troubleshoot")}
    </div>`;
    if (id === "python") return `<div class="host-actions">
      ${tool("idle-settings", "IDLE setup &amp; launch")}
      ${tool("python-editor", `${pythonEditor} setup &amp; install`)}
      <button class="button button-secondary" data-host="python">Preview ${pythonEditor}</button>
    </div>`;
    if (id === "mcp") return `<div class="host-actions">${tool("mcp-settings", "MCP integration")}${tool("widget", "Desktop widget", `aria-pressed="${widgetEnabled}" ${widgetBusy ? "disabled" : ""}`)}</div>`;
    return `<button class="button button-secondary" data-host="${id}">Preview interface <span aria-hidden="true">↗</span></button>`;
  }

  function renderPins() {
    homePins.innerHTML = preferences.pins.length
      ? preferences.pins.map(id => `<button class="work-row host-row" data-host="${id}">${cardLabel(hostById[id])}<span aria-hidden="true">↗</span></button>`).join("")
      : "<p>Pin an interface from Manage apps.</p>";
  }

  function renderApps() {
    hostList.innerHTML = `
      <p class="eyebrow">Workspace / Apps</p>
      <h1 tabindex="-1">App integrations</h1>
      <p class="lede">Set up integrations and pin Home shortcuts.</p>
      <div class="integration-grid">
        ${hosts.map(host => {
          const enabled = preferences.enabled.includes(host.id);
          const pinned = preferences.pins.includes(host.id);
          return `<article class="panel integration-card">
            <div class="host-line">${cardLabel(host)}</div>
            <div class="integration-row">${host.id === "jupyter"
              ? `<span>Integration</span><span data-jupyter-state="${enabled}">${enabled ? "Enabled" : "Disabled"}</span>`
              : host.id === "mcp"
                ? "<span>Connection</span><span>Local stdio</span>"
                : `<span>Integration</span><button class="text-button" data-enable="${host.id}" aria-label="${host.name} integration" aria-pressed="${enabled}">${enabled ? "Enabled" : "Disabled"}</button>`}</div>
            <div class="integration-row"><span>Home shortcut</span><button class="text-button" data-pin="${host.id}" aria-label="${host.name} Home shortcut" aria-pressed="${pinned}">${pinned ? "Pinned" : "Pin to Home"}</button></div>
            ${hostActions(host.id, enabled)}
          </article>`;
        }).join("")}
      </div>`;
  }

  function pin(id) {
    const at = preferences.pins.indexOf(id);
    if (!preferences.enabled.includes(id)) {
      detail("Home shortcut", "Enable this integration to pin its shortcut.");
    } else if (at !== -1) {
      preferences.pins.splice(at, 1);
      update();
    } else if (preferences.pins.length < 3) {
      preferences.pins.push(id);
      update();
    } else {
      const choices = preferences.pins.map((slot, index) => ({
        label: hostById[slot].name,
        select: () => { preferences.pins[index] = id; update(); hostList.querySelector(`[data-pin="${id}"]`).focus(); },
      }));
      detail("Replace a Home shortcut", "Choose which shortcut to replace.", choices);
    }
  }

  function setJupyterEnabled(enabled) {
    if (enabled !== isJupyterEnabled()) {
      if (enabled) preferences.enabled.push("jupyter");
      else {
        preferences.enabled = preferences.enabled.filter(id => id !== "jupyter");
        preferences.pins = preferences.pins.filter(id => id !== "jupyter");
      }
      save();
      renderPins();
      const state = hostList.querySelector("[data-jupyter-state]");
      if (state) {
        state.dataset.jupyterState = String(enabled);
        state.textContent = enabled ? "Enabled" : "Disabled";
      }
      const pin = hostList.querySelector('[data-pin="jupyter"]');
      if (pin && !enabled) {
        pin.textContent = "Pin to Home";
        pin.setAttribute("aria-pressed", "false");
      }
      updateLaunchButton();
    }
  }

  function updateLaunchButton() {
    const button = hostList.querySelector('[data-tool="jupyter-launch"]');
    if (button) button.disabled = !isJupyterEnabled() || jupyterBusy;
  }

  function openJupyterSettings() {
    jupyterSettings(isJupyterEnabled(), setJupyterEnabled, () => preferences.jupyterPython, path => {
      preferences.jupyterPython = path;
      save();
    });
  }

  async function launchJupyter() {
    if (!isJupyterEnabled() || jupyterBusy) return;
    jupyterBusy = true;
    updateLaunchButton();
    try {
      const result = await invoke("launch_jupyter", { python: preferences.jupyterPython || null });
      const name = result.frontend === "jupyterlab" ? "JupyterLab" : "Jupyter Notebook";
      detail("Launch Jupyter", result.already_running
        ? "A Jupyter session launched by CivKit is already running."
        : `${name} started locally and will open in your browser.`);
    } catch (error) {
      detail("Could not launch Jupyter", String(error), [{ label: "Jupyter settings", select: openJupyterSettings }]);
    } finally {
      jupyterBusy = false;
      updateLaunchButton();
    }
  }

  function updateWidgetButton() {
    const button = hostList.querySelector('[data-tool="widget"]');
    if (button) {
      button.disabled = widgetBusy;
      button.setAttribute("aria-pressed", String(widgetEnabled));
    }
  }

  async function toggleWidget() {
    if (widgetBusy) return;
    widgetBusy = true;
    updateWidgetButton();
    try {
      widgetEnabled = await invoke("set_desktop_widget", { enabled: !widgetEnabled });
    } catch (error) {
      detail("Desktop widget", String(error));
    } finally {
      widgetBusy = false;
      updateWidgetButton();
    }
  }

  const tools = {
    "jupyter-settings": openJupyterSettings,
    "jupyter-launch": launchJupyter,
    "matlab-setup": matlabSetup,
    "matlab-help": matlabTroubleshoot,
    "idle-settings": () => idleSettings(() => preferences.idlePython, path => {
      preferences.idlePython = path;
      save();
    }, preferences.enabled.includes("python")),
    "python-editor": pythonEditorSetup,
    "mcp-settings": mcpSettings,
    widget: toggleWidget,
  };

  function act(event) {
    const button = event.target.closest("button");
    if (!button) return;
    const { host, enable, pin: pinId, tool } = button.dataset;
    if (tool) tools[tool]();
    if (host) navigate(host);
    if (enable) {
      const index = preferences.enabled.indexOf(enable);
      if (index === -1) preferences.enabled.push(enable);
      else {
        preferences.enabled.splice(index, 1);
        preferences.pins = preferences.pins.filter(id => id !== enable);
      }
      update();
      hostList.querySelector(`[data-enable="${enable}"]`).focus();
    }
    if (pinId) {
      pin(pinId);
      if (!document.getElementById("detail-dialog").open) hostList.querySelector(`[data-pin="${pinId}"]`).focus();
    }
  }
  homePins.addEventListener("click", act);
  hostList.addEventListener("click", act);
  listen("civkit-widget-closed", () => {
    widgetEnabled = false;
    updateWidgetButton();
  }).catch(error => console.error("Widget state could not be monitored", error));
  listen("civkit-widget-open-mcp", () => navigate("mcp")).catch(error => console.error("Widget shortcut could not be registered", error));

  function renderHost(id) {
    if (id === "python") {
      renderPythonPreview(hostScreen);
      return;
    }
    if (id === "matlab") {
      renderMatlabPreview(hostScreen);
      return;
    }
    const view = previews[id];
    hostScreen.innerHTML = `<p class="eyebrow host-caption">Interface preview</p>
      <div class="host-frame" style="max-width:${view.w}px;aspect-ratio:${view.w}/${view.h}">
        <svg class="host-art" viewBox="0 0 ${view.w} ${view.h}" tabindex="-1" aria-label="${view.name}">
          ${motion() ? view.art : view.stillArt}
        </svg>
      </div>`;
    const frame = hostScreen.querySelector(".host-frame");
    for (const hit of view.hits) {
      const button = document.createElement("button");
      button.type = "button";
      button.className = "host-hotspot";
      button.textContent = hit.s;
      button.style.cssText = `left:${hit.x/view.w*100}%;top:${hit.y/view.h*100}%;width:${hit.w/view.w*100}%;height:${hit.h/view.h*100}%`;
      if (hit.action.startsWith("fix:") || hit.action === "chat") {
        button.disabled = true;
        button.title = hit.action === "chat" ? "External chat is unavailable in this preview." : "This preview is read-only.";
      } else {
        button.addEventListener("click", () => navigate(hit.action === "drawing" ? "site" : hit.action));
      }
      frame.append(button);
    }
    frame.querySelector("svg").focus();
  }
  renderPins();
  return { renderApps, renderHost, openJupyterSettings, mcpSettings, isHost: id => Object.hasOwn(hostById, id) };
}
