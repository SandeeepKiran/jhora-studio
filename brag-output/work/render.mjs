// Render the composition frame by frame with a headless Edge, then (outside) join the frames with ffmpeg.
// Usage: node render.mjs frames            -> work/frames/00000.jpg ...
//        node render.mjs stills 1.5 4 ...  -> work/stills/t-1.5.png ...
import http from "node:http";
import { readFile, mkdir } from "node:fs/promises";
import { extname } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright-core";

const root = fileURLToPath(new URL("../composition/", import.meta.url));
const types = { ".html": "text/html", ".css": "text/css", ".js": "text/javascript", ".svg": "image/svg+xml" };
const server = http.createServer(async (req, res) => {
  try {
    const path = decodeURIComponent(new URL(req.url, "http://x").pathname).replace(/^\/+/, "") || "index.html";
    const body = await readFile(root + path);
    res.writeHead(200, { "content-type": types[extname(path)] || "application/octet-stream" });
    res.end(body);
  } catch {
    res.writeHead(404).end();
  }
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));
const port = server.address().port;

const mode = process.argv[2];
const browser = await chromium.launch({ channel: "msedge", headless: true });
try {
  const page = await browser.newPage({ viewport: { width: 1920, height: 1080 }, deviceScaleFactor: 1 });
  await page.goto(`http://127.0.0.1:${port}/index.html`);
  await page.evaluate(() => window.ready);
  const shot = async (t, path, type) => {
    await page.evaluate((tt) => window.seek(tt), t);
    await page.screenshot({ path, type, ...(type === "jpeg" ? { quality: 92 } : {}) });
  };
  if (mode === "frames") {
    const dir = fileURLToPath(new URL("./frames/", import.meta.url));
    await mkdir(dir, { recursive: true });
    const fps = 30;
    const total = Math.round((await page.evaluate(() => window.DURATION)) * fps);
    for (let i = 0; i < total; i++) {
      await shot(i / fps, `${dir}${String(i).padStart(5, "0")}.jpg`, "jpeg");
      if (i % 100 === 0) console.log(`frame ${i}/${total}`);
    }
    console.log(`frames ${total}`);
  } else {
    const dir = fileURLToPath(new URL("./stills/", import.meta.url));
    await mkdir(dir, { recursive: true });
    for (const t of process.argv.slice(3).map(Number)) await shot(t, `${dir}t-${t}.png`, "png");
    console.log("stills done");
  }
} finally {
  await browser.close();
  server.close();
}
