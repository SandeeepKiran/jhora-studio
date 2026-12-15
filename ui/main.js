// The screens of Jhora Studio. The data comes from the engine (Tauri commands). This file only shows it.
// Rules: never show a guess or an empty cell for a missing value; never show a raw error dialog.

import { renderChart } from "./chart.js";

const invoke = window.__TAURI__?.core?.invoke;

const SUB_TABS = {
  basics: [
    ["keyinfo", "Key Info"],
    ["houses", "Houses"],
    ["amsa", "Amsa rulers"],
    ["kp", "KP"],
  ],
  dasas: [
    ["nakshatra", "Nakshatra dasas"],
    ["rasi", "Rasi dasas"],
    ["other", "Other dasas"],
  ],
};

const state = {
  screens: null,
  tab: "basics",
  sub: { basics: "keyinfo", dasas: "nakshatra" },
  // For each Dasas sub-tab: the selected dasa (its name) and the open maha dasa (index or null).
  dasa: { nakshatra: { name: null, open: null }, rasi: { name: null, open: null }, other: { name: null, open: null } },
};

const $ = (id) => document.getElementById(id);

function element(tag, attributes = {}, text = "") {
  const node = document.createElement(tag);
  for (const [key, value] of Object.entries(attributes)) node.setAttribute(key, value);
  if (text) node.textContent = text;
  return node;
}

function showError(target, message) {
  target.textContent = message;
  target.hidden = !message;
}

// ---- Start page ----

async function run(action) {
  showError($("error"), "");
  $("busy").textContent = "Calculating…";
  try {
    const screens = await action();
    if (screens) openScreens(screens);
  } catch (error) {
    // The engine returns plain text. Anything else is shown as plain text too.
    showError($("error"), typeof error === "string" ? error : "Something went wrong. Please try again.");
  } finally {
    $("busy").textContent = "";
  }
}

function openScreens(screens) {
  state.screens = screens;
  for (const group of Object.values(state.dasa)) group.open = null;
  state.dasa.nakshatra.open = state.pendingPeriod ?? null;
  state.pendingPeriod = null;
  $("start").hidden = true;
  $("app").hidden = false;
  $("chart-label").textContent = screens.chart_name;
  renderAll();
  $("chart-label").focus();
}

// ---- Tabs ----

function renderTabs() {
  for (const button of $("main-tabs").querySelectorAll("button[data-tab]")) {
    button.setAttribute("aria-current", button.dataset.tab === state.tab ? "page" : "false");
  }
  const nav = $("bottom-subtabs");
  nav.replaceChildren();
  for (const [key, label] of SUB_TABS[state.tab]) {
    const button = element("button", { type: "button" }, label);
    button.setAttribute("aria-current", state.sub[state.tab] === key ? "page" : "false");
    button.addEventListener("click", () => {
      state.sub[state.tab] = key;
      renderAll();
    });
    nav.append(button);
  }
  const panel = `${state.tab}/${state.sub[state.tab]}`;
  for (const section of document.querySelectorAll("[data-panel]")) section.hidden = section.dataset.panel !== panel;
  $("workspace").dataset.tab = state.tab;
}

// ---- Charts ----

function renderCharts() {
  const rows = state.screens.bodies.filter((b) => b.chart_code && b.rasi_index !== null);
  const points = (key) => rows.map((b) => ({ code: b.chart_code, sign: b[key], retrograde: b.retrograde, planet: b.is_planet }));
  renderChart($("rasi-chart"), points("rasi_index"), "Rasi chart");
  renderChart($("navamsa-chart"), points("navamsa_index"), "Navamsa (D-9) chart");
}

// ---- Basics: Key Info ----

function renderBodies() {
  const tbody = $("body-rows");
  tbody.replaceChildren();
  for (const body of state.screens.bodies) {
    const row = element("tr");
    row.append(element("th", { scope: "row" }, body.label));
    if (body.status === "not-built") {
      const cell = element("td", { colspan: "5", class: "not-built" }, "Not built yet");
      row.append(cell);
    } else {
      const longitude = element("td", { class: "num" }, body.longitude);
      if (body.status === "approximate") {
        const mark = element("span", { class: "approx-mark", title: "The seconds can differ from JHora by up to 0.3″." }, " ≈");
        longitude.append(mark);
      }
      row.append(longitude);
      for (const column of ["nakshatra", "pada", "rasi", "navamsa"]) row.append(element("td", {}, body[column]));
    }
    tbody.append(row);
  }
}

function renderNatal() {
  const list = $("natal-fields");
  list.replaceChildren();
  let group = 0;
  for (const line of state.screens.natal) {
    const term = element("dt", {}, `${line.label}:`);
    const value = element("dd", {}, line.value);
    if (line.group !== group) {
      term.classList.add("group-start");
      value.classList.add("group-start");
      group = line.group;
    }
    if (line.status !== "verified") value.classList.add("partial");
    list.append(term, value);
  }
}

function renderAshtakavarga() {
  const table = state.screens.ashtakavarga;
  const head = $("bav-head");
  head.replaceChildren(element("th", { scope: "col" }, ""));
  head.firstChild.append(element("span", { class: "visually-hidden" }, "Row"));
  for (const sign of table.signs) head.append(element("th", { scope: "col", class: "num" }, sign));
  const body = $("bav-rows");
  const pindas = $("pinda-rows");
  body.replaceChildren();
  pindas.replaceChildren();
  for (const line of table.rows) {
    const row = element("tr", line.own_sign === null ? { class: "total" } : {});
    row.append(element("th", { scope: "row" }, line.code));
    line.points.forEach((points, sign) => {
      const own = sign === line.own_sign;
      const cell = element("td", { class: own ? "num own" : "num" }, own ? `${points}*` : String(points));
      if (own) cell.setAttribute("aria-label", `${points}, own sign`);
      row.append(cell);
    });
    body.append(row);
    if (line.pindas) {
      const pindaRow = element("tr");
      pindaRow.append(element("th", { scope: "row" }, line.code));
      for (const value of line.pindas) pindaRow.append(element("td", { class: "num" }, String(value)));
      pindas.append(pindaRow);
    }
  }
}

// ---- Dasas ----

function periodLine(period, onOpen) {
  const row = element("tr");
  const lord = element("th", { scope: "row" });
  if (onOpen) {
    const button = element("button", { type: "button", class: "link" }, `${period.lord}:`);
    button.addEventListener("click", onOpen);
    lord.append(button);
  } else {
    lord.textContent = `${period.lord}:`;
  }
  row.append(lord);
  row.append(element("td", { class: "date" }, period.start_date));
  row.append(element("td", { class: "time" }, `(${period.start_time})`));
  row.append(element("td", { class: "dash", "aria-hidden": "true" }, "-"));
  row.append(element("td", { class: "date" }, period.end_date));
  row.append(element("td", { class: "time" }, `(${period.end_time})`));
  return row;
}

const STATUS_NOTES = {
  verified: "Dates: checked against JHora on 300 generated charts. Times: they can differ from JHora by a few seconds.",
  approximate:
    "≈ Approximate. The rules of this dasa were found on 12 sample charts only. There, the dates match JHora " +
    "(Sudasa: 1 antardasa date of 1,728 is 1 day off, because of the Sree Lagna). " +
    "The larger test sets (300 and 200 charts) were not run yet. Times: they can differ from JHora by a few seconds.",
};

function dasaTables(group) {
  const all = [state.screens.vimsottari, ...(state.screens.other_dasas || [])];
  return all.filter((table) => table.group === group);
}

function renderDasa(group) {
  const view = $(`dasa-view-${group}`);
  view.replaceChildren();
  const tables = dasaTables(group);
  if (!tables.length) return;
  const choice = state.dasa[group];
  const table = tables.find((t) => t.name === choice.name) || tables[0];
  const redraw = () => renderDasa(group);

  const toolbar = element("div", { class: "dasa-toolbar" });
  if (tables.length > 1) {
    const label = element("label", { class: "dasa-choice" }, "Dasa: ");
    const select = element("select");
    for (const option of tables) {
      const item = element("option", { value: option.name }, option.name);
      if (option === table) item.selected = true;
      select.append(item);
    }
    select.addEventListener("change", () => {
      choice.name = select.value;
      choice.open = null;
      redraw();
    });
    label.append(select);
    toolbar.append(label);
  }
  if (choice.open !== null) {
    const back = element("button", { type: "button" }, "< Back to the maha dasas");
    back.addEventListener("click", () => {
      choice.open = null;
      redraw();
    });
    toolbar.append(back);
  }
  for (const note of table.notes) toolbar.append(element("span", { class: "note" }, note));
  view.append(toolbar);
  view.append(element("h2", { class: "dasa-title" }, `${table.title}:`));

  const list = element("table", { class: "dasa-table" });
  const body = element("tbody");
  const period = choice.open === null ? null : table.periods[choice.open];
  if (!period) {
    view.append(element("p", { class: "dasa-subtitle" }, "Maha Dasas:"));
    table.periods.forEach((item, index) =>
      body.append(periodLine(item, () => {
        choice.open = index;
        redraw();
      })),
    );
  } else {
    const head = element("table", { class: "dasa-table" });
    const headBody = element("tbody");
    headBody.append(periodLine({ ...period, lord: `${period.lord} MD` }, null));
    head.append(headBody);
    view.append(head);
    view.append(element("p", { class: "dasa-subtitle" }, "Antardasas in this MD:"));
    for (const sub of period.sub_periods) body.append(periodLine(sub, null));
  }
  list.append(body);
  view.append(list);
  view.append(element("p", { class: `note status-${table.status}` }, STATUS_NOTES[table.status] || ""));
  const help = element("ul", { class: "dasa-help note" });
  help.append(element("li", {}, "Want to divide a period further? Select its lord."));
  help.append(element("li", {}, "Deeper levels (below the antardasas), the entry chart of a period and the other JHora dasas: not built yet."));
  view.append(help);
}

function renderAll() {
  if (!state.screens) return;
  renderTabs();
  renderCharts();
  renderBodies();
  renderNatal();
  renderAshtakavarga();
  for (const group of Object.keys(state.dasa)) renderDasa(group);
}

// ---- Settings ----

function applySettings() {
  const root = document.documentElement;
  const theme = localStorage.getItem("js.theme") || "system";
  const dark = window.matchMedia("(prefers-color-scheme: dark)").matches;
  root.dataset.theme = theme === "system" ? (dark ? "night" : "daylight") : theme;
  root.dataset.textSize = localStorage.getItem("js.textSize") || "standard";
}

function openSettings() {
  const form = $("settings");
  form.querySelector(`input[name="theme"][value="${localStorage.getItem("js.theme") || "system"}"]`).checked = true;
  form.querySelector(`input[name="text-size"][value="${localStorage.getItem("js.textSize") || "standard"}"]`).checked = true;
  form.showModal();
}

function wireSettings() {
  for (const button of document.querySelectorAll(".open-settings")) button.addEventListener("click", openSettings);
  for (const input of document.querySelectorAll('#settings input[name="theme"]')) {
    input.addEventListener("change", () => {
      localStorage.setItem("js.theme", input.value);
      applySettings();
    });
  }
  for (const input of document.querySelectorAll('#settings input[name="text-size"]')) {
    input.addEventListener("change", () => {
      localStorage.setItem("js.textSize", input.value);
      applySettings();
    });
  }
}

// ---- Start ----

async function start() {
  wireSettings();
  for (const button of $("main-tabs").querySelectorAll("button[data-tab]")) {
    button.addEventListener("click", () => {
      state.tab = button.dataset.tab;
      renderAll();
    });
  }
  $("back").addEventListener("click", () => {
    $("app").hidden = true;
    $("start").hidden = false;
  });
  if (!invoke) {
    showError($("error"), "This page must run inside the Jhora Studio app.");
    return;
  }
  $("open-sample").addEventListener("click", () => run(() => invoke("open_sample")));
  $("open-file").addEventListener("click", () => run(() => invoke("open_chart_file")));
  try {
    const info = await invoke("app_info");
    $("version").textContent = `Version ${info.version}`;
    if (info.start_tab && SUB_TABS[info.start_tab]) state.tab = info.start_tab;
    if (info.dasa_period) state.pendingPeriod = info.dasa_period - 1;
    if (info.problem) showError($("error"), info.problem);
    else if (info.open_sample_at_start) run(() => invoke("open_sample"));
  } catch {
    showError($("error"), "The app could not read its settings.");
  }
}

start();
