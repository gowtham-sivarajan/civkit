import { invoke } from "@tauri-apps/api/core";

export function workspaceFiles(openFile) {
  const dialog = document.getElementById("workspace-files");
  const folder = document.getElementById("workspace-files-path");
  const up = document.getElementById("workspace-files-up");
  const status = document.getElementById("workspace-files-status");
  const list = document.getElementById("workspace-files-list");
  let root;
  let drawingsOnly;
  let parent;
  let generation = 0;

  function row(entry) {
    const button = document.createElement("button");
    button.className = "work-row host-row";
    button.type = "button";
    const badge = document.createElement("span");
    badge.className = "host-badge";
    badge.textContent = { folder: "▸", drawing: "DXF", csv: "CSV" }[entry.kind];
    if (entry.kind === "folder") badge.setAttribute("aria-hidden", "true");
    const name = document.createElement("strong");
    name.textContent = entry.name;
    const arrow = document.createElement("span");
    arrow.textContent = "›";
    arrow.setAttribute("aria-hidden", "true");
    button.append(badge, name, arrow);
    button.addEventListener("click", async () => {
      if (entry.kind === "folder") return load(entry.path);
      if (entry.kind === "drawing") {
        dialog.close();
        return openFile(entry);
      }
      button.disabled = true;
      status.textContent = "";
      const request = generation;
      try {
        await openFile(entry);
      } catch (error) {
        if (request === generation) status.textContent = String(error);
      } finally {
        button.disabled = false;
        if (request === generation) button.focus();
      }
    });
    return button;
  }

  async function load(path, focus = true) {
    const request = ++generation;
    folder.textContent = path || root;
    if (focus) folder.focus();
    up.disabled = true;
    list.replaceChildren();
    status.textContent = "Loading workspace files…";
    try {
      const result = await invoke("list_workspace_files", { path, drawingsOnly });
      if (request !== generation || !dialog.open) return;
      parent = result.parent;
      up.hidden = parent === null;
      list.append(...result.entries.map(row));
      status.textContent = result.entries.length ? "" : drawingsOnly
        ? "This folder has no drawings."
        : "This folder has no DXF or CSV files.";
    } catch (error) {
      if (request !== generation || !dialog.open) return;
      status.textContent = String(error);
    } finally {
      if (request === generation) up.disabled = false;
    }
  }

  up.addEventListener("click", () => load(parent));

  return (name, onlyDrawings) => {
    if (dialog.open) return;
    root = name;
    drawingsOnly = onlyDrawings;
    parent = null;
    up.hidden = true;
    dialog.showModal();
    load("", false);
  };
}
