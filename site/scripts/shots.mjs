// Screenshots of the built site, to judge it by eye: every page at 1280 and
// 390 pixels wide in both themes, and the start page's routes with answers
// chosen, shot at their section alone. Run from site/ after `bun run build`,
// inside the devenv shell, whose PLAYWRIGHT_BROWSERS_PATH holds Chromium:
//
//   devenv shell -- bun run shots <out-dir> [page ...]

import { existsSync, mkdirSync, readFileSync, statSync } from "node:fs";
import { createServer } from "node:http";
import { dirname, extname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const here = dirname(fileURLToPath(import.meta.url));
const dist = resolve(here, "../dist");
const [out = resolve(here, "../shots"), ...only] = process.argv.slice(2);
// Each shot's page; one with answers has each answer's label clicked, by
// its question's name and its value, and is shot at the element `at`.
const pages = {
  start: { path: "/" },
  overview: { path: "/overview/" },
  "how-it-works": { path: "/how-it-works/" },
  "how-it-fits": { path: "/how-it-fits/" },
  design: { path: "/design/" },
  roadmap: { path: "/roadmap/" },
  routes: {
    path: "/",
    answers: [
      ["hosts", "several"],
      ["family", "no"],
      ["cloud", "yes"],
    ],
    at: "#routes",
  },
};
const widths = [1280, 390];
const themes = ["dark", "light"];

const types = {
  ".html": "text/html",
  ".css": "text/css",
  ".js": "text/javascript",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".woff2": "font/woff2",
  ".woff": "font/woff",
  ".json": "application/json",
};
const server = createServer((req, res) => {
  const path = decodeURIComponent(new URL(req.url, "http://x").pathname);
  let file = join(dist, path);
  if (existsSync(file) && statSync(file).isDirectory()) file = join(file, "index.html");
  if (!existsSync(file)) return res.writeHead(404).end();
  res
    .writeHead(200, { "content-type": types[extname(file)] || "application/octet-stream" })
    .end(readFileSync(file));
}).listen(0);
const origin = `http://127.0.0.1:${server.address().port}`;

mkdirSync(out, { recursive: true });

// Chromium draws at most 16384 device pixels down in one shot, and repeats
// the page's top below that; a page taller than that at twice its scale is
// shot at its own scale.
const most = 16384;

// Shoots one page at one width, theme and scale, unless it is too tall for
// that scale: whether it shot.
const shoot = async (browser, { name, path, answers, at, theme, width, scale }) => {
  // The family diagram is animated; the page is shot as a reader who asks
  // for less motion sees it, at the diagram's still frame.
  const ctx = await browser.newContext({
    viewport: { width, height: 900 },
    colorScheme: theme,
    deviceScaleFactor: scale,
    reducedMotion: "reduce",
  });
  try {
    const page = await ctx.newPage();
    await page.goto(origin + path, { waitUntil: "networkidle" });
    await page.evaluate(() => document.fonts.ready);
    for (const [question, value] of answers) {
      await page.click(`label:has(input[name="${question}"][value="${value}"])`);
    }
    await page.waitForTimeout(200);
    const file = join(out, `${name}-${width}-${theme}.png`);
    if (at) {
      await page.locator(at).screenshot({ path: file });
      return true;
    }
    const tall = await page.evaluate(() => document.documentElement.scrollHeight);
    if (tall * scale > most && scale > 1) return false;
    await page.screenshot({ path: file, fullPage: true });
    return true;
  } finally {
    await ctx.close();
  }
};

// The full Chromium, which is the one the devenv shell's Nix store holds.
const browser = await chromium.launch({ channel: "chromium" });
try {
  for (const [name, { path, answers = [], at }] of Object.entries(pages)) {
    if (only.length && !only.includes(name)) continue;
    for (const theme of themes) {
      for (const width of widths) {
        const shot = { name, path, answers, at, theme, width };
        if (!(await shoot(browser, { ...shot, scale: 2 }))) {
          await shoot(browser, { ...shot, scale: 1 });
        }
      }
    }
  }
} finally {
  await browser.close();
  server.close();
}
console.log(`shots in ${out}`);
