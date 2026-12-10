// Provenance: OpenAI Codex (GPT-6, runtime model ID unavailable), last edited 2026-12-10 22:55 IST by Google Gemini (runtime model ID unavailable).
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import "./window-chrome";
import { open } from "@tauri-apps/plugin-dialog";
import "./style.css";
import { EARTHWORK, clearWorksheets, loadCalculations, openWorksheet, reviewMeta, worksheetTitle } from "./worksheet";
import { integrationViews } from "./integrations";
import { historyView } from "./history";
import { planSvg } from "./site-plan";
import { drawingLabel } from "./drawing-label";
import { desktopOrb } from "./desktop-orb";
import { orbRenderer } from "./orb-renderer";
import { workspaceFiles } from "./workspace-files";

const byId = (id) => document.getElementById(id);
const homeScreen = byId("home-screen");
const workspaceScreen = byId("workspace-screen");
const screens = {
  home: homeScreen,
  drawing: workspaceScreen,
  calc: byId("worksheet-screen"),
  apps: byId("apps-screen"),
  host: byId("host-screen"),
};
const reportNode = byId("report");
const loadingNode = byId("loading-panel");
const workspaceError = byId("workspace-error");
const exportMessage = byId("export-message");
const savedCsvName = byId("saved-csv-name");
const savedCsvError = byId("saved-csv-error");
const openSavedCsv = byId("open-saved-csv");
const showSavedCsv = byId("show-saved-csv");
const settings = byId("settings");
const textSize = byId("text-size");
const motionToggle = byId("motion-toggle");
const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");
const renderHeaderOrb = orbRenderer(byId("status-orb"));
const displayNumber = new Intl.NumberFormat(undefined, { maximumSignificantDigits: 15 });

let currentReport = null;
let activeWorkspace = null;
let operationInProgress = false;
let selectedSiteLayer = null;
const activeWork = new Map();
let activityError;
let heldValue;
let exportTask;
let exportSequence = 0;

const unitDetails = [
  ["DRAWING_UNITS_CONFLICT", "Header conflict", "$INSUNITS declares inches and $MEASUREMENT selects metric conventions. Ask the author which unit is intended."],
  ["DRAWING_BLOCK_SCALE_MISMATCH", "Block scale", "The two WINDOW_MM inserts are 1.2 and 1,200 drawing units wide. Confirm whether they represent the same physical size."],
  ["DRAWING_SIZE_OUTLIER", "Area outlier", "The three BUILDING outlines have areas of 96, 100 and 96,000,000 square drawing units. Check the outlying outline’s intended scale."],
  ["DRAWING_DIMENSION_OVERRIDE", "Dimension override", "The dimension displays the literal text “15”, while the measured geometry is 12 drawing units. Check whether the override is intentional."],
];

function detail(title, message, choices = []) {
  byId("detail-title").textContent = title;
  const body = byId("detail-body");
  const explanation = document.createElement("p");
  explanation.textContent = message;
  body.replaceChildren(explanation);
  for (const choice of choices) {
    const button = document.createElement("button");
    button.className = "button button-secondary";
    button.textContent = choice.label;
    button.addEventListener("click", () => {
      byId("detail-dialog").close();
      choice.select();
    });
    body.append(button);
  }
  byId("detail-dialog").showModal();
}

const publishOrbStatus = desktopOrb(byId("desktop-orb-toggle"), () => navigate("mcp"), detail);
const integrations = integrationViews(navigate, detail, () => document.documentElement.dataset.motion === "on", beginWork);
const recentWork = historyView(openSavedWork, { previewSize: 3 });
const recentPane = historyView(openSavedWork, { prefix: "recent" });
const savedDrawings = historyView(openSavedWork, { prefix: "apps-drawings", drawingsOnly: true });
const browseWorkspaceFiles = workspaceFiles(entry => entry.kind === "drawing"
  ? runAnalysis("file", entry.path)
  : openCsvFile(entry.path));
const appsCalculations = byId("apps-calculations");
const navigation = document.querySelector(".sections");
const navigationPill = navigation.querySelector(".nav-selection");
const navPages = ["home", "calc", "drawing", "apps"];
const navMotion = { duration: 240, easing: "cubic-bezier(.2,.75,.35,1)" };
navigation.style.setProperty("--nav-duration", `${navMotion.duration}ms`);
navigation.style.setProperty("--nav-easing", navMotion.easing);
let visiblePage;
let pageSlide;

function syncNavigationPill() {
  const active = navigation.querySelector('[aria-current="page"]');
  if (!active) return;
  navigationPill.style.transform = `translate(${active.offsetLeft}px, ${active.offsetTop}px)`;
  navigationPill.style.width = `${active.offsetWidth}px`;
  navigationPill.style.height = `${active.offsetHeight}px`;
}

const navigationResize = new ResizeObserver(syncNavigationPill);
navigationResize.observe(navigation);
for (const button of navigation.querySelectorAll("button")) navigationResize.observe(button);

function showPage(page, route = page) {
  const sectionIndex = (name) => navPages.indexOf(name === "host" ? "apps" : name);
  const direction = Math.sign(sectionIndex(page) - sectionIndex(visiblePage));
  for (const [name, screen] of Object.entries(screens)) screen.hidden = page !== name;
  for (const section of navPages) {
    const nav = byId(`nav-${section}`);
    if (section === page || (page === "host" && section === "apps")) nav.setAttribute("aria-current", "page");
    else nav.removeAttribute("aria-current");
  }
  syncNavigationPill();
  if (page !== visiblePage) {
    pageSlide?.cancel();
    if (visiblePage && direction && document.documentElement.dataset.motion === "on") {
      pageSlide = screens[page].animate(
        [{ transform: `translateX(${direction * 22}px)`, opacity: .7 }, { transform: "none", opacity: 1 }],
        navMotion,
      );
    }
    visiblePage = page;
  }
  history.replaceState(null, "", `#${route}`);
}

function updateActivity() {
  const tasks = [...activeWork.values()];
  const current = tasks.findLast(task => task.phase === "working") || tasks.at(-1);
  const workspaceActive = Boolean(activeWorkspace);
  const phase = activityError ? "error" : current?.phase ?? (heldValue || workspaceActive ? "working" : "idle");
  const ready = workspaceActive ? `Workspace · ${activeWorkspace.name}` : "Ready · offline";
  const message = activityError || current?.label || (heldValue ? `Result ready · ${heldValue.value.title}` : ready);
  const motion = document.documentElement.dataset.motion === "on";
  const status = byId("status-text");
  status.textContent = message;
  status.title = message;
  renderHeaderOrb(phase, motion, workspaceActive);
  publishOrbStatus({ phase, message, motion, workspace_active: workspaceActive, value: heldValue?.value ?? null });
  for (const id of ["choose-workspace", "exit-workspace"]) {
    byId(id).disabled = operationInProgress || activeWork.size > 0;
  }
}

function beginWork(label, phase = "working") {
  const operation = Symbol();
  activityError = undefined;
  activeWork.set(operation, { label, phase });
  updateActivity();
  return {
    update(nextLabel, nextPhase = "working") {
      if (!activeWork.has(operation)) return;
      activeWork.set(operation, { label: nextLabel, phase: nextPhase });
      updateActivity();
    },
    finish(failure) {
      if (!activeWork.delete(operation)) return;
      if (failure) activityError = failure;
      updateActivity();
    },
  };
}

function holdValue(id, value) {
  if (value) heldValue = { id, value };
  else if (heldValue?.id === id) heldValue = undefined;
  else return;
  updateActivity();
}

async function renderAppsWork() {
  byId("apps-current-drawing").hidden = !currentReport;
  savedDrawings.refresh();
  if (appsCalculations.querySelector("button") || appsCalculations.getAttribute("aria-busy") === "true") return;
  appsCalculations.setAttribute("aria-busy", "true");
  try {
    const descriptors = await loadCalculations();
    byId("apps-calculations-title").textContent = `Calculations (${descriptors.length})`;
    const buttons = descriptors.map(descriptor => {
      const button = document.createElement("button");
      button.type = "button";
      button.dataset.calculation = descriptor.id;
      const name = document.createElement("span");
      name.textContent = descriptor.id === EARTHWORK ? "Earthwork volume" : worksheetTitle(descriptor.title, descriptors);
      const meta = reviewMeta(descriptor.id);
      const tag = document.createElement("span");
      tag.className = `calc-status ${meta.pillClass}`;
      tag.textContent = meta.pillClass === "ok" ? "Reviewed" : "Pending review";
      tag.title = meta.detail;
      const arrow = document.createElement("span");
      arrow.textContent = "›";
      arrow.setAttribute("aria-hidden", "true");
      button.append(name, tag, arrow);
      return button;
    });
    appsCalculations.replaceChildren(...buttons);
  } catch (error) {
    const notice = document.createElement("p");
    notice.setAttribute("role", "status");
    notice.textContent = `Could not load calculations. ${String(error)}`;
    appsCalculations.replaceChildren(notice);
  } finally {
    appsCalculations.setAttribute("aria-busy", "false");
  }
}

function navigate(route, reset = false) {
  if (operationInProgress && route !== "motion") return;
  const [page, calculation] = route.split("/");
  if (page === "home") showHome(true);
  else if (page === "apps") {
    integrations.renderApps();
    showPage("apps");
    renderAppsWork();
    screens.apps.querySelector("h1").focus();
  } else if (page === "calc") {
    showPage("calc", route);
    openWorksheet(calculation || EARTHWORK, { reset, beginWork, holdValue });
  } else if (page === "drawing") {
    if (!currentReport) return activeWorkspace ? browseWorkspaceFiles(activeWorkspace.name, true) : runAnalysis("site");
    showPage("drawing");
    closeUnitReview(false);
    byId("drawing-name").focus();
  } else if (page === "site") {
    return activeWorkspace ? browseWorkspaceFiles(activeWorkspace.name, true) : runAnalysis("site");
  } else if (page === "units") {
    return activeWorkspace ? browseWorkspaceFiles(activeWorkspace.name, true) : runAnalysis("unit-sample");
  } else if (page === "motion") {
    motionToggle.checked = !motionToggle.checked;
    saveMotion();
    integrations.renderHost(location.hash.slice(1));
  } else if (page.startsWith("info:")) {
    const finding = unitDetails[Number(page.slice(5))];
    if (finding) detail(finding[1], finding[2]);
  } else if (page === "jupyter" || page === "mcp") {
    navigate("apps");
    if (page === "jupyter") integrations.openJupyterSettings();
    else integrations.mcpSettings();
  } else if (integrations.isHost(page)) {
    showPage("host", page);
    integrations.renderHost(page);
  }
}

function displayError(node, message) {
  node.textContent = message;
  node.hidden = false;
}

function setBusy(isBusy) {
  operationInProgress = isBusy;
  byId("home-link").setAttribute("aria-disabled", String(isBusy));
  [
    "open-sample",
    "open-dxf",
    "apps-open-dxf",
    "apps-current-drawing",
    "apps-site-plan",
    "apps-unit-review",
    "change-drawing",
    "drawing-path",
    "export-csv",
    "back-home",
  ].forEach((id) => {
    byId(id).disabled = isBusy || (id === "export-csv" && !currentReport);
  });
  for (const id of ["choose-workspace", "exit-workspace"]) {
    byId(id).disabled = isBusy || activeWork.size > 0;
  }
}

function showHome(event) {
  if (operationInProgress) return;
  showPage("home");
  recentWork.refresh();
  workspaceError.hidden = true;
  activityError = undefined;
  updateActivity();
  if (event) byId("home-title").focus();
}

function showWorkspace() {
  showPage("drawing");
  workspaceError.hidden = true;
  exportMessage.hidden = true;
  byId("drawing-history-note").hidden = true;
  closeUnitReview(false);
}

function renderWorkspaceMode(workspace) {
  activeWorkspace = workspace;
  recentWork.clear();
  recentPane.clear();
  savedDrawings.clear();
  clearWorksheets();
  clearReport();
  heldValue = undefined;
  selectedSiteLayer = null;
  exportMessage.hidden = true;
  byId("apps-current-drawing").hidden = true;
  for (const id of ["home-samples", "apps-site-plan", "apps-unit-review", "choose-workspace"]) {
    byId(id).hidden = Boolean(workspace);
  }
  byId("exit-workspace").hidden = !workspace;
  byId("home-scope").textContent = workspace ? "WORKSPACE" : "LOCAL WORK";
  byId("home-title").textContent = workspace?.name ?? "Open local work";
  const path = byId("workspace-path");
  path.textContent = workspace?.path ?? "";
  path.hidden = !workspace;
}

async function changeWorkspace(entering) {
  if (operationInProgress || activeWork.size) return;
  const notice = byId("workspace-action-error");
  notice.hidden = true;
  setBusy(true);
  const { finish } = beginWork(entering ? "Choose a workspace folder" : "Exiting workspace", entering ? "waiting" : "working");
  let failure;
  let changed = false;
  try {
    const workspace = await invoke(entering ? "choose_workspace" : "exit_workspace");
    if (entering && !workspace) return;
    renderWorkspaceMode(workspace ?? null);
    changed = true;
  } catch (error) {
    failure = entering ? "Could not open workspace" : "Could not exit workspace";
    showPage("home");
    recentWork.refresh();
    displayError(notice, `${failure}. ${String(error)}`);
    notice.focus();
  } finally {
    setBusy(false);
    finish(failure);
    if (changed) showHome(true);
    else if (!failure) byId("choose-workspace").focus();
  }
}

async function openSavedWork(entryId) {
  if (operationInProgress) throw new Error("Wait for the current task to finish.");
  setBusy(true);
  const { finish } = beginWork("Opening saved work");
  let failure;
  try {
    const saved = await invoke("open_history", { entryId });
    const dialog = byId("recent-dialog");
    if (dialog.open) dialog.close();
    if (saved.kind === "drawing") {
      showWorkspace();
      renderReport(saved.report);
      const note = byId("drawing-history-note");
      note.textContent = "Saved drawing report. The original file was not reopened.";
      note.hidden = false;
    } else {
      showPage("calc", `calc/${saved.request.id}`);
      await openWorksheet(saved.request.id, { beginWork, holdValue, saved });
    }
  } catch (error) {
    failure = "Could not open saved work";
    throw error;
  } finally {
    setBusy(false);
    finish(failure);
  }
}

function clearReport() {
  currentReport = null;
  reportNode.hidden = true;
  loadingNode.hidden = false;
  byId("unit-review").hidden = true;
  byId("fix-panel").hidden = true;
  byId("site-inspector").hidden = true;
  byId("drawing-path").hidden = true;
  byId("export-csv").disabled = true;
  byId("layer-rows").replaceChildren();
  byId("warning-list").replaceChildren();
  byId("unit-finding-list").replaceChildren();
}

function formatNumber(value) {
  if (value === null || value === undefined || value === "") return "—";
  const number = Number(value);
  if (!Number.isFinite(number)) return String(value);
  return displayNumber.format(number);
}

const limitCodes = new Set([
  "NOT_SUPPORTED", "DRAWING_GEOMETRY_NOTE", "DRAWING_REPORT_TRUNCATED",
  "DRAWING_UNITS_CONVERSION_OVERFLOW", "DRAWING_QUANTITY_OVERFLOW",
]);

const fixAdvice = {
  DRAWING_UNITS_NOT_STATED: "Confirm the drawing’s intended insertion units and set them in your CAD editor.",
  DRAWING_UNITS_CONFLICT: "Confirm the intended units with the author, then review the insertion unit and metric or imperial conventions in your CAD editor.",
  DRAWING_DIMENSION_OVERRIDE: "Compare the displayed text with the measured dimension in your CAD editor. Review the text override before changing or clearing it.",
  DRAWING_BLOCK_SCALE_MISMATCH: "Compare the block insertions in your CAD editor. Confirm their intended physical dimensions before changing any scale.",
  DRAWING_SIZE_OUTLIER: "Inspect the flagged boundary in your CAD editor and compare it with nearby geometry before changing its scale.",
  DRAWING_GEOMETRY_INVALID: "Inspect the flagged geometry in your CAD editor and repair invalid boundaries before measuring them again.",
  DRAWING_BLOCK_MISSING: "Check the flagged block reference and restore or replace the missing definition in your CAD editor.",
  DRAWING_BLOCK_CYCLE: "Inspect the block definitions in your CAD editor and remove the circular reference.",
  DRAWING_ZERO_SCALE: "Inspect the flagged insertion and set the intended nonzero scale in your CAD editor.",
};

function findingKind(finding) {
  return finding.kind || (limitCodes.has(finding.code) ? "limit" : "warning");
}

function showFindingFix(finding) {
  byId("findings-dialog").close();
  if (unitFinding(finding)) openUnitReview();
  const title = byId("fix-title");
  title.textContent = `Fix warning: ${finding.code}`;
  byId("fix-context").textContent = [finding.message, findingContext(finding)].filter(Boolean).join(" ");
  byId("fix-advice").textContent = fixAdvice[finding.code] ||
    "Use the drawing evidence above to inspect and correct the flagged item in your CAD editor.";
  byId("reanalyze-dxf").hidden = !currentReport?.source_path || currentReport.source_path.startsWith("Bundled sample / ");
  const panel = byId("fix-panel");
  panel.hidden = false;
  title.focus();
}

function findingItem(finding, showFix = false) {
  const item = document.createElement("li");
  const kind = findingKind(finding);
  item.className = `finding finding-${finding.cadSide ? "cad" : kind}`;
  const dot = document.createElement("span");
  dot.className = "finding-dot";
  dot.setAttribute("aria-hidden", "true");
  const body = document.createElement("div");
  const title = document.createElement("p");
  title.className = "finding-title";
  title.textContent = finding.code || "Engine finding";
  if (finding.level) title.textContent += ` · ${finding.level}`;
  if (finding.count > 0) title.textContent += ` · ${finding.count} ${finding.count === 1 ? "occurrence" : "occurrences"}`;
  body.append(title);
  const message = document.createElement("p");
  message.className = "finding-detail";
  message.textContent = finding.message || "The engine returned a finding without a description.";
  body.append(message);
  const context = findingContext(finding);
  if (context) {
    const detail = document.createElement("p");
    detail.className = "finding-detail";
    detail.textContent = context;
    body.append(detail);
  }
  if (finding.display) {
    const button = document.createElement("button");
    button.className = "text-button finding-more";
    button.textContent = "More info";
    button.addEventListener("click", () => detail(finding.display.title, finding.display.message));
    body.append(button);
  }
  if (finding.cadSide || (showFix && kind === "warning")) {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "button button-secondary button-small finding-more";
    button.textContent = "Fix";
    button.setAttribute("aria-label", finding.cadSide ? `Fix ${finding.code}: open source DXF` : `Fix ${finding.code}`);
    button.addEventListener("click", () => {
      if (finding.cadSide) openDrawingSource();
      else showFindingFix(finding);
    });
    body.append(button);
  }
  item.append(dot, body);
  return item;
}

function renderFindings(list, empty, findings, showFix = false) {
  list.replaceChildren(...findings.map(finding => findingItem(finding, showFix)));
  empty.hidden = findings.length > 0;
}

function groupUnsupportedFindings(findings) {
  const groups = [];
  const repeated = new Map();
  for (const finding of findings) {
    const reason = finding.unsupportedScope ?? (finding.code === "NOT_SUPPORTED" ? finding.message : null);
    if (!reason) {
      groups.push([finding]);
      continue;
    }
    const key = JSON.stringify([finding.code, finding.level, findingKind(finding), reason]);
    if (!repeated.has(key)) {
      const group = [];
      groups.push(group);
      repeated.set(key, group);
    }
    repeated.get(key).push(finding);
  }
  return groups;
}

function renderFindingGroups(list, empty, groups) {
  list.replaceChildren(...groups.map(entries => {
    if (entries.length === 1) return findingItem(entries[0]);
    const first = entries[0];
    const item = document.createElement("li");
    item.className = "finding-stack";
    const disclosure = document.createElement("details");
    const summary = document.createElement("summary");
    summary.className = `finding finding-${findingKind(first)} finding-stack-summary`;
    const dot = document.createElement("span");
    dot.className = "finding-dot";
    dot.setAttribute("aria-hidden", "true");
    const title = document.createElement("span");
    title.className = "finding-title";
    title.textContent = first.level ? `${first.code} · ${first.level}` : first.code;
    const count = document.createElement("span");
    count.className = "finding-stack-count";
    const occurrences = entries.reduce((total, entry) => total + (entry.count ?? 0), 0);
    count.textContent = occurrences > 0
      ? `${formatNumber(occurrences)} ${occurrences === 1 ? "occurrence" : "occurrences"}`
      : `${entries.length} findings`;
    const message = document.createElement("span");
    message.className = "finding-detail";
    message.textContent = first.unsupportedScope
      ? `Geometry omitted from the report in ${first.unsupportedScope.replaceAll("_", " ")}.`
      : first.message;
    summary.append(dot, title, count, message);
    const children = document.createElement("ul");
    children.className = "finding-list finding-stack-items";
    children.append(...entries.map(finding => findingItem(finding)));
    disclosure.append(summary, children);
    item.append(disclosure);
    return item;
  }));
  empty.hidden = groups.length > 0;
}

const layerKindLabels = [
  ["line", "Line"],
  ["arc", "Arc"],
  ["circle", "Circle"],
  ["polyline_open", "Open polyline"],
  ["polyline_closed", "Closed polyline"],
  ["hatch", "Hatch"],
  ["text", "Text"],
  ["dimension", "Dimension"],
];

const lengthKinds = [
  ["line", "Line", "line_length", "line_length_m"],
  ["arc", "Arc", "arc_length", "arc_length_m"],
  ["polyline_open", "Open polyline", "polyline_open_length", "polyline_open_length_m"],
  ["polyline_closed", "Closed perimeter", "polyline_closed_perimeter", "polyline_closed_perimeter_m"],
  ["circle", "Circumference", "circle_circumference", "circle_circumference_m"],
];

const areaKinds = [
  ["polyline_closed", "Closed area", "polyline_closed_area", "polyline_closed_area_m2"],
  ["circle", "Circle area", "circle_area", "circle_area_m2"],
  ["hatch", "Hatch area", "hatch_area", "hatch_area_m2"],
];

function appendCountStack(cell, layer) {
  const stack = document.createElement("div");
  stack.className = "quantity-stack quantity-count";
  for (const [key, label] of layerKindLabels) {
    const count = layer.counts?.[key] || 0;
    if (count === 0) continue;
    appendCount(stack, label, count);
  }
  if (layer.omitted > 0) appendCount(stack, "Omitted", layer.omitted);
  if (stack.childElementCount === 0) stack.textContent = "—";
  cell.append(stack);
}

function appendCount(stack, label, count) {
  const line = document.createElement("span");
  line.className = "quantity-line";
  const value = document.createElement("span");
  value.className = "quantity-number";
  value.textContent = formatNumber(count);
  line.append(`${label}: `, value);
  stack.append(line);
}

function appendQuantityStack(cell, layer, report, kinds, quantityKind) {
  const stack = document.createElement("div");
  stack.className = `quantity-stack quantity-${quantityKind}`;
  const unitName = report.drawing?.units?.name;
  for (const [countKey, label, drawingKey, siKey] of kinds) {
    if (!(layer.counts?.[countKey] > 0)) continue;
    const drawingValue = layer.drawing_units?.[drawingKey];
    if (drawingValue === null || drawingValue === undefined) continue;
    const siValue = layer.si?.[siKey];
    const useSi = siValue !== null && siValue !== undefined;
    const unit = useSi ? (quantityKind === "length" ? "m" : "m²") : (
      unitName ? (quantityKind === "length" ? unitName : `${unitName}²`) :
        (quantityKind === "length" ? "drawing units" : "drawing units²")
    );
    const line = document.createElement("div");
    line.className = "quantity-line";
    const kind = document.createElement("span");
    kind.className = "quantity-kind";
    kind.textContent = `${label}:`;
    const value = document.createElement("span");
    value.className = "quantity-value";
    const number = document.createElement("span");
    number.className = "quantity-number";
    number.textContent = formatNumber(useSi ? siValue : drawingValue);
    value.append(number, ` ${unit}`);
    line.append(kind, value);
    if (useSi && unitName) {
      const raw = document.createElement("span");
      raw.className = "quantity-raw";
      const rawUnit = quantityKind === "length" ? unitName : `${unitName}²`;
      const rawNumber = document.createElement("span");
      rawNumber.className = "quantity-number";
      rawNumber.textContent = formatNumber(drawingValue);
      raw.append("(", rawNumber, ` ${rawUnit})`);
      line.append(raw);
    }
    stack.append(line);
  }
  if (stack.childElementCount === 0) stack.textContent = "—";
  cell.append(stack);
}

function findingContext(finding) {
  return [
    finding.layer && `Layer: ${finding.layer}`,
    finding.entity_type && `Type: ${finding.entity_type}`,
    finding.unit_code !== undefined && `Unit code: ${finding.unit_code}`,
    finding.block && `Block: ${finding.block}`,
    finding.feature && `Feature: ${finding.feature}`,
    finding.note && `Note: ${finding.note}`,
  ].filter(Boolean).join(" · ");
}

function unitFinding(finding) {
  return finding.code.startsWith("DRAWING_UNITS_") ||
    finding.code === "DRAWING_BLOCK_SCALE_MISMATCH" ||
    finding.code === "DRAWING_SIZE_OUTLIER" ||
    finding.code === "DRAWING_DIMENSION_OVERRIDE" ||
    (finding.code === "NOT_SUPPORTED" && finding.unit_code !== undefined);
}

function hasSource(result) {
  return Boolean(result?.source_path && !result.source_path.startsWith("Bundled sample / "));
}

async function openDrawingSource() {
  if (operationInProgress || !hasSource(currentReport)) return;
  byId("findings-dialog").close();
  workspaceError.hidden = true;
  const { finish } = beginWork("Opening source DXF");
  let failure;
  try {
    await invoke("open_drawing_source", { reportId: currentReport.id });
  } catch (error) {
    failure = "Source DXF could not open";
    displayError(workspaceError, String(error));
    workspaceError.focus();
  } finally {
    finish(failure);
  }
}

function renderSitePlan(result) {
  const inspector = byId("site-inspector");
  inspector.hidden = false;
  inspector.replaceChildren();
  const panel = document.createElement("section");
  panel.className = "panel home-card";
  const controls = document.createElement("section");
  controls.className = "panel home-card site-layers";
  controls.innerHTML = "<h2>Geometry layers</h2>";
  const layerNames = [...new Set([
    ...(result.plan?.layers.map(layer => layer.name) || []),
    ...(result.report.layers || []).map(layer => layer.name),
  ])];
  if (!layerNames.includes(selectedSiteLayer)) {
    selectedSiteLayer = layerNames.includes("BOUNDARY") ? "BOUNDARY" : layerNames[0];
  }
  const layerButtons = document.createElement("div");
  layerButtons.className = "plan-layer-buttons";
  for (const layerName of layerNames) {
    const button = document.createElement("button");
    button.className = "layer-choice";
    button.dataset.layer = layerName;
    const selected = layerName === selectedSiteLayer;
    button.setAttribute("aria-pressed", String(selected));
    button.textContent = layerName;
    button.addEventListener("click", () => {
      selectedSiteLayer = layerName;
      renderSitePlan(result);
      Array.from(inspector.querySelectorAll(".layer-choice")).find(button => button.dataset.layer === layerName)?.focus();
    });
    layerButtons.append(button);
  }
  controls.append(layerButtons);
  if (!layerNames.length) controls.append("No geometry layers reported.");
  const selected = (result.report.layers || []).find(layer => layer.name === selectedSiteLayer);
  if (selected) {
    const quantities = document.createElement("div");
    quantities.className = "site-layer-summary";
    const title = document.createElement("strong");
    title.textContent = selected.name;
    quantities.append(title);
    appendCountStack(quantities, selected);
    if (lengthKinds.some(([kind]) => selected.counts?.[kind])) appendQuantityStack(quantities, selected, result.report, lengthKinds, "length");
    if (areaKinds.some(([kind]) => selected.counts?.[kind])) appendQuantityStack(quantities, selected, result.report, areaKinds, "area");
    controls.append(quantities);
  }
  panel.innerHTML = "<h2>Plan view</h2>" + planSvg(result.plan, selectedSiteLayer);
  const note = document.createElement("p");
  note.className = "plan-note";
  note.textContent = !result.plan
    ? "This saved report predates the plan viewer."
    : result.plan.partial
      ? "Some outlines could not be shown. Quantities use the separate drawing analysis."
      : "Model-space outlines. Select a layer to highlight its geometry.";
  panel.append(note);
  if (!result.plan && hasSource(result)) {
    const reload = document.createElement("button");
    reload.type = "button";
    reload.className = "button button-secondary button-small";
    reload.textContent = "Load plan from source";
    reload.addEventListener("click", () => runAnalysis("file", result.source_path));
    panel.append(reload);
  }
  inspector.append(panel, controls);
}

function renderReport(result) {
  const report = result.report;
  const units = report.drawing?.units || {};
  const warnings = report.warnings || [];
  const hasConflict = warnings.some((warning) => warning.code === "DRAWING_UNITS_CONFLICT");
  byId("report-units").classList.toggle("unit-caution", hasConflict || !units.to_metres);
  byId("drawing-name").textContent = drawingLabel(result.source_name);
  byId("drawing-name").title = result.source_name || "";
  byId("drawing-path").hidden = !hasSource(result);
  byId("drawing-path").title = result.source_path || "";
  byId("drawing-units").textContent = units.name ||
    (units.insunits === 0 ? "Unitless · drawing units only" :
      (units.insunits === null || units.insunits === undefined ? "Unknown · not stated" : `Unit code ${units.insunits} · drawing units only`));
  byId("unit-source").textContent = units.insunits === null || units.insunits === undefined
    ? "not set"
    : `= ${units.insunits}${hasConflict ? " · conflicts with $MEASUREMENT" : ""}`;
  byId("declared-units").textContent = units.name ||
    (units.insunits === 0 ? "Unitless (code 0)" :
      (units.insunits === null || units.insunits === undefined ? "Not stated" : `Code ${units.insunits} (not converted)`));
  byId("declared-unit-detail").textContent = units.insunits === null || units.insunits === undefined
    ? "The drawing has no declared insertion unit."
    : `DXF header $INSUNITS = ${units.insunits}. Units come from the header.`;
  byId("unit-interpretation").textContent = hasConflict
    ? "Conflicting header findings"
    : (units.to_metres !== null && units.to_metres !== undefined
      ? "SI conversion available"
      : (units.insunits === null || units.insunits === undefined ? "Unknown; no conversion assumed" : "Drawing units only"));
  byId("unit-interpretation-detail").textContent = hasConflict
    ? "The engine reports a conflict between $INSUNITS and $MEASUREMENT; the declared unit remains visible."
    : (units.to_metres !== null && units.to_metres !== undefined
      ? `1 ${units.name} = ${formatNumber(units.to_metres)} m according to the engine.`
      : "Quantities stay in drawing units because the engine has no supported conversion.");
  byId("unit-status").textContent = hasConflict
    ? "Conflict"
    : (units.to_metres !== null && units.to_metres !== undefined
      ? "Declared"
      : (units.insunits === null || units.insunits === undefined ? "Unknown" : "Not converted"));
  const isUnitSample = result.source_path === "Bundled sample / f3_units_mismatch.dxf";

  const layers = report.layers || [];
  byId("layer-count").textContent = `${layers.length} ${layers.length === 1 ? "layer" : "layers"}`;
  byId("quantity-empty").hidden = layers.length > 0;
  const rows = layers.map((layer) => {
    const row = document.createElement("tr");
    const name = document.createElement("td");
    name.textContent = layer.name || "(unnamed layer)";
    if (layer.incomplete) {
      const partial = document.createElement("span");
      partial.className = "layer-state";
      partial.textContent = "Partial quantities";
      name.append(partial);
    }
    const counts = document.createElement("td");
    appendCountStack(counts, layer);
    const lengths = document.createElement("td");
    appendQuantityStack(lengths, layer, report, lengthKinds, "length");
    const areas = document.createElement("td");
    appendQuantityStack(areas, layer, report, areaKinds, "area");
    row.append(name, counts, lengths, areas);
    return row;
  });
  const layerRows = document.createDocumentFragment();
  for (const row of rows) layerRows.append(row);
  byId("layer-rows").replaceChildren(layerRows);

  const unsupported = (report.not_interpreted || []).map((item) => ({
    code: "Not interpreted",
    kind: "limit",
    count: item.count,
    unsupportedScope: item.where,
    message: `${item.type} geometry is not interpreted in this report (${item.where}${item.block ? `, block ${item.block}` : ""}).`,
    layer: item.layer,
  }));
  const drawingWarnings = warnings.filter(finding => findingKind(finding) === "warning")
    .map(finding => hasSource(result) && Object.hasOwn(fixAdvice, finding.code)
      ? { ...finding, cadSide: true } : finding);
  if (hasSource(result) && report.not_interpreted?.some(item => item.where === "paper_space")) {
    drawingWarnings.unshift({
      code: "CAD sheet layout",
      kind: "warning",
      cadSide: true,
      message: "This drawing contains paper-space layouts. Open the source DXF to view or edit sheets and viewports in CAD.",
    });
  }
  const drawingLimits = [...warnings.filter(finding => findingKind(finding) === "limit"), ...unsupported];
  const allFindings = [...drawingWarnings, ...drawingLimits];
  byId("warning-count").textContent = String(allFindings.length);
  renderFindingGroups(byId("warning-list"), byId("warning-empty"), groupUnsupportedFindings(allFindings).slice(0, 4));
  const more = byId("see-findings");
  more.hidden = allFindings.length === 0;
  more.onclick = () => {
    byId("all-warnings-title").textContent = `Warnings (${drawingWarnings.length})`;
    byId("all-limits-title").textContent = `Limits (${drawingLimits.length})`;
    renderFindings(byId("all-warnings"), byId("no-warnings"), drawingWarnings, true);
    renderFindingGroups(byId("all-limits"), byId("no-limits"), groupUnsupportedFindings(drawingLimits));
    byId("findings-dialog").showModal();
  };

  const unitFindings = warnings.filter(unitFinding).map(finding => {
    const index = unitDetails.findIndex(item => item[0] === finding.code);
    if (index < 0) return finding;
    const [, title, check] = unitDetails[index];
    const message = isUnitSample ? `${finding.message} ${check}` : finding.message;
    return { ...finding, kind: findingKind(finding), code: `P${index + 1} · ${title}`, display: { title, message } };
  });
  if (isUnitSample) unitFindings.sort((a, b) => a.code.localeCompare(b.code));
  const warningCount = unitFindings.filter(finding => finding.level !== "info").length;
  byId("unit-warning-count").textContent = `${warningCount} ${warningCount === 1 ? "warning" : "warnings"}`;
  byId("unit-warning-count").classList.toggle("warning-pill", warningCount > 0);
  renderFindings(byId("unit-finding-list"), byId("unit-empty"), unitFindings);
  byId("unit-review").hidden = true;
  loadingNode.hidden = true;
  workspaceError.hidden = true;
  exportMessage.hidden = true;
  reportNode.hidden = false;
  if (currentReport?.id !== result.id) selectedSiteLayer = null;
  currentReport = result;
  renderSitePlan(result);
  byId("drawing-name").focus();
}

async function runAnalysis(mode, path, job) {
  if (operationInProgress) return;
  showWorkspace();
  clearReport();
  setBusy(true);
  const bundled = mode !== "file";
  const drawingName = bundled ? "Bundled sample" : drawingLabel(path.split(/[\\/]/).pop());
  const task = mode === "unit-sample" ? "Checking sample drawing units"
    : mode === "site" ? "Analyzing sample site plan" : `Analyzing ${drawingName}`;
  if (job) job.update(task);
  else job = beginWork(task);
  let failure;
  byId("drawing-name").textContent = drawingName;
  try {
    const result = bundled
      ? await invoke("analyze_sample", { sitePlan: mode === "site" })
      : await invoke("analyze_dxf", { path });
    renderReport(result);
    if (result.history_warning) {
      const note = byId("drawing-history-note");
      note.textContent = `Analysis complete. History could not be saved. ${result.history_warning}`;
      note.hidden = false;
    }
    if (mode === "unit-sample") openUnitReview();
  } catch (error) {
    failure = "Drawing analysis failed";
    loadingNode.hidden = true;
    reportNode.hidden = true;
    byId("unit-review").hidden = true;
    const label = bundled ? "Bundled sample" : path;
    displayError(workspaceError, `Could not analyze “${label}”. ${String(error)}`);
    workspaceError.focus();
  } finally {
    setBusy(false);
    job.finish(failure);
  }
}

async function chooseAndAnalyze(event) {
  if (operationInProgress) return;
  const trigger = event.currentTarget;
  const drawingsOnly = trigger.id !== "open-dxf";
  if (activeWorkspace) {
    browseWorkspaceFiles(activeWorkspace.name, drawingsOnly);
    return;
  }
  const notice = byId("workspace-action-error");
  notice.hidden = true;
  setBusy(true);
  const job = beginWork(drawingsOnly ? "Choose a DXF drawing" : "Choose a file", "waiting");
  let path;
  try {
    path = await open({
      title: drawingsOnly ? "Open DXF drawing" : "Open new file",
      multiple: false,
      filters: drawingsOnly ? [{ name: "DXF drawing", extensions: ["dxf"] }]
        : [{ name: "DXF drawings and CSV files", extensions: ["dxf", "csv"] }],
    });
  } catch (error) {
    if (drawingsOnly) {
      showWorkspace();
      loadingNode.hidden = true;
      displayError(workspaceError, `The file picker could not be opened. ${String(error)}`);
      workspaceError.focus();
    } else {
      displayError(notice, `The file picker could not be opened. ${String(error)}`);
      notice.focus();
    }
    job.finish("File picker failed");
    return;
  } finally {
    setBusy(false);
  }
  if (typeof path !== "string" || !path) {
    job.finish();
    trigger.focus();
  } else if (!drawingsOnly && /\.csv$/i.test(path)) {
    try {
      await openCsvFile(path, job);
      trigger.focus();
    } catch (error) {
      displayError(notice, String(error));
      notice.focus();
    }
  } else {
    await runAnalysis("file", path, job);
  }
}

async function openCsvFile(path, job = beginWork("Opening CSV file")) {
  job.update("Opening CSV file");
  try {
    await invoke("open_csv_file", { path });
    job.finish();
  } catch (error) {
    job.finish("CSV file could not open");
    throw error;
  }
}

function csvName(report) {
  return (report.source_name || "drawing").replace(/\.dxf$/i, "") + ".csv";
}

function openExport() {
  const dialog = byId("export-dialog");
  if (operationInProgress || !currentReport || dialog.open) return;
  byId("export-name").textContent = csvName(currentReport);
  byId("export-default").textContent = activeWorkspace ? "Save to workspace exports" : "Save to CivKit exports";
  byId("export-browse").hidden = byId("export-location").hidden = Boolean(activeWorkspace);
  byId("export-destination-form").hidden = true;
  byId("export-destination-error").hidden = true;
  const source = currentReport.source_path || "";
  byId("export-destination").value = source.startsWith("Bundled sample / ")
    ? ""
    : source.replace(/\.dxf$/i, ".csv");
  dialog.showModal();
  exportTask = beginWork("Choose a CSV save location", "waiting");
}

async function exportCsv(chooseLocation, destination = null) {
  if (operationInProgress || !currentReport) return;
  const report = currentReport;
  const dialog = byId("export-dialog");
  const destinationError = byId("export-destination-error");
  destinationError.hidden = true;
  const suggestedName = csvName(report);
  const trigger = document.activeElement;
  const controls = dialog.querySelectorAll("button, input");
  setBusy(true);
  controls.forEach(control => { control.disabled = true; });
  const initial = chooseLocation ? "Choose a CSV save location" : "Exporting CSV schedule";
  const phase = chooseLocation ? "waiting" : "working";
  const job = exportTask ?? beginWork(initial, phase);
  exportTask = job;
  job.update(initial, phase);
  const progressId = chooseLocation ? String(++exportSequence) : null;
  let stopProgress;
  let failure;
  try {
    workspaceError.hidden = true;
    exportMessage.hidden = true;
    savedCsvError.hidden = true;
    if (progressId) {
      stopProgress = await listen("civkit-csv-destination-selected", ({ payload }) => {
        if (payload === progressId) job.update("Exporting CSV schedule");
      }).catch(error => console.error("Could not monitor CSV export progress", error));
    }
    const path = await invoke("export_csv", { suggestedName, reportId: report.id, chooseLocation, destination, progressId });
    if (path) {
      dialog.close();
      savedCsvName.textContent = path.split(/[\\/]/).pop();
      savedCsvName.title = path;
      exportMessage.hidden = false;
      exportMessage.focus();
    }
  } catch (error) {
    failure = "CSV export failed";
    exportMessage.hidden = true;
    const message = `Could not export the CSV schedule. ${String(error)}`;
    displayError(destinationError, message);
  } finally {
    stopProgress?.();
    setBusy(false);
    if (!dialog.open || failure) {
      exportTask = undefined;
      job.finish(failure);
    } else {
      job.update("Choose a CSV save location", "waiting");
    }
    controls.forEach(control => { control.disabled = false; });
    if (dialog.open) (destinationError.hidden ? trigger : destinationError).focus();
  }
}

async function actOnExport(reveal) {
  if (operationInProgress || !currentReport || exportMessage.hidden || openSavedCsv.disabled) return;
  const report = currentReport;
  const path = savedCsvName.title;
  openSavedCsv.disabled = showSavedCsv.disabled = true;
  savedCsvError.hidden = true;
  const { finish } = beginWork(reveal ? "Showing CSV in its folder" : "Opening CSV");
  let failure;
  try {
    await invoke("open_exported_csv", { reportId: report.id, reveal });
  } catch (error) {
    if (report === currentReport && path === savedCsvName.title && !exportMessage.hidden) {
      failure = reveal ? "CSV folder could not open" : "CSV could not open";
      displayError(savedCsvError, String(error));
    }
  } finally {
    openSavedCsv.disabled = showSavedCsv.disabled = false;
    finish(failure);
  }
}

function applyMotionPreference() {
  const motionEnabled = motionToggle.checked && !reducedMotion.matches;
  document.documentElement.dataset.motion = motionEnabled ? "on" : "off";
  if (!motionEnabled) pageSlide?.cancel();
  byId("motion-note").hidden = !reducedMotion.matches;
  updateActivity();
}

const savedSize = localStorage.getItem("civkit-preview-text-size");
if (savedSize === "large" || savedSize === "extra-large") textSize.value = savedSize;
document.documentElement.dataset.textSize = textSize.value;
textSize.addEventListener("change", () => {
  document.documentElement.dataset.textSize = textSize.value;
  localStorage.setItem("civkit-preview-text-size", textSize.value);
});
byId("open-settings").addEventListener("click", () => settings.showModal());

const savedMotion = localStorage.getItem("civkit-preview-motion");
motionToggle.checked = savedMotion !== "off";
applyMotionPreference();
function saveMotion() {
  localStorage.setItem("civkit-preview-motion", motionToggle.checked ? "on" : "off");
  applyMotionPreference();
}
motionToggle.addEventListener("change", saveMotion);
reducedMotion.addEventListener("change", applyMotionPreference);

byId("open-sample").addEventListener("click", () => runAnalysis("unit-sample"));
byId("open-site").addEventListener("click", () => runAnalysis("site"));
byId("new-worksheet").addEventListener("click", () => navigate("calc", true));
byId("recent-earthwork").addEventListener("click", () => navigate("calc"));
byId("manage-apps").addEventListener("click", () => navigate("apps"));
for (const route of ["home", "calc", "drawing", "apps"]) {
  byId(`nav-${route}`).addEventListener("click", () => navigate(route));
}
screens.calc.addEventListener("click", event => {
  const link = event.target.closest("[data-worksheet]");
  if (link) {
    event.preventDefault();
    navigate(`calc/${link.dataset.worksheet}`);
  }
});
byId("open-dxf").addEventListener("click", chooseAndAnalyze);
byId("choose-workspace").addEventListener("click", () => changeWorkspace(true));
byId("exit-workspace").addEventListener("click", () => changeWorkspace(false));
byId("history-more").addEventListener("click", () => {
  if (operationInProgress) return;
  const dialog = byId("recent-dialog");
  dialog.showModal();
  recentPane.refresh();
  dialog.querySelector(".pane-scroll").scrollTop = 0;
});
byId("apps-open-dxf").addEventListener("click", chooseAndAnalyze);
byId("apps-current-drawing").addEventListener("click", () => navigate("drawing"));
byId("apps-site-plan").addEventListener("click", () => navigate("site"));
byId("apps-unit-review").addEventListener("click", () => navigate("units"));
appsCalculations.addEventListener("click", event => {
  const button = event.target.closest("[data-calculation]");
  if (button) navigate(`calc/${button.dataset.calculation}`);
});
byId("change-drawing").addEventListener("click", chooseAndAnalyze);
byId("drawing-path").addEventListener("click", openDrawingSource);
byId("export-csv").addEventListener("click", openExport);
if (navigator.userAgent.includes("Windows")) showSavedCsv.textContent = "Show in File Explorer";
else if (navigator.userAgent.includes("Macintosh")) showSavedCsv.textContent = "Show in Finder";
openSavedCsv.addEventListener("click", () => actOnExport(false));
showSavedCsv.addEventListener("click", () => actOnExport(true));
byId("export-default").addEventListener("click", () => exportCsv(false));
byId("export-location").addEventListener("click", () => {
  byId("export-destination-form").hidden = false;
  byId("export-destination").focus();
});
byId("export-destination-form").addEventListener("submit", event => {
  event.preventDefault();
  exportCsv(false, byId("export-destination").value.trim());
});
byId("export-browse").addEventListener("click", () => exportCsv(true));
byId("export-dialog").addEventListener("cancel", event => {
  if (operationInProgress) event.preventDefault();
});
byId("export-dialog").addEventListener("close", () => {
  if (byId("export-dialog").open) return;
  exportTask?.finish();
  exportTask = undefined;
  if (activityError === "CSV export failed") {
    activityError = undefined;
    updateActivity();
  }
});
byId("close-fix").addEventListener("click", () => {
  byId("fix-panel").hidden = true;
  (byId("unit-review").hidden ? byId("see-findings") : byId("close-unit-review")).focus();
});
byId("reanalyze-dxf").addEventListener("click", () => {
  if (currentReport?.source_path) runAnalysis("file", currentReport.source_path);
});
byId("back-home").addEventListener("click", showHome);
byId("home-link").addEventListener("click", (event) => {
  event.preventDefault();
  showHome(event);
});
function openUnitReview() {
  showPage("drawing", "units");
  byId("unit-review").hidden = false;
  byId("report-content").hidden = true;
  byId("site-inspector").hidden = true;
  byId("report-units").hidden = true;
  byId("drawing-name").textContent = "Drawing-unit review";
  byId("close-unit-review").focus();
}
function closeUnitReview(focus = true) {
  byId("unit-review").hidden = true;
  byId("report-content").hidden = false;
  byId("report-units").hidden = false;
  byId("site-inspector").hidden = !currentReport;
  if (currentReport) byId("drawing-name").textContent = drawingLabel(currentReport.source_name);
  if (focus) {
    showPage("drawing");
    byId("open-unit-review").focus();
  }
}
byId("open-unit-review").addEventListener("click", openUnitReview);
byId("close-unit-review").addEventListener("click", () => closeUnitReview());

const initialPage = location.hash.slice(1);
setBusy(true);
try {
  const workspace = await invoke("workspace_status");
  if (workspace) renderWorkspaceMode(workspace);
} catch (error) {
  displayError(byId("workspace-action-error"), String(error));
}
setBusy(false);
if (!activeWorkspace && /^(home|apps|calc(?:\/[^/]+)?|drawing|units|cad|civil|jupyter|matlab|python|mcp)$/.test(initialPage)) navigate(initialPage);
else showHome();
