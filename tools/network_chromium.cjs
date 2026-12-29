// Launched by the opt-in Rust cross-play test with a local synthetic room.
const fs = require("node:fs");
const { chromium } = require("../target/web-smoke/node_modules/playwright");
(async () => {
  const port = Number(process.env.BURSEG_TEST_PORT || 18788);
  const invitation = fs.readFileSync(0, "utf8");
  const browser = await chromium.launch({headless: true, args: ["--no-proxy-server"]});
  const server = require("node:http").createServer((req, res) => {
    if (req.url === "/driver.wasm") {
      res.setHeader("Content-Type", "application/wasm");
      fs.createReadStream("target/cargo/wasm32-unknown-unknown/debug/examples/network_guest.wasm").pipe(res);
    } else {
      res.setHeader("Content-Type", "text/html");
      res.end("<title>Network test</title>");
    }
  });
  try {
    await new Promise(resolve => server.listen(port, "127.0.0.1", resolve));
    const page = await browser.newPage();
    page.on("console", msg => { if (msg.type() === "error") console.error(msg.text()); });
    await page.goto(`http://127.0.0.1:${port}/`);
    await page.evaluate(() => {
      window.timing = {frames: [], orders: [], oldest: 0, peak: 0};
      window.arrivals = [];
      const Socket = window.WebSocket;
      window.WebSocket = class extends Socket {
        constructor(url) {
          super(url);
          window.arrivals = [];
          this.addEventListener("message", () => {
            if (this.arrivals !== window.arrivals) return;
            arrivals.push(performance.now());
            timing.peak = Math.max(timing.peak, arrivals.length);
          });
          this.arrivals = arrivals;
        }
      };
      window.imports = {env: {}};
      window.miniquad_add_plugin = p => p.register_plugin(imports);
    });
    await page.addScriptTag({path: "web/network.js"});
    await page.evaluate(async invitation => {
      const {obs_ws_read: read, obs_ws_send: send} = imports.env;
      const tag = ptr => new Uint8Array(wasm_exports.memory.buffer, ptr + 2, 1)[0];
      let order;
      imports.env.obs_ws_send = (ptr, len) => {
        if (len >= 19 && tag(ptr) === 12) order = performance.now();
        if (len >= 19 && tag(ptr) === 18) timing.resume = performance.now();
        return send(ptr, len);
      };
      imports.env.obs_ws_read = (ptr, cap) => {
        const len = read(ptr, cap);
        if (len > 0) {
          const now = performance.now();
          timing.oldest = Math.max(timing.oldest, now - arrivals.shift());
          if (len >= 19 && tag(ptr) === 13 && order !== undefined) {
            timing.orders.push(now - order);
            order = undefined;
          }
          if (len >= 19 && tag(ptr) === 21) timing.cut = now;
          if (len >= 19 && tag(ptr) === 26) {
            if (timing.cut !== undefined) timing.recovery = now - timing.cut;
            if (timing.resume !== undefined) timing.resumed = now - timing.resume;
            timing.cut = timing.resume = undefined;
          }
        }
        return len;
      };
      const {instance} = await WebAssembly.instantiateStreaming(fetch("/driver.wasm"), imports);
      window.wasm_exports = instance.exports;
      const bytes = new TextEncoder().encode(invitation);
      if (bytes.length > 512) throw Error("Invalid invitation");
      new Uint8Array(wasm_exports.memory.buffer, wasm_exports.address(), bytes.length).set(bytes);
      wasm_exports.start(bytes.length);
      window.started = performance.now();
    }, invitation);
    const advance = stage => page.waitForFunction(target => {
      const start = performance.now();
      const status = wasm_exports.advance(performance.now() - started);
      timing.frames.push(performance.now() - start);
      if (status >= 100) throw Error("Guest driver failed " + status + " socket=" + imports.env.obs_ws_status() + " peak=" + timing.peak);
      return status >= target;
    }, stage, {polling: 10, timeout: 12000});
    await advance(3);
    await new Promise(resolve => setTimeout(resolve, 2000));
    await advance(4);
    const cdp = await page.context().newCDPSession(page);
    await cdp.send("Page.setWebLifecycleState", {state: "frozen"});
    await new Promise(resolve => setTimeout(resolve, 15000));
    await cdp.send("Page.setWebLifecycleState", {state: "active"});
    await advance(6);
    const stats = await page.evaluate(() => {
      const pct = (v,p) => v.sort((a,b) => a-b)[Math.floor((v.length-1)*p)];
      if (!timing.orders.length || ![timing.oldest, timing.recovery, timing.resumed].every(Number.isFinite)) throw Error("Missing samples");
      return {orders:timing.orders.length, p50:pct(timing.orders,.5), p95:pct(timing.orders,.95),
        frame95:pct(timing.frames,.95), peak:timing.peak, age:timing.oldest, beginToCaught:timing.recovery, resumeToCaught:timing.resumed};
    });
    console.log(process.env.BURSEG_TEST_CASE, "browser_ms", JSON.stringify(stats));
    console.log("PASS Chromium guest, 15s suspension, authenticated recovery and replay");
  } finally {
    server.close();
    await browser.close();
  }
})().catch(e => { console.error(e); process.exitCode = 1; });
