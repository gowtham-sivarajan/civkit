import previews from "./host-previews.json";

const hosts = [
  { id: "cad", name: "AutoCAD", badge: "AC", detail: "Read-only drawing palette" },
  { id: "civil", name: "Civil 3D", badge: "C3", detail: "Drawing-unit review" },
  { id: "jupyter", name: "Jupyter", badge: "Ju", detail: "Notebook output" },
  { id: "matlab", name: "MATLAB", badge: "Mx", detail: "Live Editor output" },
  { id: "python", name: "Python", badge: "Py", detail: "Terminal result" },
  { id: "mcp", name: "AI assistant", badge: "AI", detail: "MCP tool result" },
];

const hostById = Object.fromEntries(hosts.map(host => [host.id, host]));
const hostList = document.getElementById("apps-screen");
const hostScreen = document.getElementById("host-screen");
const homePins = document.getElementById("home-pins");

function loadPreferences() {
  const defaults = { enabled: hosts.map(host => host.id), pins: ["cad", "jupyter", "matlab"] };
  try {
    const saved = JSON.parse(localStorage.getItem("civkit-preview-integrations"));
    if (!Array.isArray(saved?.enabled) || !Array.isArray(saved?.pins)) return defaults;
    const enabled = hosts.map(host => host.id).filter(id => saved.enabled.includes(id));
    const pins = [...new Set(saved.pins.filter(id => enabled.includes(id)))].slice(0, 3);
    return { enabled, pins };
  } catch {
    return defaults;
  }
}
const preferences = loadPreferences();

export function integrationViews(navigate, detail, motion) {
  const update = () => {
    localStorage.setItem("civkit-preview-integrations", JSON.stringify(preferences));
    renderApps();
    renderPins();
  };

  const cardLabel = ({ badge, name, detail: description }) =>
    `<span class="host-badge" aria-hidden="true">${badge}</span><span><strong>${name}</strong><small>${description}</small></span>`;

  function renderPins() {
    homePins.innerHTML = preferences.pins.length
      ? preferences.pins.map(id => `<button class="work-row host-row" data-host="${id}">${cardLabel(hostById[id])}<span aria-hidden="true">↗</span></button>`).join("")
      : "<p>Pin an interface from Manage apps.</p>";
  }

  function renderApps() {
    hostList.innerHTML = `
      <p class="eyebrow">Workspace / Apps</p>
      <h1 tabindex="-1">App integrations</h1>
      <p class="lede">Enable integrations, pin home shortcuts, and preview each host interface.</p>
      <div class="integration-grid">
        ${hosts.map(host => {
          const enabled = preferences.enabled.includes(host.id);
          const pinned = preferences.pins.includes(host.id);
          return `<article class="panel integration-card">
            <div class="host-line">${cardLabel(host)}</div>
            <div class="integration-row"><span>Integration</span><button class="text-button" data-enable="${host.id}" aria-label="${host.name} integration" aria-pressed="${enabled}">${enabled ? "Enabled" : "Disabled"}</button></div>
            <div class="integration-row"><span>Home shortcut</span><button class="text-button" data-pin="${host.id}" aria-label="${host.name} Home shortcut" aria-pressed="${pinned}">${pinned ? "Pinned" : "Pin to Home"}</button></div>
            <button class="button button-secondary" data-host="${host.id}">Preview interface <span aria-hidden="true">↗</span></button>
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

  function act(event) {
    const button = event.target.closest("button");
    if (!button) return;
    const { host, enable, pin: pinId } = button.dataset;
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

  function renderHost(id) {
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
  return { renderApps, renderHost, isHost: id => Object.hasOwn(hostById, id) };
}
