// Provenance: OpenAI Codex (GPT-6, runtime model ID unavailable), last edited 2026-12-04 17:55 IST.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getAllWebviewWindows } from "@tauri-apps/api/webviewWindow";

export function desktopOrb(toggle, openMcp, detail) {
  let enabled = false;
  let pending = false;
  let userChangedOrb = false;
  let previous;
  let updates = Promise.resolve();

  function syncToggle() {
    toggle.disabled = pending;
    toggle.setAttribute("aria-pressed", String(enabled));
  }

  toggle.addEventListener("click", async () => {
    userChangedOrb = true;
    pending = true;
    syncToggle();
    try {
      enabled = await invoke("set_desktop_orb", { enabled: !enabled });
    } catch (error) {
      detail("Desktop orb", String(error));
    } finally {
      pending = false;
      syncToggle();
    }
  });

  listen("civkit-orb-closed", () => {
    userChangedOrb = true;
    enabled = false;
    syncToggle();
  }).catch(console.error);
  listen("civkit-orb-open-mcp", openMcp).catch(console.error);
  getAllWebviewWindows().then(windows => {
    if (userChangedOrb) return;
    enabled = windows.some(window => window.label === "civkit-orb");
    syncToggle();
  }).catch(console.error);

  return status => {
    const key = JSON.stringify(status);
    if (key === previous) return;
    previous = key;
    updates = updates
      .then(() => invoke("update_orb_status", { status }))
      .catch(error => console.error("Could not synchronize the desktop orb", error));
  };
}
