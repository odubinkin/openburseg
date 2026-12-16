// Browser smoke checks for a distribution and explicitly selected local files.
const assert = require("node:assert/strict");
const fs = require("node:fs/promises");
const path = require("node:path");
const { createHash } = require("node:crypto");
const root = path.resolve(__dirname, "..");
const { chromium } = require(path.join(root, "target/web-smoke/node_modules/playwright"));
const [dist, oversized, localPack] = process.argv.slice(2);
assert.ok(dist && oversized, "Pass a distribution path and an oversized synthetic file.");
const types = {
  "index.html": "text/html",
  "mq_js_bundle.js": "application/javascript",
  "audio-worklet.js": "application/javascript",
  "openburseg-icon.png": "image/png",
  "openburseg.wasm": "application/wasm",
  "pack-picker.js": "application/javascript",
};

(async () => {
  let browser;
  try {
    browser = await chromium.launch({headless: true, args: ["--enable-unsafe-swiftshader"]});
    const page = await browser.newPage({viewport: {width: 960, height: 720}});
    const origin = "https://openburseg.invalid";
    const unexpectedRequests = [];
    page.on("request", request => {
      const url = new URL(request.url());
      if (!["http:", "https:"].includes(url.protocol)) return;
      const allowed = url.pathname === "/" || url.pathname === "/favicon.ico" ||
        Object.hasOwn(types, url.pathname.slice(1));
      if (url.origin !== origin || !allowed) unexpectedRequests.push(url.pathname);
    });
    await page.route("**/*", async route => {
      const url = new URL(route.request().url());
      if (url.origin !== origin) return route.abort();
      const name = url.pathname === "/" ? "index.html" : url.pathname.slice(1);
      if (!Object.hasOwn(types, name)) {
        return route.fulfill({status: name === "favicon.ico" ? 204 : 404});
      }
      return route.fulfill({path: path.join(dist, name), contentType: types[name]});
    });
    // A second processor measures both channels on the device thread.
    // Its reports survive graphics stalls that can delay main-thread polling.
    const probeSource = `
      class SmokeAudioProbe extends AudioWorkletProcessor {
        frames = 0;
        audible = false;

        process([channels]) {
          this.frames += channels[0]?.length ?? 128;
          this.audible ||= channels.some(channel => channel.some(sample => Math.abs(sample) > 0.001));
          if (this.frames >= 960) {
            this.port.postMessage(this.audible);
            this.frames = 0;
            this.audible = false;
          }
          return true;
        }
      }
      registerProcessor("openburseg-smoke-audio-probe", SmokeAudioProbe);
    `;
    const workletSource = await fs.readFile(path.join(dist, "audio-worklet.js"), "utf8") + probeSource;
    await page.addInitScript(source => {
      // Chromium's worklet fetch bypasses Playwright routing. Load the
      // packaged script through a local blob so the test needs no server.
      const addModule = AudioWorklet.prototype.addModule;
      AudioWorklet.prototype.addModule = function (requested, options) {
        if (new URL(requested).pathname !== "/audio-worklet.js") {
          throw new Error("Unexpected worklet module: " + requested);
        }
        const url = URL.createObjectURL(new Blob([source], {type: "application/javascript"}));
        return addModule.call(this, url, options).finally(() => URL.revokeObjectURL(url));
      };
      const stats = window.dune2AudioProbe = {
        rate: 0, contexts: 0, opened: 0, closed: 0, worklets: 0, callbacks: 0, audible: 0, quiet: 0,
        bootCallbacks: 0, bootAudible: 0
      };
      window.packReads = 0;
      const read = File.prototype.arrayBuffer;
      File.prototype.arrayBuffer = function () {
        window.packReads += 1;
        return read.call(this);
      };
      const Context = window.AudioContext;
      window.AudioContext = class extends Context {
        constructor(options) {
          super(options);
          stats.contexts += 1;
        }
      };
      function observe(stream, audible) {
        stats.callbacks += 1;
        stats.audible += Number(audible);
        stats.quiet = audible ? 0 : stats.quiet + 1;
        if (stream === 1) {
          stats.bootCallbacks += 1;
          stats.bootAudible += Number(audible);
        }
      }
      if (typeof AudioWorkletNode === "function") {
        const DeviceNode = window.AudioWorkletNode;
        window.AudioWorkletNode = class extends DeviceNode {
          constructor(context, processor, options) {
            super(context, processor, options);
            const stream = ++stats.opened;
            stats.worklets += 1;
            stats.rate = context.sampleRate;
            const meter = new DeviceNode(context, "openburseg-smoke-audio-probe", {
              numberOfInputs: 1,
              numberOfOutputs: 1,
              outputChannelCount: [2],
              channelCount: 2,
              channelCountMode: "explicit",
            });
            meter.port.onmessage = ({data}) => observe(stream, data);
            this.connect(meter);
            meter.connect(context.destination);
            const disconnect = this.disconnect.bind(this);
            this.disconnect = () => {
              stats.closed += 1;
              disconnect();
              meter.port.onmessage = null;
              meter.port.close();
              meter.disconnect();
            };
          }
        };
      }
      const createProcessor = AudioContext.prototype.createScriptProcessor;
      AudioContext.prototype.createScriptProcessor = function (...args) {
        const processor = createProcessor.apply(this, args);
        const stream = ++stats.opened;
        stats.rate = this.sampleRate;
        const disconnect = processor.disconnect.bind(processor);
        processor.disconnect = () => {
          stats.closed += 1;
          disconnect();
        };
        // Observe actual device buffers after the application's listener.
        queueMicrotask(() => processor.addEventListener("audioprocess", ({outputBuffer}) => {
          const channels = [outputBuffer.getChannelData(0), outputBuffer.getChannelData(1)];
          const audible = channels.some(channel => channel.some(sample => Math.abs(sample) > 0.001));
          observe(stream, audible);
        }));
        return processor;
      };
    }, workletSource);
    const errors = [];
    page.on("pageerror", e => errors.push(String(e)));
    page.on("console", msg => {
      if (msg.type() === "error") errors.push(msg.text());
    });
    await page.goto(origin);
    const favicon = await page.evaluate(async () => {
      const link = document.querySelector('link[rel="icon"]');
      const image = new Image();
      image.src = link.href;
      await image.decode();
      return [new URL(link.href).pathname, image.naturalWidth, image.naturalHeight];
    });
    assert.deepEqual(favicon, ["/openburseg-icon.png", 64, 64]);
    console.log("PASS: the local favicon decodes at 64 by 64 pixels");
    const picker = page.getByLabel("Local asset pack");
    const status = page.getByRole("status");
    const sound = () => page.evaluate(() => window.dune2AudioProbe);
    const reads = () => page.evaluate(() => window.packReads);
    const ready = async message => {
      await status.filter({hasText: message}).waitFor();
      assert.ok(await picker.isEnabled(), "the picker did not allow retry");
    };
    await ready("Choose a local asset pack to continue.");
    await picker.dispatchEvent("cancel");
    await ready("Selection canceled.");
    await picker.setInputFiles(oversized);
    await ready("exceeds the asset pack size limit");
    assert.equal(await reads(), 0, "an oversized file was read");
    await picker.setInputFiles({
      name: "malformed.pack",
      mimeType: "application/octet-stream",
      buffer: Buffer.from("invented invalid archive"),
    });
    await ready("not a valid OpenBurseg asset pack");
    assert.equal(await reads(), 1, "the malformed file was not passed to the decoder");
    assert.equal((await sound()).contexts, 0, "audio opened before resource validation");
    assert.deepEqual(unexpectedRequests, [], "the page requested an unlisted file");
    assert.deepEqual(errors, [], "browser runtime errors while selecting a pack");
    console.log("PASS: no pack requests, cancellation, oversized file rejection, and malformed file retry");
    if (!localPack) return;

    await picker.setInputFiles(localPack);
    await picker.waitFor({state: "hidden"});
    assert.equal(await reads(), 2, "the valid retry did not use the local file");
    const canvas = page.locator("#glcanvas");
    await canvas.evaluate(element => {
      element.addEventListener("contextmenu", event => event.preventDefault());
    });
    await canvas.focus();
    const pressA = async () => {
      await page.keyboard.press("Enter", {delay: 80});
      await page.waitForTimeout(140);
    };
    await page.waitForFunction(() => window.dune2AudioProbe.opened >= 1, null, {timeout: 30000});
    assert.equal((await sound()).contexts, 1, "the successful retry must open one audio context");
    await page.keyboard.press("Shift", {delay: 80}); // Unlock audio without issuing a game button.
    await page.waitForFunction(() => window.dune2AudioProbe.opened >= 2, null, {timeout: 30000});
    const boot = await sound();
    assert.ok(boot.bootCallbacks > 0, "the boot audio stream never supplied a device buffer");
    assert.equal(boot.bootAudible, 0, "boot played audio before the title bank");
    // Advance the real title menu and campaign route. Opening the third
    // device stream marks the title-to-game bank switch.
    for (let attempt = 0; attempt < 120 && (await sound()).opened < 3; attempt += 1) {
      await pressA();
    }
    const afterTitle = await sound();
    assert.equal(afterTitle.opened, 3, "Start Game did not reach its game bank");
    assert.equal(afterTitle.closed, 2, "previous banks still own a device stream");
    for (let attempt = 0; attempt < 75; attempt += 1) {
      await pressA();
    }
    // A confirm after mission entry can open the production panel. Click its
    // Exit card, then release any battlefield selection before camera input.
    await page.waitForTimeout(700);
    await canvas.hover({position: {x: 145, y: 195}});
    await page.waitForTimeout(400);
    await canvas.click({position: {x: 145, y: 195}, delay: 100});
    await page.waitForTimeout(700);
    await canvas.click({button: "right", delay: 100});

    async function capture() {
      // Render loop draws independently; allow the WASM asset decoder and
      // first texture upload to finish before capturing the visible canvas.
      await page.waitForTimeout(700);
      const pixels = await canvas.screenshot();
      return createHash("sha256").update(pixels).digest("hex");
    }
    const mission = await capture();
    await page.keyboard.down("ArrowRight");
    await page.waitForTimeout(900);
    await page.keyboard.up("ArrowRight");
    const scrolled = await capture();
    assert.notEqual(mission, scrolled, "live battlefield did not scroll");

    async function waitForQuiet(label) {
      try {
        await page.waitForFunction(
          () => window.dune2AudioProbe.quiet >= 12, null, {timeout: 8000}
        );
      } catch (error) {
        throw new Error(`Audio did not settle after ${label}: ${JSON.stringify(await sound())}`, {cause: error});
      }
    }
    async function hear(key, label) {
      const {audible} = await sound();
      await page.keyboard.down(key);
      try {
        await page.waitForTimeout(80);
        await page.waitForFunction(
          previous => window.dune2AudioProbe.audible > previous, audible, {timeout: 5000}
        );
      } catch (error) {
        throw new Error(`No audio for ${label}`, {cause: error});
      } finally {
        await page.keyboard.up(key);
      }
      await waitForQuiet(label);
    }
    async function hoverSettingsRow(y) {
      const {width, height} = await canvas.boundingBox();
      const scale = Math.min(width / 320, height / 224);
      await canvas.hover({position: {
        x: (width - 320 * scale) / 2 + 56 * scale,
        y: (height - 224 * scale) / 2 + y * scale,
      }});
      await page.waitForTimeout(150);
    }
    await hear("p", "Settings opening");
    await hoverSettingsRow(152); // Choose House
    await waitForQuiet("selecting Choose House");
    await hear("Enter", "opening the confirmation (FM)");
    await hear("ArrowRight", "confirmation cursor arrival (FM)");
    await hear("Enter", "declining the confirmation (FM)");
    await hoverSettingsRow(88); // Sound
    await page.keyboard.press("Enter", {delay: 80});
    for (const label of ["Effects", "Music preview", "Effect preview"]) {
      await hear("ArrowDown", label);
    }
    await hear("ArrowLeft", "wrapping sound preview");
    await hear("ArrowLeft", "selecting Reporting");
    await hear("Enter", "Reporting preview (PCM)");

    await hoverSettingsRow(40); // Back
    await page.keyboard.press("Enter", {delay: 80});
    await hoverSettingsRow(120); // Password
    await page.keyboard.press("Enter", {delay: 80});
    const password = await capture();
    await page.keyboard.type("pAx");
    await page.keyboard.press("Backspace");
    assert.notEqual(await capture(), password, "the password buffer ignored typed text");
    await waitForQuiet("typing a password");
    await hear("Enter", "submitting a typed password");
    await hear("Escape", "Settings reopening after password cancel");
    const settings = await capture();
    assert.notEqual(settings, password, "Start did not return from Password to Settings");
    await page.keyboard.down("p");
    await page.waitForTimeout(2000);
    const resumed = await capture();
    await page.keyboard.up("p");
    assert.notEqual(resumed, settings, "holding Start did not return from Settings");
    await page.keyboard.down("ArrowLeft");
    await page.waitForTimeout(900);
    await page.keyboard.up("ArrowLeft");
    assert.notEqual(await capture(), resumed, "resumed battlefield did not scroll");

    const stats = await sound();
    assert.equal(stats.rate, 48000);
    assert.equal(stats.worklets, stats.opened, "Chromium must play each bank through the worklet");
    assert.ok(stats.callbacks > stats.audible && stats.audible > 0, "expected audible and silent buffers");
    assert.deepEqual(unexpectedRequests, [], "the page requested an unlisted file");
    assert.deepEqual(errors, [], "browser runtime errors");
    console.log("PASS: WASM assets, live battlefield and camera input");
    console.log(`PASS: ${boot.bootCallbacks} silent boot audio callbacks before the title bank`);
    console.log("PASS: Escape on Password reopens Settings with audible feedback");
    console.log(`PASS: Web Audio Settings FM and PCM through ${stats.callbacks} stereo callbacks (${stats.audible} audible)`);
  } finally {
    if (browser) await browser.close();
  }
})().catch(e => { console.error(e); process.exitCode = 1; });
