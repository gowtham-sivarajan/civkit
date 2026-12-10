// Provenance: Claude Sonnet 5.5 (claude-sonnet-5-5) · first drafted 2026-11-28 08:06 IST · last edited by Google Gemini (runtime model ID unavailable), 2026-12-10 22:50 IST.
// Equations as typeset maths. A small LaTeX subset is turned into MathML, which every Tauri webview draws natively
// (no library, no network: the offline policy holds).
//
// The LaTeX below is a TRANSCRIPTION of the engine's own text: each key is the exact string the engine or a
// descriptor emits, and each value is the same equation typeset. Nothing is derived here. Anything not in these
// tables is shown as the engine wrote it. In production the engine should carry the LaTeX itself (see README), so
// that every interface shows the same, reviewed equation.
"use strict";

// ---------- LaTeX subset -> MathML ----------
const TEX_SYMBOLS = {
  "\\alpha": ["mi", "α"], "\\theta": ["mi", "θ"], "\\Sigma": ["mi", "Σ"], "\\Delta": ["mi", "Δ"],
  "\\pi": ["mi", "π"], "\\nu": ["mi", "ν"], "\\varepsilon": ["mi", "ε"],
  "\\sum": ["mo", "∑"], "\\cdot": ["mo", "·"], "\\times": ["mo", "×"], "\\le": ["mo", "≤"], "\\ge": ["mo", "≥"],
  "\\to": ["mo", "→"], "\\prime": ["mo", "′"], "\\circ": ["mo", "∘"], "\\pm": ["mo", "±"],
};
const TEX_FUNCS = { "\\max": "max", "\\min": "min", "\\cos": "cos", "\\sin": "sin", "\\tan": "tan", "\\log": "log", "\\ln": "ln" };
const TEX_SPACES = { "\\,": "0.17em", "\\ ": "0.25em", "\\;": "0.28em", "\\quad": "1em" };
const xmlEsc = (s) => s.replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));

function tex2mathml(tex, { display = false } = {}) {
  let i = 0;
  const peek = () => tex[i];
  function readGroupRaw() { // the text of {...}, braces balanced
    skipWs();
    if (tex[i] !== "{") throw new Error(`expected { at ${i} in ${tex}`);
    let depth = 0, start = ++i;
    for (; i < tex.length; i++) {
      if (tex[i] === "{") depth++;
      else if (tex[i] === "}") { if (depth === 0) break; depth--; }
    }
    return tex.slice(start, i++);
  }
  function skipWs() { while (i < tex.length && tex[i] === " ") i++; }
  function command() {
    const m = /^\\([A-Za-z]+|.)/.exec(tex.slice(i));
    i += m[0].length;
    return m[0];
  }
  function atom() {
    skipWs();
    const c = peek();
    if (c === undefined) return "";
    if (c === "{") { i++; const inner = list("}"); i++; return `<mrow>${inner}</mrow>`; }
    if (c === "\\") {
      const cmd = command();
      if (cmd === "\\frac") { const a = atom(), b = atom(); return `<mfrac>${a}${b}</mfrac>`; }
      if (cmd === "\\sqrt") {
        skipWs();
        if (peek() === "[") { const end = tex.indexOf("]", i); const idx = tex.slice(i + 1, end); i = end + 1; return `<mroot>${atom()}<mn>${xmlEsc(idx)}</mn></mroot>`; }
        return `<msqrt>${atom()}</msqrt>`;
      }
      if (cmd === "\\text") return `<mtext>${xmlEsc(readGroupRaw())}</mtext>`;
      if (cmd === "\\mathrm") return `<mi mathvariant="normal">${xmlEsc(readGroupRaw())}</mi>`;
      if (cmd === "\\left" || cmd === "\\right") { skipWs(); const d = tex[i++]; return `<mo stretchy="true">${xmlEsc(d)}</mo>`; }
      if (TEX_SPACES[cmd]) return `<mspace width="${TEX_SPACES[cmd]}"></mspace>`;
      if (TEX_FUNCS[cmd]) return `<mi mathvariant="normal">${TEX_FUNCS[cmd]}</mi><mo>&#x2061;</mo><mspace width="0.17em"></mspace>`;
      // Σ here means "sum of the listed values", with no limits: keep it text size, not a large operator.
      if (cmd === "\\sum") return `<mo largeop="false" movablelimits="false">∑</mo>`;
      if (TEX_SYMBOLS[cmd]) { const [tag, ch] = TEX_SYMBOLS[cmd]; return `<${tag}>${ch}</${tag}>`; }
      throw new Error(`unknown command ${cmd} in ${tex}`);
    }
    if (/[0-9.]/.test(c)) { const m = /^[0-9]+(\.[0-9]+)?/.exec(tex.slice(i)); i += m[0].length; return `<mn>${m[0]}</mn>`; }
    if (/[A-Za-zα-ωΑ-Ω]/.test(c)) { i++; return `<mi>${c}</mi>`; }
    i++;
    if (c === "-") return "<mo>−</mo>";
    if (c === "'") return "<mo>′</mo>";
    return `<mo>${xmlEsc(c)}</mo>`;
  }
  function scripted() {
    let base = atom();
    for (;;) {
      skipWs();
      const c = peek();
      if (c !== "_" && c !== "^") return base;
      i++;
      const first = atom();
      skipWs();
      const other = c === "_" ? "^" : "_";
      if (peek() === other) {
        i++;
        const second = atom();
        const [sub, sup] = c === "_" ? [first, second] : [second, first];
        base = `<msubsup>${wrap(base)}${wrap(sub)}${wrap(sup)}</msubsup>`;
      } else base = `<${c === "_" ? "msub" : "msup"}>${wrap(base)}${wrap(first)}</${c === "_" ? "msub" : "msup"}>`;
    }
  }
  const wrap = (x) => (x.startsWith("<mrow>") ? x : `<mrow>${x}</mrow>`);
  function list(end) {
    let out = "";
    while (i < tex.length && tex[i] !== end) out += scripted();
    return out;
  }
  const body = list(undefined);
  return `<math${display ? ' displaystyle="true"' : ""}><mrow>${body}</mrow></math>`;
}

// ---------- the engine's trace steps, typeset ----------
// Key: the step text after any "segment k: " prefix. Value: LaTeX of the same equation.
const TRACE_TEX = {
  // fluids.open_channel.manning_trapezoidal
  "A = (B + z·y)·y": "A = (B + z\\,y)\\,y",
  "P = B + 2·y·√(1 + z²)": "P = B + 2\\,y\\,\\sqrt{1 + z^{2}}",
  "R = A / P": "R = \\frac{A}{P}",
  "V = (1/n)·R^(2/3)·S^(1/2)": "V = \\frac{1}{n}\\,R^{2/3}\\,S^{1/2}",
  "Q = V·A": "Q = V\\,A",
  "solve Manning's equation for y such that Q(y) = Q_target": "\\text{solve Manning's equation for } y \\text{ such that } Q(y) = Q_{\\mathrm{target}}",
  // fluids.pipe.darcy_weisbach_head_loss
  "V = Q / (πD²/4)": "V = \\frac{Q}{\\pi D^{2}/4}",
  "Re = VD / ν": "Re = \\frac{VD}{\\nu}",
  "f = 64 / Re (laminar)": "f = \\frac{64}{Re} \\quad \\text{(laminar)}",
  "f = cubic Moody interpolation (transitional)": "f = \\text{cubic Moody interpolation (transitional)}",
  "f = 0.25 / [log10(ε/(3.7D) + 5.74/Re^0.9)]² (Swamee–Jain)": "f = \\frac{0.25}{\\log_{10}(\\frac{\\varepsilon}{3.7D} + \\frac{5.74}{Re^{0.9}})^{2}} \\quad \\text{(Swamee-Jain)}",
  "V² / (2g)": "\\frac{V^{2}}{2g}",
  "h_f = f·(L/D)·V²/(2g)": "h_{f} = f\\,\\frac{L}{D}\\,\\frac{V^{2}}{2g}",
  "h_m = K·V²/(2g)": "h_{m} = K\\,\\frac{V^{2}}{2g}",
  "h_L = h_f + h_m": "h_{L} = h_{f} + h_{m}",
  // quantities.earthwork.average_end_area
  "method": "\\text{earthwork formula method}",
  "cut volume = (A₁ + A₂)/2·L": "V_{\\mathrm{cut}} = \\frac{A_{1} + A_{2}}{2}\\,L",
  "fill volume = (A₁ + A₂)/2·L": "V_{\\mathrm{fill}} = \\frac{A_{1} + A_{2}}{2}\\,L",
  "cut volume = A·L/3 (zero end, pyramid)": "V_{\\mathrm{cut}} = \\frac{A\\,L}{3} \\quad \\text{(zero end, pyramid)}",
  "fill volume = A·L/3 (zero end, pyramid)": "V_{\\mathrm{fill}} = \\frac{A\\,L}{3} \\quad \\text{(zero end, pyramid)}",
  "ΣV_cut": "\\sum V_{\\mathrm{cut}}",
  "ΣV_fill": "\\sum V_{\\mathrm{fill}}",
  "net fill = ΣV_fill − ΣV_cut": "\\text{net fill} = \\sum V_{\\mathrm{fill}} - \\sum V_{\\mathrm{cut}}",
  // quantities.earthwork.prismoidal
  "V = L·(A₁ + 4Aₘ + A₂)/6": "V = \\frac{L\\,(A_{1} + 4A_{m} + A_{2})}{6}",
  "ΣV": "\\sum V",
  // transportation.roadway.parabolic_vertical_curve
  "E(s) = E_VPC + g₁·s + (g₂ − g₁)·s²/(2L)": "E(s) = E_{\\mathrm{VPC}} + g_{1}\\,s + \\frac{(g_{2} - g_{1})\\,s^{2}}{2L}",
  "g(s) = g₁ + (g₂ − g₁)·s/L": "g(s) = g_{1} + \\frac{(g_{2} - g_{1})\\,s}{L}",
  "station VPT = station VPC + L": "S_{\\mathrm{VPT}} = S_{\\mathrm{VPC}} + L",
  "elevation VPT = elevation VPC + L·(g₁ + g₂)/2": "E_{\\mathrm{VPT}} = E_{\\mathrm{VPC}} + \\frac{L\\,(g_{1} + g_{2})}{2}",
  // structural.beam.cantilever
  "R_A = w·L + P": "R_{A} = w\\,L + P",
  "M_A = w·L²/2 + P·a": "M_{A} = \\frac{w\\,L^{2}}{2} + P\\,a",
  "y_w = −w·x²·(x² − 4L·x + 6L²) / (24·EI)": "y_{w} = -\\frac{w\\,x^{2}\\,(x^{2} - 4L\\,x + 6L^{2})}{24\\,EI}",
  "y_P = −P·x²·(3a − x) / (6·EI), x ≤ a": "y_{P} = -\\frac{P\\,x^{2}\\,(3a - x)}{6\\,EI}, \\quad x \\le a",
  "y_P = −P·a²·(3x − a) / (6·EI), x > a": "y_{P} = -\\frac{P\\,a^{2}\\,(3x - a)}{6\\,EI}, \\quad x > a",
  "θ_B = −(w·L³/(6·EI) + P·a²/(2·EI))": "\\theta_{B} = -\\left(\\frac{w\\,L^{3}}{6\\,EI} + \\frac{P\\,a^{2}}{2\\,EI}\\right)",
  "|V|_max = |V_A+|": "|V|_{\\max} = |V_{A+}|",
  "M_max = −(w·L²/2 + P·a)": "M_{\\max} = -\\left(\\frac{w\\,L^{2}}{2} + P\\,a\\right)",
  "x_M = 0": "x_{M} = 0",
  // structural.beam.overhanging
  "L_total = overhang_left + main_span + overhang_right": "L_{\\mathrm{total}} = L_{l} + L + L_{r}",
  "R_B = ΣM_A(loads) / L": "R_{B} = \\frac{\\sum M_{A}(\\text{loads})}{L}",
  "R_A = ΣF_down − R_B": "R_{A} = \\sum F_{\\mathrm{down}} - R_{B}",
  "y = (C₁·x + C₂ + EI·y_part(x)) / EI": "y = \\frac{C_{1}\\,x + C_{2} + EI\\,y_{\\mathrm{part}}(x)}{EI}",
  "|V|_max = max(|V(x)|)": "|V|_{\\max} = \\max(|V(x)|)",
  "x_V": "x_{V}",
  "M_pos,max = max(0, M(x))": "M_{\\mathrm{pos},\\max} = \\max(0,\\ M(x))",
  "M_neg,max = min(0, M(x))": "M_{\\mathrm{neg},\\max} = \\min(0,\\ M(x))",
  "M_max = M(x_M) at greatest |M|": "M_{\\max} = M(x_{M}) \\quad \\text{at greatest } |M|",
  "x_M": "x_{M}",
  // structural.beam.fixed_ended
  "M_FA = w·L²/12 + P·a·b²/L², b = L − a": "M_{FA} = \\frac{w\\,L^{2}}{12} + \\frac{P\\,a\\,b^{2}}{L^{2}}, \\quad b = L - a",
  "M_FB = w·L²/12 + P·a²·b/L²": "M_{FB} = \\frac{w\\,L^{2}}{12} + \\frac{P\\,a^{2}\\,b}{L^{2}}",
  "R_A = w·L/2 + P·b²·(3a + b)/L³": "R_{A} = \\frac{w\\,L}{2} + \\frac{P\\,b^{2}\\,(3a + b)}{L^{3}}",
  "R_B = w·L/2 + P·a²·(a + 3b)/L³": "R_{B} = \\frac{w\\,L}{2} + \\frac{P\\,a^{2}\\,(a + 3b)}{L^{3}}",
  "y_w = −w·x²·(L − x)² / (24·EI)": "y_{w} = -\\frac{w\\,x^{2}\\,(L - x)^{2}}{24\\,EI}",
  "y_P = −P·b²·x²·(3a·L − (3a + b)·x) / (6·L³·EI), x ≤ a":
    "y_{P} = -\\frac{P\\,b^{2}\\,x^{2}\\,(3a\\,L - (3a + b)\\,x)}{6\\,L^{3}\\,EI}, \\quad x \\le a",
  "y_P = −P·a²·(L − x)²·(3b·L − (3b + a)·(L − x)) / (6·L³·EI), x > a":
    "y_{P} = -\\frac{P\\,a^{2}\\,(L - x)^{2}\\,(3b\\,L - (3b + a)\\,(L - x))}{6\\,L^{3}\\,EI}, \\quad x > a",
  // structural.beam.continuous
  "R = support vertical reaction": "R = \\text{support vertical reaction}",
  "M = support bending moment": "M = \\text{support bending moment}",
  "|V|_max = max_k |V_k|_max": "|V|_{\\max} = \\max_{k} |V_{k}|_{\\max}",
  "M_max = signed extreme bending moment": "M_{\\max} = \\text{signed extreme bending moment}",
  // structural.beam.simply_supported
  "R_A = w·L/2 + P·(L − a)/L": "R_{A} = \\frac{w\\,L}{2} + \\frac{P\\,(L - a)}{L}",
  "R_B = w·L/2 + P·a/L": "R_{B} = \\frac{w\\,L}{2} + \\frac{P\\,a}{L}",
  "EI = E·I": "EI = E\\,I",
  "y_w = −w·x·(L³ − 2L·x² + x³) / (24·EI)": "y_{w} = -\\frac{w\\,x\\,(L^{3} - 2L\\,x^{2} + x^{3})}{24\\,EI}",
  "y_P = −P·a·(L − x)·(L² − a² − (L − x)²) / (6·L·EI), x > a":
    "y_{P} = -\\frac{P\\,a\\,(L - x)\\left(L^{2} - a^{2} - (L - x)^{2}\\right)}{6\\,L\\,EI}, \\quad x > a",
  "y_P = −P·b·x·(L² − b² − x²) / (6·L·EI), x ≤ a, b = L − a":
    "y_{P} = -\\frac{P\\,b\\,x\\,(L^{2} - b^{2} - x^{2})}{6\\,L\\,EI}, \\quad x \\le a, \\; b = L - a",
  "y = y_w + y_P": "y = y_{w} + y_{P}",
  "θ_A = −w·L³/(24·EI) − P·b·(L² − b²)/(6·L·EI)": "\\theta_{A} = -\\frac{w\\,L^{3}}{24\\,EI} - \\frac{P\\,b\\,(L^{2} - b^{2})}{6\\,L\\,EI}",
  "V_A+ = R_A − P when a = 0, otherwise R_A": "V_{A+} = R_A - P\\ (a=0), \\quad R_A\\ (a>0)",
  "V_B− = −R_B + P when a = L, otherwise −R_B": "V_{B-} = -R_B + P\\ (a=L), \\quad -R_B\\ (a<L)",
  "|V|_max = max(|V_A+|, |V_B−|)": "|V|_{\\max} = \\max(|V_{A+}|, |V_{B-}|)",
  "M_max = max M(x), with M(x) = w·x·(L−x)/2 + P·b·x/L (x ≤ a), or w·x·(L−x)/2 + P·a·(L−x)/L (x > a)": "M_{\\max} = \\max M(x), \\quad M(x)=\\frac{w\\,x(L-x)}{2}+\\frac{P\\,b\\,x}{L}\\ (x\\le a)\\text{, or }\\frac{w\\,x(L-x)}{2}+\\frac{P\\,a(L-x)}{L}\\ (x>a)",
  "x_M = leftmost station of maximum positive bending moment": "x_{M} = \\text{leftmost station attaining }M_{\\max}",
  // surveying.levelling.* (rise and fall, height of instrument, closure)
  "rise = max(BS − FS, 0)": "\\text{rise} = \\max(\\mathrm{BS} - \\mathrm{FS},\\ 0)",
  "fall = max(FS − BS, 0)": "\\text{fall} = \\max(\\mathrm{FS} - \\mathrm{BS},\\ 0)",
  "elevation = previous elevation + rise − fall": "\\text{elevation} = \\text{previous elevation} + \\text{rise} - \\text{fall}",
  "HI = previous elevation + BS": "\\mathrm{HI} = \\text{previous elevation} + \\mathrm{BS}",
  "elevation = HI − FS": "\\text{elevation} = \\mathrm{HI} - \\mathrm{FS}",
  "ΣBS": "\\sum \\mathrm{BS}",
  "ΣFS": "\\sum \\mathrm{FS}",
  "net rise = ΣBS − ΣFS": "\\text{net rise} = \\sum \\mathrm{BS} - \\sum \\mathrm{FS}",
  "L = Σs": "L = \\sum s",
  "e = Z_n − Z_known": "e = Z_{n} - Z_{\\mathrm{known}}",
  "correction = −e·S/L": "\\text{correction} = -\\frac{e\\,S}{L}",
  "adjusted elevation = Z + correction": "\\text{adjusted elevation} = Z + \\text{correction}",
  // surveying.traverse.compass_rule
  "Lat = d·cos α": "\\mathrm{Lat} = d\\,\\cos\\alpha",
  "Dep = d·sin α": "\\mathrm{Dep} = d\\,\\sin\\alpha",
  "P = Σd": "P = \\sum d",
  "M_N = ΣLat": "M_{N} = \\sum \\mathrm{Lat}",
  "M_E = ΣDep": "M_{E} = \\sum \\mathrm{Dep}",
  "E = √(M_N² + M_E²)": "E = \\sqrt{M_{N}^{2} + M_{E}^{2}}",
  "E/P": "\\frac{E}{P}",
  "c_N = −M_N·d/P": "c_{N} = -\\frac{M_{N}\\,d}{P}",
  "c_E = −M_E·d/P": "c_{E} = -\\frac{M_{E}\\,d}{P}",
  "Lat′ = Lat + c_N": "\\mathrm{Lat}' = \\mathrm{Lat} + c_{N}",
  "Dep′ = Dep + c_E": "\\mathrm{Dep}' = \\mathrm{Dep} + c_{E}",
};

// Splits "segment 2: cut volume = …" or "span 1: …" into its item label and the formula text.
function splitStep(step) {
  const m = /^((?:segment|leg|setup|point|station|span|support) \d+): (.*)$/.exec(step);
  return m ? { label: m[1], text: m[2] } : { label: null, text: step };
}

// A trace step as HTML: typeset when the step is in TRACE_TEX, otherwise the engine's text.
// The engine's exact text stays in the title, so what is drawn can always be checked against it.
function traceStepHtml(step) {
  const { label, text } = splitStep(step);
  const tex = TRACE_TEX[text];
  const bearing = /^bearings: bearing ([NS]) (\d+)d(\d+)m(?:([\d.]+)s)? ([EW]) → azimuth \(clockwise from north\)$/.exec(text);
  let body;
  if (tex) body = tex2mathml(tex, { display: true });
  else if (bearing) {
    const [, ns, d, m, s, ew] = bearing;
    body = `<span>bearing ${ns} ${d}°${m}′${s ? `${s}″` : ""} ${ew} → azimuth ${tex2mathml("\\alpha")} (clockwise from north)</span>`;
  } else body = `<span>${xmlEsc(text)}</span>`;
  return `${label ? `<span class="step-label">${xmlEsc(label)}</span>` : ""}<span class="eq" title="Engine text: ${xmlEsc(step)}">${body}</span>`;
}

// ---------- equations inside descriptor prose ----------
// Exact fragments of summaries, descriptions and assumptions, typeset inline. Longest match wins.
const PROSE_TEX = {
  "A = (B + z·y)·y": "A = (B + z\\,y)\\,y",
  "P = B + 2y·√(1 + z²)": "P = B + 2y\\sqrt{1 + z^{2}}",
  "R = A/P": "R = \\frac{A}{P}",
  "V = (1/n)·R^(2/3)·S^(1/2)": "V = \\frac{1}{n}\\,R^{2/3}\\,S^{1/2}",
  "Q = V·A": "Q = V\\,A",
  "z = 0": "z = 0",
  "B = 0": "B = 0",
  "k = 1": "k = 1",
  "(A₁ + A₂)/2·L": "\\frac{A_{1} + A_{2}}{2}\\,L",
  "A·L/3": "\\frac{A\\,L}{3}",
  "A·L/2": "\\frac{A\\,L}{2}",
  "0 ≤ a ≤ L": "0 \\le a \\le L",
  "0 ≤ x ≤ L": "0 \\le x \\le L",
  "θ_A": "\\theta_{A}",
  "θ_B": "\\theta_{B}",
  "e = computed − known elevation of the last point": "e = \\text{computed} - \\text{known elevation of the last point}",
  "e = computed − known": "e = \\text{computed} - \\text{known}",
  "c = −e·(distance so far)/(total length)": "c = -\\frac{e\\,(\\text{distance so far})}{\\text{total length}}",
  "L = Σ section lengths": "L = \\sum \\text{section lengths}",
  "−e·(cumulative length)/L": "-\\frac{e\\,(\\text{cumulative length})}{L}",
  "HI = previous elevation + BS": "\\mathrm{HI} = \\text{previous elevation} + \\mathrm{BS}",
  "HI − FS": "\\mathrm{HI} - \\mathrm{FS}",
  "previous elevation + rise − fall": "\\text{previous elevation} + \\text{rise} - \\text{fall}",
  "d·cos α": "d\\,\\cos\\alpha",
  "d·sin α": "d\\,\\sin\\alpha",
  "1 : P/E": "1 : \\frac{P}{E}",
  "N = P/E": "N = \\frac{P}{E}",
  "E/P": "\\frac{E}{P}",
  "−M_N·d/P": "-\\frac{M_{N}\\,d}{P}",
  "−M_E·d/P": "-\\frac{M_{E}\\,d}{P}",
  "P = Σd": "P = \\sum d",
  "E = √(M_N² + M_E²)": "E = \\sqrt{M_{N}^{2} + M_{E}^{2}}",
  "M_N": "M_{N}",
  "M_E": "M_{E}",
  "V = L·(A₁ + 4Aₘ + A₂)/6": "V = \\frac{L\\,(A_{1} + 4A_{m} + A_{2})}{6}",
  "E(s) = E_VPC + g₁·s + (g₂ − g₁)·s²/(2L)": "E(s) = E_{\\mathrm{VPC}} + g_{1}\\,s + \\frac{(g_{2} - g_{1})\\,s^{2}}{2L}",
  "g(s) = g₁ + (g₂ − g₁)·s/L": "g(s) = g_{1} + \\frac{(g_{2} - g_{1})\\,s}{L}",
  "L_total = overhang_left + main_span + overhang_right": "L_{\\mathrm{total}} = \\text{overhang\\_left} + \\text{main\\_span} + \\text{overhang\\_right}",
  "0 ≤ a_k ≤ L_k": "0 \\le a_{k} \\le L_{k}",
  "0 ≤ x ≤ L_total": "0 \\le x \\le L_{\\mathrm{total}}",
  "0 ≤ a ≤ L_total": "0 \\le a \\le L_{\\mathrm{total}}",
  "f = 64/Re": "f = \\frac{64}{Re}",
  "Re = VD/ν": "Re = \\frac{VD}{\\nu}",
  "h_L = h_f + h_m": "h_{L} = h_{f} + h_{m}",
  "V²/(2g)": "\\frac{V^{2}}{2g}",
  "M_FA": "M_{FA}",
  "M_FB": "M_{FB}",
};
const PROSE_KEYS = Object.keys(PROSE_TEX).sort((a, b) => b.length - a.length);

// Descriptor prose as HTML: `code` spans, and the fragments above typeset inline.
function proseHtml(s) {
  let out = "";
  const text = String(s ?? "");
  for (let i = 0; i < text.length;) {
    if (text[i] === "`") {
      const end = text.indexOf("`", i + 1);
      if (end > i) { out += `<code class="mono">${xmlEsc(text.slice(i + 1, end))}</code>`; i = end + 1; continue; }
    }
    const key = PROSE_KEYS.find((k) => text.startsWith(k, i));
    // Display style even in prose: fractions stay full size and legible, at the cost of a taller line.
    if (key) { out += `<span class="eq-inline" title="${xmlEsc(key)}">${tex2mathml(PROSE_TEX[key], { display: true })}</span>`; i += key.length; continue; }
    out += xmlEsc(text[i]);
    i++;
  }
  return out;
}

// The equations a calculation uses, from its own trace entries, in order of first use.
function methodEquations(traces) {
  const seen = [];
  for (const trace of traces) for (const t of trace) {
    if (t.choice !== undefined) continue;
    const { text } = splitStep(t.step);
    if (TRACE_TEX[text] && !seen.includes(text) && text !== "method" && text !== "left_support" && text !== "right_support" && !/^Σ/.test(text)) seen.push(text);
  }
  return seen;
}

export default { tex2mathml, traceStepHtml, proseHtml, methodEquations, splitStep, TRACE_TEX, PROSE_TEX };
