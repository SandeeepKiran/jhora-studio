// Draws a North Indian chart (JHora's default chart style in Jhora Studio) as SVG.
// The engine gives the sign of each body. This file only places the bodies: house 1 holds the Lagna's sign.

const SVG_NS = "http://www.w3.org/2000/svg";

// The 12 house shapes in a 100 × 100 square. Index 0 = house 1 (top). The houses go counter-clockwise.
const HOUSE_SHAPES = [
  [[50, 0], [75, 25], [50, 50], [25, 25]],
  [[0, 0], [50, 0], [25, 25]],
  [[0, 0], [25, 25], [0, 50]],
  [[0, 50], [25, 25], [50, 50], [25, 75]],
  [[0, 50], [25, 75], [0, 100]],
  [[0, 100], [25, 75], [50, 100]],
  [[50, 100], [25, 75], [50, 50], [75, 75]],
  [[50, 100], [75, 75], [100, 100]],
  [[100, 100], [75, 75], [100, 50]],
  [[100, 50], [75, 75], [50, 50], [75, 25]],
  [[100, 50], [75, 25], [100, 0]],
  [[100, 0], [75, 25], [50, 0]],
];

// The sign number of each house sits near the inner corner of the house.
const SIGN_NUMBER_AT = [
  [50, 45], [25, 20.5], [20.5, 25], [45, 50], [20.5, 75], [25, 79.5],
  [50, 55], [75, 79.5], [79.5, 75], [55, 50], [79.5, 25], [75, 20.5],
];

export const SIGN_NAMES = [
  "Aries", "Taurus", "Gemini", "Cancer", "Leo", "Virgo",
  "Libra", "Scorpio", "Sagittarius", "Capricorn", "Aquarius", "Pisces",
];

const PLANET_SIZE = 8.6;
const SPECIAL_SIZE = 6.2;
const SIGN_NUMBER_SIZE = 4.6;
const MARGIN = 1.4;

function svgElement(name, attributes = {}) {
  const element = document.createElementNS(SVG_NS, name);
  for (const [key, value] of Object.entries(attributes)) element.setAttribute(key, String(value));
  return element;
}

function centroid(shape) {
  const sum = shape.reduce(([x, y], [px, py]) => [x + px, y + py], [0, 0]);
  return [sum[0] / shape.length, sum[1] / shape.length];
}

// The part of the horizontal line at height y that is inside the (convex) shape, or null.
function spanAt(shape, y) {
  const xs = [];
  for (let i = 0; i < shape.length; i += 1) {
    const [x1, y1] = shape[i];
    const [x2, y2] = shape[(i + 1) % shape.length];
    if ((y1 <= y && y <= y2) || (y2 <= y && y <= y1)) {
      xs.push(y1 === y2 ? Math.min(x1, x2) : x1 + ((y - y1) * (x2 - x1)) / (y2 - y1));
      if (y1 === y2) xs.push(Math.max(x1, x2));
    }
  }
  return xs.length < 2 ? null : [Math.min(...xs), Math.max(...xs)];
}

function rowSpan(shape, y, height) {
  const top = spanAt(shape, y - height / 2);
  const bottom = spanAt(shape, y + height / 2);
  if (!top || !bottom) return null;
  const left = Math.max(top[0], bottom[0]) + MARGIN;
  const right = Math.min(top[1], bottom[1]) - MARGIN;
  return right > left ? [left, right] : null;
}

const labelText = (label) => (label.retrograde ? `(${label.code})` : label.code);
const labelSize = (label, scale) => (label.planet ? PLANET_SIZE : SPECIAL_SIZE) * scale;
// An estimate of the text width: letters are about 0.58 of the font size wide.
const labelWidth = (label, scale) => labelText(label).length * 0.58 * labelSize(label, scale);

// Puts the labels in rows from the middle of the house outwards. Returns null if they do not fit.
function layoutShape(shape, center, avoidY, labels, scale) {
  const lineHeight = PLANET_SIZE * scale * 1.15;
  const gap = PLANET_SIZE * scale * 0.35;
  const rowCenters = [center];
  for (let step = 1; step < 9; step += 1) rowCenters.push(center - step * lineHeight, center + step * lineHeight);
  const rows = [];
  let next = 0;
  for (const y of rowCenters) {
    if (next >= labels.length) break;
    if (Math.abs(y - avoidY) < lineHeight * 0.8) continue;
    const span = rowSpan(shape, y, lineHeight * 0.8);
    if (!span) continue;
    const row = { y, items: [] };
    let used = 0;
    while (next < labels.length) {
      const width = labelWidth(labels[next], scale);
      const needed = used === 0 ? width : used + gap + width;
      if (needed > span[1] - span[0]) break;
      row.items.push({ label: labels[next], width });
      used = needed;
      next += 1;
    }
    if (row.items.length > 0) {
      row.center = (span[0] + span[1]) / 2;
      row.width = used;
      rows.push(row);
    }
  }
  rows.sort((a, b) => a.y - b.y);
  return next >= labels.length ? { rows, gap } : null;
}

function drawLabels(group, shape, avoidY, labels) {
  const center = centroid(shape)[1];
  let scale = 1;
  let layout = null;
  while (!layout && scale > 0.45) {
    layout = layoutShape(shape, center, avoidY, labels, scale);
    if (!layout) scale *= 0.9;
  }
  layout = layout || layoutShape(shape, center, avoidY, labels, 0.45) || { rows: [], gap: 0 };
  for (const row of layout.rows) {
    let x = row.center - row.width / 2;
    for (const { label, width } of row.items) {
      const kind = label.code === "As" ? "lagna" : label.planet ? "planet" : "special";
      const text = svgElement("text", { x: x + width / 2, y: row.y, "font-size": labelSize(label, scale).toFixed(2), class: `chart-label chart-${kind}` });
      text.textContent = labelText(label);
      group.append(text);
      x += width + layout.gap;
    }
  }
}

// `points`: [{ code, sign (0 = Aries), retrograde, planet }]. The Lagna ("As") decides house 1.
export function renderChart(container, points, title) {
  const lagna = points.find((p) => p.code === "As");
  const lagnaSign = lagna ? lagna.sign : 0;
  const houses = HOUSE_SHAPES.map((_, index) => ({ sign: (lagnaSign + index) % 12, labels: [] }));
  for (const point of points) houses[(point.sign - lagnaSign + 12) % 12].labels.push(point);

  const description = houses
    .map((house, index) => {
      const names = house.labels.map((l) => (l.retrograde ? `${l.code} retrograde` : l.code));
      return `House ${index + 1}, ${SIGN_NAMES[house.sign]}: ${names.length ? names.join(", ") : "empty"}`;
    })
    .join(". ");
  const svg = svgElement("svg", { viewBox: "-1 -1 102 102", role: "img", class: "chart", "aria-label": `${title}. ${description}.` });
  svg.append(svgElement("rect", { x: 0, y: 0, width: 100, height: 100, rx: 1.2, class: "chart-frame" }));
  svg.append(svgElement("path", { d: "M0 0 L100 100 M100 0 L0 100 M50 0 L100 50 L50 100 L0 50 Z", class: "chart-lines" }));
  houses.forEach((house, index) => {
    const group = svgElement("g");
    const [nx, ny] = SIGN_NUMBER_AT[index];
    const number = svgElement("text", { x: nx, y: ny, "font-size": SIGN_NUMBER_SIZE, class: "chart-sign" });
    number.textContent = String(house.sign + 1);
    group.append(number);
    drawLabels(group, HOUSE_SHAPES[index], ny, house.labels);
    svg.append(group);
  });
  container.replaceChildren(svg);
}
