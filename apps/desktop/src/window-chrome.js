import { getCurrentWindow } from "@tauri-apps/api/window";

const appWindow = getCurrentWindow();
const maximize = document.getElementById("window-maximize");

async function updateMaximize() {
  const maximized = await appWindow.isMaximized();
  maximize.classList.toggle("is-maximized", maximized);
  const label = maximized ? "Restore window" : "Maximize";
  maximize.title = label;
  maximize.setAttribute("aria-label", label);
}

function action(button, run) {
  document.getElementById(button).addEventListener("click", () => {
    run().catch(error => {
      const notice = document.getElementById("app-notice");
      notice.textContent = String(error);
      notice.classList.add("show");
    });
  });
}

action("window-minimize", () => appWindow.minimize());
action("window-maximize", async () => {
  await appWindow.toggleMaximize();
  await updateMaximize();
});
action("window-close", () => appWindow.close());
appWindow.onResized(() => updateMaximize().catch(() => {})).catch(() => {});
updateMaximize().catch(() => {});
