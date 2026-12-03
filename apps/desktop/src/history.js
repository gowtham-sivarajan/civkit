import { invoke } from "@tauri-apps/api/core";
import { drawingLabel } from "./drawing-label";

export function historyView(openEntry) {
  const list = document.getElementById("history-list");
  const status = document.getElementById("history-status");
  const older = document.getElementById("history-more");
  const formatDate = new Intl.DateTimeFormat(undefined, { dateStyle: "medium", timeStyle: "short" });
  let cursor = null;
  let generation = 0;
  let opening = false;

  function row(entry) {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "work-row";
    button.dataset.historyId = entry.id;
    const badge = document.createElement("span");
    badge.className = "host-badge";
    badge.textContent = entry.kind === "drawing" ? "DXF" : "ƒx";
    badge.setAttribute("aria-hidden", "true");
    const info = document.createElement("span");
    const name = document.createElement("strong");
    name.textContent = entry.kind === "drawing" ? drawingLabel(entry.title) : entry.title;
    const detail = document.createElement("small");
    detail.textContent = entry.detail;
    info.append(name, detail);
    const date = document.createElement("time");
    date.className = "row-kind";
    const parsed = new Date(entry.recorded_at);
    if (Number.isFinite(parsed.valueOf())) {
      date.dateTime = entry.recorded_at;
      date.textContent = formatDate.format(parsed);
    }
    const arrow = document.createElement("span");
    arrow.textContent = "›";
    arrow.setAttribute("aria-hidden", "true");
    button.append(badge, info, date, arrow);
    button.addEventListener("click", async () => {
      if (opening) return;
      opening = true;
      status.textContent = "";
      button.disabled = true;
      try {
        await openEntry(entry.id);
      } catch (error) {
        status.textContent = `Could not reopen saved work. ${String(error)}`;
      } finally {
        button.disabled = false;
        opening = false;
      }
    });
    return button;
  }

  async function load(append = false) {
    const request = ++generation;
    const before = append ? cursor : null;
    if (!append) {
      cursor = null;
      list.replaceChildren();
      older.hidden = true;
    }
    older.disabled = true;
    status.textContent = "";
    try {
      const result = await invoke("list_history", { before });
      if (request !== generation) return;
      const buttons = result.entries.map(row);
      list.append(...buttons);
      cursor = result.next;
      if (append) buttons[0]?.focus();
      status.textContent = list.childElementCount ? "" : "Completed calculations and opened drawings appear here.";
    } catch (error) {
      if (request !== generation) return;
      status.textContent = `Could not read recent work. ${String(error)}`;
    } finally {
      if (request === generation) {
        older.hidden = !cursor;
        older.disabled = false;
      }
    }
  }

  older.addEventListener("click", () => load(true));
  return { refresh: () => load() };
}
