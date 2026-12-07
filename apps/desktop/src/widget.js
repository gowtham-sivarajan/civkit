// Provenance: OpenAI Codex (GPT-6, runtime model ID unavailable), last edited 2026-12-04 17:55 IST.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { orbRenderer } from "./orb-renderer";
import "./style.css";
import "./widget.css";

const dock = document.querySelector(".orb-dock");
const activity = document.getElementById("orb-activity");
const task = document.getElementById("orb-task");
const status = document.getElementById("orb-status");
const valueActions = document.getElementById("orb-value-actions");
const valueDialog = document.getElementById("orb-values");
const valueTitle = document.getElementById("orb-value-title");
const outputSelect = document.getElementById("orb-output");
const valueText = document.getElementById("orb-value-text");
const copyNote = document.getElementById("orb-copy-note");
const drawOrb = orbRenderer(document.getElementById("desktop-orb-mark"), { followActivity: true });
const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");
let current = { phase: "idle", message: "Ready offline", motion: false, value: null };
let eventReceived = false;
let valueKey;

function updateSelection() {
  const output = current.value?.outputs[outputSelect.selectedIndex];
  valueText.value = output ? [output.value, output.unit].filter(Boolean).join(" ") : "";
  copyNote.hidden = true;
  for (const button of dock.querySelectorAll('[data-orb-action="copy"]')) {
    button.title = output ? `Copy ${output.label.toLowerCase()}` : "Copy value";
    button.textContent = "Copy value";
  }
}

function renderValue(value) {
  const key = JSON.stringify(value);
  if (key === valueKey) return;
  valueKey = key;
  valueActions.hidden = !value?.outputs.length;
  if (valueActions.hidden) {
    if (valueDialog.open) valueDialog.close();
    outputSelect.replaceChildren();
  } else {
    valueTitle.textContent = value.title;
    outputSelect.replaceChildren(...value.outputs.map(output => new Option(output.label)));
    outputSelect.selectedIndex = Math.max(0, value.outputs.findIndex(output => !output.list));
  }
  updateSelection();
}

function render(update = current) {
  current = update;
  const { phase, message, motion, workspace_active, value } = current;
  const animate = motion && !reducedMotion.matches;
  document.documentElement.dataset.motion = animate ? "on" : "off";
  dock.dataset.phase = phase;
  activity.hidden = phase === "idle";
  task.textContent = phase === "idle" ? "" : message;
  task.title = task.textContent;
  status.textContent = phase === "idle" ? "CivKit is idle." : message;
  drawOrb(phase, animate, workspace_active);
  renderValue(value);
}

async function start() {
  await listen("civkit-orb-status", ({ payload }) => {
    eventReceived = true;
    render(payload);
  });
  const snapshot = await invoke("orb_status");
  if (!eventReceived) render(snapshot);
}

function showError(error) {
  render({ ...current, phase: "error", message: String(error) });
}

async function copyValue(button) {
  const text = valueText.value;
  if (!text) return;
  const label = outputSelect.selectedOptions[0]?.textContent || "Value";
  function copied() {
    button.textContent = "Copied";
    status.textContent = `${label} copied.`;
    copyNote.hidden = true;
    setTimeout(() => { button.textContent = "Copy value"; }, 1500);
  }
  try {
    await navigator.clipboard.writeText(text);
    copied();
  } catch {
    if (valueText.value !== text) return;
    if (!valueDialog.open) valueDialog.showModal();
    valueText.focus();
    valueText.select();
    if (document.execCommand("copy")) {
      copied();
    } else {
      copyNote.textContent = "Value selected. Use your copy shortcut.";
      copyNote.hidden = false;
    }
  }
}

start().catch(showError);
reducedMotion.addEventListener("change", () => render());
outputSelect.addEventListener("change", updateSelection);
document.addEventListener("keydown", event => {
  if (event.key === "Escape" && !valueDialog.open) getCurrentWindow().close().catch(showError);
});
dock.addEventListener("click", async event => {
  const button = event.target.closest("[data-orb-action]");
  if (!button) return;
  try {
    const action = button.dataset.orbAction;
    if (action === "close") await getCurrentWindow().close();
    else if (action === "view") valueDialog.showModal();
    else if (action === "copy") await copyValue(button);
    else await invoke("show_civkit", { openMcp: action === "mcp" });
  } catch (error) {
    showError(error);
  }
});
