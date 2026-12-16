// Run only the synthetic WASM example. All requests are intercepted locally.
const path = require("node:path");
const root = path.resolve(__dirname, "..");
process.env.PLAYWRIGHT_BROWSERS_PATH = path.join(root, "target/web-smoke/browsers");
const { chromium } = require(path.join(root, "target/web-smoke/node_modules/playwright"));
const loader = process.argv[2];
if (!loader) throw Error("Supply mq_js_bundle.js from tools/build_web.py");
const wasm = path.join(root, "target/cargo/wasm32-unknown-unknown/release/examples/render_audit.wasm");

(async () => {
  const browser = await chromium.launch({headless: true, args: ["--enable-unsafe-swiftshader"]});
  try {
    console.log("Chromium", browser.version());
    const page = await browser.newPage({viewport: {width: 960, height: 672}});
    const origin = "https://audit.invalid";
    await page.route("**/*", route => {
      switch (route.request().url()) {
        case origin + "/":
          return route.fulfill({contentType: "text/html", body:
            '<style>body{margin:0}</style><canvas id="glcanvas" width="960" height="672"></canvas>' +
            '<script src="/loader.js"></script><script>load("audit.wasm")</script>'});
        case origin + "/loader.js":
          return route.fulfill({path: loader, contentType: "application/javascript"});
        case origin + "/audit.wasm":
          return route.fulfill({path: wasm, contentType: "application/wasm"});
        default:
          return route.abort();
      }
    });
    const done = new Promise((resolve, reject) => {
      page.on("pageerror", reject);
      page.on("console", msg => {
        console.log(msg.text());
        if (msg.text().includes("audit complete")) resolve();
        if (msg.type() === "error") reject(Error(msg.text()));
      });
      setTimeout(() => reject(Error("No audit completion")), 120000).unref();
    });
    await Promise.all([page.goto(origin), done]);
    console.log("WebGL", await page.evaluate(() => {
      const canvas = document.getElementById("glcanvas");
      const context = canvas.getContext("webgl") || canvas.getContext("webgl2");
      const details = context.getExtension("WEBGL_debug_renderer_info");
      return {
        renderer: context.getParameter(details ? details.UNMASKED_RENDERER_WEBGL : context.RENDERER),
        textureLimit: context.getParameter(context.MAX_TEXTURE_SIZE),
        drawable: [canvas.width, canvas.height],
      };
    }));
  } finally {
    await browser.close();
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
