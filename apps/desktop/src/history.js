// Provenance: OpenAI Codex (GPT-6, runtime model ID unavailable), last edited 2026-12-04 17:23 IST.
import { invoke } from "@tauri-apps/api/core";
import { drawingLabel } from "./drawing-label";

export function historyView(openEntry, { prefix = "history", drawingsOnly = false, previewSize = 0 } = {}) {
  const list = document.getElementById(`${prefix}-list`);
  const status = document.getElementById(`${prefix}-status`);
  const older = document.getElementById(`${prefix}-more`);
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
    if (previewSize) {
      name.title = name.textContent;
      detail.title = entry.detail;
    }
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

  function clear() {
    generation++;
    cursor = null;
    list.replaceChildren();
    older.hidden = true;
    status.textContent = "";
  }

  async function load(append = false) {
    if (!append) clear();
    const request = ++generation;
    const before = append ? cursor : null;
    older.disabled = true;
    status.textContent = "";
    try {
      const result = await invoke("list_history", { before, drawingsOnly });
      if (request !== generation) return;
      const entries = previewSize ? result.entries.slice(0, previewSize) : result.entries;
      const buttons = entries.map(row);
      list.append(...buttons);
      cursor = result.next || (result.entries.length > entries.length ? entries.at(-1).id : null);
      if (append) buttons[0]?.focus();
      status.textContent = list.childElementCount ? "" : drawingsOnly
        ? "Opened DXFs appear here."
        : "Completed calculations and opened drawings appear here.";
    } catch (error) {
      if (request !== generation) return;
      status.textContent = `Could not read ${drawingsOnly ? "saved drawings" : "recent work"}. ${String(error)}`;
    } finally {
      if (request === generation) {
        older.hidden = !cursor;
        older.disabled = false;
      }
    }
  }

  if (!previewSize) older.addEventListener("click", () => load(true));
  return { clear, refresh: () => load() };
}
