// Loads dist/ in a headless browser, opens the shutter, waits for the burner, presses keys and
// checks that they do something and that sound comes out. Fails on any console error.
// Pictures go to out/. Usage: node scripts/web_smoke.cjs
// Needs the `playwright` package and a Chromium.
const fs = require("fs");
const http = require("http");
const path = require("path");
const { chromium } = require("playwright");

const root = path.join(__dirname, "..");
const types = {
  ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".png": "image/png",
};
// Without a GPU a single frame can take a second.
const PATIENCE = 90000;

const server = http.createServer((req, res) => {
  const name = new URL(req.url, "http://x").pathname;
  const file = path.join(root, "dist", path.normalize(name === "/" ? "/index.html" : name));
  fs.readFile(file, (err, data) => {
    res.writeHead(err ? 404 : 200, { "content-type": types[path.extname(file)] ?? "text/plain" });
    res.end(err ? "not found" : data);
  });
});

async function main() {
  await new Promise((ok) => server.listen(0, "127.0.0.1", ok));
  const browser = await chromium.launch({
    args: [
      "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist",
    ],
  });
  const page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
  page.setDefaultTimeout(PATIENCE);
  const errors = [];
  const log = [];
  page.on("console", (m) => {
    log.push(m.text());
    if (m.type() === "error" || /\bERROR\b/.test(m.text())) errors.push(m.text());
  });
  page.on("pageerror", (e) => {
    // winit leaves the event loop this way on purpose.
    if (!String(e).includes("Using exceptions for control flow")) errors.push(String(e));
  });
  // Listens to what the game hands to the sound card.
  await page.addInitScript(() => {
    // Without a real pointer to hold on to, headless Chromium answers a pointer lock with an
    // endless stream of mouse movements and has no time left to draw. So only note the wish.
    window.locks = 0;
    Element.prototype.requestPointerLock = async () => {
      window.locks += 1;
    };
    window.heard = { buffers: 0, peak: 0 };
    const copy = AudioBuffer.prototype.copyToChannel;
    AudioBuffer.prototype.copyToChannel = function (samples, ...rest) {
      window.heard.buffers += 1;
      for (const s of samples) window.heard.peak = Math.max(window.heard.peak, Math.abs(s));
      return copy.call(this, samples, ...rest);
    };
  });
  const said = async (what) => {
    for (let i = 0; i < PATIENCE / 100; i++) {
      if (log.some((l) => l.includes(what))) return;
      await page.waitForTimeout(100);
    }
    throw new Error(`never logged "${what}". Last lines:\n${log.slice(-8).join("\n")}`);
  };
  const shot = (name) => page.screenshot({ path: path.join(root, "out", `web_${name}.png`) });

  fs.mkdirSync(path.join(root, "out"), { recursive: true });
  const started = Date.now();
  try {
    await page.goto(`http://127.0.0.1:${server.address().port}/`);
    await page.waitForFunction(() => document.getElementById("shutter").naturalWidth > 0);
    await shot("shutter");
    const words = await page.evaluate(() => document.title + document.body.innerText);
    if (/[A-Za-z]/.test(words)) throw new Error(`the page says "${words}"`);
    await page.click("#shutter");
    // The night before: turn the head until it points at something, and click.
    const lookFor = async (what, dx, dy) => {
      const from = log.length;
      for (let i = 0; i < 60; i++) {
        if (log.slice(from).some((l) => l.includes(`looking at ${what}`))) return;
        x += dx;
        y += dy;
        await page.mouse.move(x, y);
        await page.waitForTimeout(400);
      }
      throw new Error(`never looked at ${what}. Last lines:\n${log.slice(-8).join("\n")}`);
    };
    const click = async () => {
      await page.mouse.down();
      await page.waitForTimeout(150);
      await page.mouse.up();
    };
    let [x, y] = [640, 360];
    await said("the evening before");
    await page.mouse.move(x, y);
    await page.waitForTimeout(2500);
    await shot("evening");
    await lookFor("Book(1)", 0, 12);
    await click();
    await said("opened 1");
    await said("looking at On");
    await page.waitForTimeout(1500);
    await shot("book");
    await click();
    await said("page 1");
    await page.waitForTimeout(1500);
    await click();
    await said("closed 1");
    await page.waitForTimeout(1500);
    await lookFor("Cord", -16, -13);
    await click();
    await said("the lamp goes out");
    await said("the evening is over");
    await said("the burner is lit");
    await page.waitForTimeout(2500);
    await shot("work");
    await page.keyboard.press("KeyF");
    await said("left hand: TakePlate");
    await page.keyboard.press("Digit1");
    await said("left hand: Ingredient(0)");
    await page.keyboard.down("KeyU");
    await page.waitForTimeout(400);
    await page.keyboard.up("KeyU");
    await said("tossed");
    await page.waitForTimeout(1500);
    await shot("played");
    if (!(await page.evaluate(() => window.locks))) throw new Error("never asked for the mouse");
    const heard = await page.evaluate(() => window.heard);
    if (heard.buffers < 10 || heard.peak < 0.02 || heard.peak > 1) {
      throw new Error(`the sound is wrong: ${JSON.stringify(heard)}`);
    }
    console.log(`sound: ${heard.buffers} buffers, peak ${heard.peak.toFixed(2)}`);
  } finally {
    await browser.close();
    server.close();
  }
  if (errors.length) throw new Error("console errors:\n" + errors.join("\n"));
  console.log(`browser check passed in ${((Date.now() - started) / 1000).toFixed(0)} s`);
}

main().catch((e) => {
  console.error(e.message);
  process.exit(1);
});
