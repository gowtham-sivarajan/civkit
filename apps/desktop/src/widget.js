import { invoke } from "@tauri-apps/api/core";
import "./style.css";

document.querySelector(".widget-panel").addEventListener("click", async event => {
  const button = event.target.closest("[data-widget-action]");
  if (!button) return;
  const status = document.getElementById("widget-status");
  status.textContent = "";
  try {
    await invoke("show_civkit", { openMcp: button.dataset.widgetAction === "mcp" });
  } catch (error) {
    status.textContent = String(error);
  }
});
