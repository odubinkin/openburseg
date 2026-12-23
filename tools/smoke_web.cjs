// Browser smoke checks for a distribution and explicitly selected local files.
const assert = require("node:assert/strict");
const { createHash } = require("node:crypto");
const fs = require("node:fs/promises");
const path = require("node:path");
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
    const directory = await fs.readdir(dist);
    const filenames = {};
    const servedTypes = {};
    for (const [name, type] of Object.entries(types)) {
      const {name: stem, ext} = path.parse(name);
      const filename = directory.find(entry =>
        entry === name || (entry.startsWith(stem + ".") && entry.endsWith(ext)));
      assert.ok(filename, `Missing ${name} in the browser build`);
      if (filename !== name) {
        const version = createHash("sha256").update(await fs.readFile(path.join(dist, filename))).digest("hex");
        assert.equal(filename, `${stem}.${version}${ext}`);
      }
      filenames[name] = filename;
      servedTypes[filename] = type;
    }
    browser = await chromium.launch({headless: true, args: ["--enable-unsafe-swiftshader"]});
    const page = await browser.newPage({viewport: {width: 960, height: 720}});
    const origin = "https://openburseg.invalid";
    const unexpectedRequests = [];
    page.on("request", request => {
      const url = new URL(request.url());
      if (!["http:", "https:"].includes(url.protocol)) return;
      const allowed = url.pathname === "/" || url.pathname === "/favicon.ico" ||
        Object.hasOwn(servedTypes, url.pathname.slice(1));
      if (url.origin !== origin || !allowed) unexpectedRequests.push(url.pathname);
    });
    await page.route("**/*", async route => {
      const url = new URL(route.request().url());
      if (url.origin !== origin) return route.abort();
      const name = url.pathname === "/" ? "index.html" : url.pathname.slice(1);
      if (!Object.hasOwn(servedTypes, name)) {
        return route.fulfill({status: name === "favicon.ico" ? 204 : 404});
      }
      return route.fulfill({path: path.join(dist, name), contentType: servedTypes[name]});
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
    const worklet = filenames["audio-worklet.js"];
    const loaderSource = await fs.readFile(path.join(dist, filenames["mq_js_bundle.js"]), "utf8");
    assert.ok(loaderSource.includes(`"${worklet}"`), "bundle does not reference the packaged worklet");
    const workletSource = await fs.readFile(path.join(dist, worklet), "utf8") + probeSource;
    await page.addInitScript(({source, worklet}) => {
      // Observe dimensions only. Ignore storage allocations and the test probe.
      window.frameTransfers = {uploads: 0, reads: 0};
      window.worldPasses = 0;
      for (const api of [window.WebGLRenderingContext, window.WebGL2RenderingContext]) {
        if (!api) continue;
        const viewport = api.prototype.viewport;
        api.prototype.viewport = function (x, y, width, height) {
          if (width > 320 && height > 224 && this.getParameter(this.FRAMEBUFFER_BINDING)) {
            window.worldPasses++;
          }
          return viewport.call(this, x, y, width, height);
        };
        for (const [name, offset] of [["texImage2D", 3], ["texSubImage2D", 4], ["readPixels", 2]]) {
          const invoke = api.prototype[name];
          api.prototype[name] = function (...args) {
            if (args[offset] === 320 && args[offset + 1] === 224) {
              if (name === "readPixels") window.frameTransfers.reads++;
              else if (args[8]) window.frameTransfers.uploads++;
            }
            return invoke.apply(this, args);
          };
        }
      }
      // Chromium's worklet fetch bypasses Playwright routing. Load the
      // packaged script through a local blob so the test needs no server.
      const addModule = AudioWorklet.prototype.addModule;
      AudioWorklet.prototype.addModule = function (requested, options) {
        if (new URL(requested).pathname !== "/" + worklet) {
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
    }, {source: workletSource, worklet});
    const errors = [];
    page.on("pageerror", e => errors.push(String(e)));
    page.on("console", msg => {
      if (msg.type() === "error") errors.push(msg.text());
    });
    await page.goto(origin);
    const pickerScript = page.locator('script[src^="pack-picker."]');
    assert.equal(await pickerScript.getAttribute("src"), filenames["pack-picker.js"]);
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
    const canvas = page.locator("#glcanvas");
    const menuCanceled = element => !element.dispatchEvent(
      new MouseEvent("contextmenu", {button: 2, bubbles: true, cancelable: true}));
    assert.equal(await canvas.evaluate(menuCanceled), true, "game canvas allows the browser menu");
    assert.equal(await picker.evaluate(menuCanceled), false, "pack picker blocks the browser menu");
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
    await page.waitForFunction(() =>
      document.querySelector("#audio-start").open || window.dune2AudioProbe.bootCallbacks > 0);
    const start = page.getByRole("button", {name: "Click to start"});
    if (await start.isVisible()) await start.click();
    await canvas.focus();
    const pressA = async () => {
      await page.keyboard.press("Enter", {delay: 80});
      await page.waitForTimeout(140);
    };
    await page.waitForFunction(() => window.dune2AudioProbe.opened >= 1, null, {timeout: 30000});
    assert.equal((await sound()).contexts, 1, "the successful retry must open one audio context");
    await page.waitForFunction(() => window.dune2AudioProbe.bootCallbacks > 0);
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

    // Compare only in the page. Never encode or export a local game image.
    // Sample after the last window draw and before WebGL discards its buffer.
    async function observePicture() {
      await page.waitForTimeout(700);
      return canvas.evaluate(element => new Promise((resolve, reject) => {
        const gl = element.getContext("webgl2") || element.getContext("webgl");
        const clear = gl.clear;
        const timeout = setTimeout(() => {
          gl.clear = clear;
          reject(Error("No window clear during observation"));
        }, 5000);
        gl.clear = function (...args) {
          clear.apply(this, args);
          if (this.getParameter(this.FRAMEBUFFER_BINDING)) return;
          this.clear = clear;
          queueMicrotask(() => {
            const w = gl.drawingBufferWidth;
            const h = gl.drawingBufferHeight;
            const pixels = new Uint8Array(w * h * 4);
            gl.readPixels(0, 0, w, h, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
            // Only an opaque observation number crosses the browser boundary.
            let hash = 0;
            for (const byte of pixels) hash = Math.imul(hash ^ byte, 16777619);
            pixels.fill(0);
            const seen = element.observations ??= new Map();
            if (!seen.has(hash)) seen.set(hash, seen.size);
            clearTimeout(timeout);
            resolve(seen.get(hash));
          });
        };
      }));
    }
    const mission = await observePicture();
    const beforeScroll = await page.evaluate(() => window.frameTransfers);
    await page.keyboard.down("ArrowRight");
    await page.waitForTimeout(900);
    await page.keyboard.up("ArrowRight");
    const scrolled = await observePicture();
    assert.notEqual(mission, scrolled, "live battlefield did not scroll");
    const afterScroll = await page.evaluate(() => window.frameTransfers);
    if (process.env.OPENBURSEG_RENDERER !== "software") {
      assert.equal(afterScroll.uploads, 0, "native play uploaded a CPU frame");
      assert.equal(afterScroll.reads, 0, "native play read back a logical frame");
      console.log("PASS: native battlefield starts and scrolls without logical frame transfers");
    } else {
      assert.ok(afterScroll.uploads > beforeScroll.uploads, "software reference was not selected");
    }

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
    const extended = process.env.OPENBURSEG_RENDERER !== "software" &&
      process.env.OPENBURSEG_VIEW !== "classic";
    if (extended) {
      assert.ok(await page.evaluate(() => window.worldPasses > 0), "Extended world target absent");
      await page.keyboard.press("Minus", {delay: 90});
      await page.keyboard.press("Shift+Equal", {delay: 90});
      await page.mouse.wheel(0, 120);
      await page.waitForTimeout(300);
    }
    const worldPasses = await page.evaluate(() => window.worldPasses);
    await hear("p", "Settings opening");
    if (extended) {
      assert.ok(await page.evaluate(() => window.worldPasses) > worldPasses,
        "pause did not retain the Extended world target");
      console.log("PASS: Extended world projection during pause");
    }
    await hoverSettingsRow(152); // Graphics
    await page.keyboard.press("Enter", {delay: 90});
    const reference = process.env.OPENBURSEG_RENDERER === "software";
    await hoverSettingsRow(56); // View or reference sampling
    await page.keyboard.press("ArrowRight", {delay: 90});
    await hoverSettingsRow(reference ? 56 : 104); // Sampling or Effect
    let previous = await observePicture();
    for (let i = 0; i < (reference ? 2 : 7); i++) {
      await page.keyboard.press("ArrowRight", {delay: 90});
      const current = await observePicture();
      assert.notEqual(current, previous, "graphics did not change");
      previous = current;
    }
    await hoverSettingsRow(reference ? 88 : 136); // Reset display defaults
    await page.keyboard.press("Enter", {delay: 90});
    await hoverSettingsRow(40); // Back
    await page.keyboard.press("Enter", {delay: 90});
    await hoverSettingsRow(120); // Choose House
    await waitForQuiet("selecting Choose House");
    await hear("Enter", "opening the confirmation (FM)");
    await hear("ArrowRight", "confirmation cursor arrival (FM)");
    await hear("Enter", "declining the confirmation (FM)");
    await hoverSettingsRow(168); // Sound
    await page.keyboard.press("Enter", {delay: 80});
    for (const label of ["Effects", "Music preview", "Effect preview"]) {
      await hear("ArrowDown", label);
    }
    await hear("ArrowLeft", "wrapping sound preview");
    await hear("ArrowLeft", "selecting Reporting");
    await hear("Enter", "Reporting preview (PCM)");

    await hoverSettingsRow(40); // Back
    await page.keyboard.press("Enter", {delay: 80});
    await hoverSettingsRow(88); // Password
    await page.keyboard.press("Enter", {delay: 80});
    const password = await observePicture();
    await page.keyboard.type("pAx");
    await page.keyboard.press("Backspace");
    assert.notEqual(await observePicture(), password, "the password buffer ignored typed text");
    await waitForQuiet("typing a password");
    await hear("Enter", "submitting a typed password");
    await hear("Escape", "Settings reopening after password cancel");
    const settings = await observePicture();
    assert.notEqual(settings, password, "Start did not return from Password to Settings");
    await page.keyboard.down("p");
    await page.waitForTimeout(2000);
    const resumed = await observePicture();
    await page.keyboard.up("p");
    assert.notEqual(resumed, settings, "holding Start did not return from Settings");
    await page.keyboard.down("ArrowLeft");
    await page.waitForTimeout(900);
    await page.keyboard.up("ArrowLeft");
    assert.notEqual(await observePicture(), resumed, "resumed battlefield did not scroll");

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
