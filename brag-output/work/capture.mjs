// Capture the real app screens with the generated (fake) sample chart.
// The app runs with a remote debugging port. This script reads the rendered DOM and takes pictures.
// The script closes the app at the end.
import { spawn } from "node:child_process";
import { writeFileSync, mkdirSync } from "node:fs";
import { chromium } from "playwright-core";
import { fileURLToPath } from "node:url";

const exe = process.argv[2];
const out = new URL("./capture/", import.meta.url);
mkdirSync(out, { recursive: true });
const port = 9417;

const app = spawn(exe, ["--open-sample"], {
  env: {
    ...process.env,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}`,
    WEBVIEW2_USER_DATA_FOLDER: fileURLToPath(new URL("./webview-data/", import.meta.url)),
  },
  stdio: "ignore",
});

const wait = (ms) => new Promise((r) => setTimeout(r, ms));
let browser;
try {
  for (let i = 0; i < 40 && !browser; i++) {
    await wait(500);
    browser = await chromium.connectOverCDP(`http://127.0.0.1:${port}`).catch(() => null);
  }
  if (!browser) throw new Error("no CDP");
  const page = browser.contexts()[0].pages()[0];
  await page.setViewportSize({ width: 1600, height: 900 }).catch(() => {});
  await page.waitForSelector("#app:not([hidden]) #body-rows tr", { timeout: 20000 });
  await wait(500);
  const dump = async (name) => {
    writeFileSync(new URL(`${name}.html`, out), await page.evaluate(() => document.body.innerHTML));
    await page.screenshot({ path: fileURLToPath(new URL(`${name}.png`, out)) });
  };
  await dump("basics");
  await page.click('#main-tabs button[data-tab="dasas"]');
  await wait(400);
  await dump("dasas");
  await page.click("#dasa-view .dasa-table button.link >> nth=2");
  await wait(400);
  await dump("antardasas");
  await page.click("#back");
  await wait(300);
  await dump("start");
  console.log("ok");
} finally {
  if (browser) await browser.close().catch(() => {});
  app.kill();
}

