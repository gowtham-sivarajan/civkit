// Provenance: GitHub Copilot / Antigravity QA check (2026-12-11).
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import CivKitMath from "../src/equations.js";

const desktopDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const repoDir = path.resolve(desktopDir, "..", "..");
const reference = JSON.parse(fs.readFileSync(path.join(desktopDir, "src", "reference-examples.json"), "utf8"));

const EXPECTED_IDS = [
  "fluids.open_channel.manning_normal_depth",
  "fluids.open_channel.manning_trapezoidal",
  "fluids.pipe.darcy_weisbach_head_loss",
  "quantities.earthwork.average_end_area",
  "quantities.earthwork.prismoidal",
  "structural.beam.cantilever",
  "structural.beam.continuous",
  "structural.beam.fixed_ended",
  "structural.beam.overhanging",
  "structural.beam.simply_supported",
  "surveying.levelling.closure_adjustment",
  "surveying.levelling.height_of_instrument",
  "surveying.levelling.rise_and_fall",
  "surveying.traverse.compass_rule",
  "transportation.roadway.parabolic_vertical_curve",
];

test("reference-examples.json covers all 15 built-in calculations", () => {
  assert.ok(reference.examples.length >= 33, `Expected at least 33 scenarios, got ${reference.examples.length}`);
  const covered = new Set(reference.examples.filter((entry) => !entry.refused).map((entry) => entry.request.id));
  for (const id of EXPECTED_IDS) {
    assert.ok(covered.has(id), `Missing non-refused reference scenario for ${id}`);
    assert.ok(Array.isArray(reference.equations[id]), `Missing equation trace list for ${id}`);
  }
});

test("TRACE_TEX and PROSE_TEX render to valid MathML without raw choice keys", () => {
  for (const key of ["method", "left_support", "right_support"]) {
    assert.equal(Object.hasOwn(CivKitMath.PROSE_TEX, key), false, `Raw choice key ${key} must not be in PROSE_TEX`);
  }
  for (const [key, tex] of Object.entries(CivKitMath.TRACE_TEX)) {
    const mathml = CivKitMath.tex2mathml(tex, { display: true });
    assert.ok(mathml.startsWith("<math ") && mathml.endsWith("</math>"), `Invalid MathML for trace key: ${key}`);
  }
  for (const [key, tex] of Object.entries(CivKitMath.PROSE_TEX)) {
    const mathml = CivKitMath.tex2mathml(tex, { display: true });
    assert.ok(mathml.startsWith("<math ") && mathml.endsWith("</math>"), `Invalid MathML for prose key: ${key}`);
  }
  for (const id of EXPECTED_IDS) {
    const eqs = CivKitMath.methodEquations(reference.equations[id]);
    assert.ok(eqs.length > 0, `Expected non-empty methodEquations for ${id}`);
    for (const rawChoice of ["method", "left_support", "right_support"]) {
      assert.equal(eqs.includes(rawChoice), false, `methodEquations(${id}) must filter raw choice ${rawChoice}`);
    }
    const sampleStep = reference.equations[id][0]?.find((step) => step.choice === undefined)?.step;
    if (sampleStep) {
      assert.ok(CivKitMath.traceStepHtml(sampleStep).length > 0);
    }
  }
});

test("Desktop and VS Code JavaScript files parse cleanly", () => {
  const desktopFiles = fs.readdirSync(path.join(desktopDir, "src"))
    .filter((name) => name.endsWith(".js"))
    .map((name) => path.join(desktopDir, "src", name));
  const vscodeFiles = [
    path.join(repoDir, "integrations", "vscode", "extension.cjs"),
    path.join(repoDir, "integrations", "vscode", "ui", "workbench.js"),
  ];
  for (const file of [...desktopFiles, ...vscodeFiles]) {
    execFileSync(process.execPath, ["--check", file], { stdio: "pipe" });
  }
});
