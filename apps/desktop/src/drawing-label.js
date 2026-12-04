export function drawingLabel(filename) {
  return String(filename || "")
    .replace(/\.dxf$/i, "")
    .replace(/[_-]+/g, " ")
    .replace(/\bdispenseary\b/gi, "dispensary")
    .trim() || "Drawing report";
}
