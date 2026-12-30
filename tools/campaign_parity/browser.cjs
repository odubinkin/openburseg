// Compare both builds in one isolated, offline Chromium document.
const { chromium } = require("../../target/web-smoke/node_modules/playwright");
const fs = require("node:fs");

(async () => {
  const browser = await chromium.launch({headless: true});
  try {
    const page = await browser.newPage();
    await page.route("**/*", route => route.abort());
    for (const path of process.argv.slice(2,4)) {
      await page.evaluate(async bytes => {
        const {instance} = await WebAssembly.instantiate(Uint8Array.fromBase64(bytes));
        (globalThis.games ??= []).push(instance.exports);
      }, fs.readFileSync(path,"base64"));
    }
    if (process.env.CHECK_ORDERS === "1") {
      await page.evaluate(() => games[1].check_orders());
      console.log("Chromium order vectors passed");
    }
    for (const pack of [null, ...process.argv.slice(4)]) {
      const compared = await page.evaluate(bytes => {
        for (const game of games) {
          if (bytes) {
            const data = Uint8Array.fromBase64(bytes);
            const address = game.buffer(data.length);
            new Uint8Array(game.memory.buffer, address, data.length).set(data);
          }
          game.load(Boolean(bytes));
        }
        let count=0;
        for(let mission=bytes ? 1 : 0; mission <= (bytes ? 27 : 0); mission++) {
          for(let tick=1; tick <= (bytes ? 8 : 120); tick++) {
            const [a,b]=games.map(game=>{
              const n=game.step(mission,tick);
              return new Uint8Array(game.memory.buffer,game.buffer(0),n);
            });
            for(let i=0;i<Math.max(a.length,b.length);i++) {
              if(a[i]!==b[i]) throw Error(JSON.stringify({mission,tick,i,expected:a[i],actual:b[i]}));
            }
            count++;
          }
        }
        return count;
      }, pack && fs.readFileSync(pack,"base64"));
      console.log("Chromium identical ticks",compared);
    }
  } finally {
    await browser.close();
  }
})().catch(error => {console.error(error); process.exitCode=1;});
