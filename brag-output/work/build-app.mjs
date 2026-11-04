// Make composition/app.html from the captured app screens (fake sample chart only).
// The captured markup is the real DOM of the app. The stylesheet is the real ui/styles.css.
import { readFileSync, writeFileSync, copyFileSync, mkdirSync } from "node:fs";

const here = new URL("./", import.meta.url);
const comp = new URL("../composition/", import.meta.url);
mkdirSync(new URL("assets/", comp), { recursive: true });
copyFileSync(new URL("../../ui/styles.css", here), new URL("assets/styles.css", comp));

function appMarkup(name) {
  const html = readFileSync(new URL(`capture/${name}.html`, here), "utf8");
  const start = html.indexOf('<div id="app"');
  const end = html.indexOf("<dialog");
  return html.slice(start, end).trim().replace('<div id="app" class="screen" hidden="">', '<div id="app" class="screen">');
}

const views = ["basics", "dasas", "antardasas"];
const templates = views.map((v) => `<template id="view-${v}">\n${appMarkup(v)}\n</template>`).join("\n");

// Keep the Rasi chart SVG for the reveal scene.
const basics = readFileSync(new URL("capture/basics.html", here), "utf8");
const svgStart = basics.indexOf("<svg", basics.indexOf('id="rasi-chart"'));
const svgEnd = basics.indexOf("</svg>", svgStart) + 6;
writeFileSync(new URL("assets/rasi-chart.svg.html", comp), basics.slice(svgStart, svgEnd));

writeFileSync(
  new URL("app.html", comp),
  `<!doctype html>
<html lang="en" data-theme="daylight" data-text-size="standard">
<head>
<meta charset="utf-8">
<title>Jhora Studio (captured screens)</title>
<link rel="stylesheet" href="assets/styles.css">
<style>
  html, body { overflow: hidden; }
  /* Hide the scroll bars: the video shows a still screen. */
  * { scrollbar-width: none; }
  tr.pending { opacity: 0; }
  .hot { outline: 0.18rem solid var(--accent); outline-offset: 0.1rem; border-radius: 0.3rem; }
</style>
</head>
<body>
<div id="mount"></div>
${templates}
<script>
  // The video calls setState for each frame. The result depends only on the state.
  let current = null;
  window.setState = function (s) {
    if (s.view !== current) {
      const mount = document.getElementById("mount");
      mount.replaceChildren(document.getElementById("view-" + s.view).content.cloneNode(true));
      current = s.view;
    }
    document.documentElement.dataset.theme = s.theme;
    const rows = document.querySelectorAll("#body-rows tr");
    rows.forEach((row, i) => {
      const k = Math.max(0, Math.min(1, (s.rows ?? 99) - i));
      row.style.opacity = k;
      row.style.transform = "translateX(" + ((1 - k) * 1.2) + "rem)";
    });
    document.querySelectorAll(".hot").forEach((n) => n.classList.remove("hot"));
    if (s.hot) document.querySelector(s.hot)?.classList.add("hot");
  };
  // The video asks where a target is, to move the pointer there.
  window.rectOf = function (selector) {
    const r = document.querySelector(selector)?.getBoundingClientRect();
    return r ? { x: r.x + r.width / 2, y: r.y + r.height / 2 } : null;
  };
</script>
</body>
</html>
`,
);
console.log("app.html written");
