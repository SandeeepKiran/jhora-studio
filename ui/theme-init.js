// Apply the saved theme and text size before the page is drawn, so the page does not flash in the wrong colours.
// main.js owns the settings. This file only reads them. It must stay a classic script (not a module).
(function () {
  const root = document.documentElement;
  const choice = localStorage.getItem("js.theme") || "system";
  const dark = window.matchMedia("(prefers-color-scheme: dark)").matches;
  root.dataset.theme = choice === "system" ? (dark ? "night" : "daylight") : choice;
  root.dataset.textSize = localStorage.getItem("js.textSize") || "standard";
})();
