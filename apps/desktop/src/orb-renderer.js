// Provenance: OpenAI Codex (GPT-6, runtime model ID unavailable), last edited 2026-12-04 17:55 IST.
// The header keeps the moving mark. The floating orb follows the current task.
export function orbRenderer(mark, { followActivity = false } = {}) {
  let frame;
  let loaded = false;
  let motion = false;
  let failed = false;
  const preset = () => {
    const phase = mark.dataset.state;
    if (mark.hasAttribute("data-workspace")) {
      return phase === "waiting" || phase === "error" ? `thinking-${phase}` : "thinking";
    }
    return followActivity && phase !== "working" ? phase : "thinking";
  };

  function sendPreset() {
    if (!loaded) return;
    const origin = location.origin === "null" ? "*" : location.origin;
    frame?.contentWindow?.postMessage({ type: "orb-state", state: preset() }, origin);
  }

  function render() {
    if (failed || document.hidden || !motion) {
      frame?.remove();
      frame = undefined;
      loaded = false;
      delete mark.dataset.live;
      return;
    }
    if (!frame) {
      frame = document.createElement("iframe");
      frame.title = "CivKit orb animation";
      frame.tabIndex = -1;
      frame.setAttribute("aria-hidden", "true");
      frame.src = `/orb/renderer.html?state=${preset()}`;
      const mounted = frame;
      frame.addEventListener("load", () => {
        if (frame !== mounted) return;
        loaded = true;
        sendPreset();
      });
      mark.append(frame);
    }
    sendPreset();
  }

  window.addEventListener("message", event => {
    if (!frame || event.source !== frame.contentWindow || event.origin !== location.origin) return;
    if (event.data === "orb-painted") {
      mark.dataset.live = "";
    } else if (event.data === "orb-failed") {
      failed = true;
      render();
    }
  });
  document.addEventListener("visibilitychange", render);

  return (phase, motionEnabled, workspaceActive = false) => {
    mark.dataset.state = phase;
    mark.toggleAttribute("data-workspace", workspaceActive);
    motion = motionEnabled;
    render();
  };
}
