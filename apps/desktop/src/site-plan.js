const width = 1000;
const height = 640;
const pad = 44;

export function planSvg(plan, selectedLayer) {
  if (!plan?.layers.length) {
    return '<p class="empty-note">There is no supported model-space outline to display.</p>';
  }

  let left = Infinity, right = -Infinity, bottom = Infinity, top = -Infinity;
  for (const layer of plan.layers) {
    for (const path of layer.paths) {
      for (const [x, y] of path) {
        left = Math.min(left, x);
        right = Math.max(right, x);
        bottom = Math.min(bottom, y);
        top = Math.max(top, y);
      }
    }
  }

  // Normalize before subtracting when extreme coordinate ranges would overflow.
  const scale = Number.isFinite(Math.max(right - left, top - bottom))
    ? 1 : Math.max(Math.abs(left), Math.abs(right), Math.abs(bottom), Math.abs(top));
  const originX = left / scale;
  const originY = top / scale;
  const dx = right / scale - originX;
  const dy = originY - bottom / scale;
  const extent = Math.max(dx, dy) || 1;
  const relativeWidth = dx / extent;
  const relativeHeight = dy / extent;
  const zoom = Math.min((width - 2 * pad) / relativeWidth, (height - 2 * pad) / relativeHeight);
  const factor = Number.isFinite(zoom) ? zoom : 1;
  const offsetX = (width - relativeWidth * factor) / 2;
  const offsetY = (height - relativeHeight * factor) / 2;
  const project = ([x, y]) => {
    const px = offsetX + (x / scale - originX) / extent * factor;
    const py = offsetY + (originY - y / scale) / extent * factor;
    return `${px.toFixed(2)} ${py.toFixed(2)}`;
  };
  function stroke(layer) {
    const active = layer.name === selectedLayer;
    const d = layer.paths.map(path => `M${path.map(project).join(" L")}`).join(" ");
    return `<path class="g${active ? " hl" : ""}" d="${d}"/>`;
  }

  return `<svg class="plan" viewBox="0 0 ${width} ${height}" role="img" aria-label="Drawing plan view">
    <defs><pattern id="plan-grid" width="32" height="32" patternUnits="userSpaceOnUse"><path d="M32 0H0V32" fill="none" stroke="#202c22" stroke-width="1"/></pattern></defs>
    <rect width="${width}" height="${height}" fill="url(#plan-grid)"/>
    ${plan.layers.filter(layer => layer.name !== selectedLayer).map(stroke).join("")}
    ${plan.layers.filter(layer => layer.name === selectedLayer).map(stroke).join("")}
  </svg>`;
}
