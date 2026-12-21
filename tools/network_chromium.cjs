// Launched by the opt-in Rust cross-play test with a local synthetic room.
const fs = require("node:fs");
const { chromium } = require("../target/web-smoke/node_modules/playwright");
(async () => {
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
    await new Promise(resolve => server.listen(18788, "127.0.0.1", resolve));
    const page = await browser.newPage();
    page.on("console", msg => { if (msg.type() === "error") console.error(msg.text()); });
    await page.goto("http://127.0.0.1:18788/");
    await page.evaluate(() => {
      window.imports = {env: {}};
      window.miniquad_add_plugin = p => p.register_plugin(imports);
    });
    await page.addScriptTag({path: "web/network.js"});
    await page.evaluate(async invitation => {
      const {instance} = await WebAssembly.instantiateStreaming(fetch("/driver.wasm"), imports);
      window.wasm_exports = instance.exports;
      const bytes = new TextEncoder().encode(invitation);
      if (bytes.length > 512) throw Error("Invalid invitation");
      new Uint8Array(wasm_exports.memory.buffer, wasm_exports.address(), bytes.length).set(bytes);
      wasm_exports.start(bytes.length);
      window.started = performance.now();
    }, invitation);
    const advance = stage => page.waitForFunction(target => {
      const status = wasm_exports.advance(performance.now() - started);
      if (status >= 100) throw Error("Guest driver failed " + status);
      return status >= target;
    }, stage, {polling: 10, timeout: 12000});
    await advance(4);
    const cdp = await page.context().newCDPSession(page);
    await cdp.send("Page.setWebLifecycleState", {state: "frozen"});
    await new Promise(resolve => setTimeout(resolve, 15000));
    await cdp.send("Page.setWebLifecycleState", {state: "active"});
    await advance(6);
    console.log("PASS Chromium guest, 15s suspension, authenticated recovery and replay");
  } finally {
    server.close();
    await browser.close();
  }
})().catch(e => { console.error(e); process.exitCode = 1; });
