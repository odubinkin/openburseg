// Exercise the WASM storage adapter without a browser or game resources.
const assert = require("node:assert/strict");
const storage = {};
global.document = { addEventListener() {}, getElementById: () => ({ addEventListener() {}, replaceChildren() {} }) };
global.localStorage = {
    getItem: key => storage[key],
    setItem(key, value) { storage[key] = value; this[key] = value; },
};
const memory = new WebAssembly.Memory({initial: 1});
global.wasm_exports = {memory};
const env = {};
global.miniquad_add_plugin = plugin => plugin.register_plugin({env});
require("./pack-picker.js");

const payload = Uint8Array.from({length: 10003}, (_, i) => i * 31);
const bytes = new Uint8Array(memory.buffer);
bytes.set(payload, 100);
assert.equal(env.obs_read(0, 0, 0), 0);
assert.equal(env.obs_write(123, 100, payload.length), 1);
assert.equal(env.obs_read(0, 0, 0), 8);
assert.equal(env.obs_read(0, 8, 8), 8);
assert.equal(new DataView(memory.buffer).getBigUint64(8, true), 123n);
assert.equal(env.obs_read(123, 0, 0), payload.length);
assert.equal(env.obs_read(123, 20000, 1), 0);
assert.equal(env.obs_read(123, 20000, payload.length), payload.length);
assert.deepEqual(bytes.slice(20000, 20000 + payload.length), payload);
localStorage.setItem = () => { throw new Error("quota"); };
assert.equal(env.obs_write(124, 100, 1), 0);

const canvas = {style: {}};
let clicked;
let reloaded = false;
document.getElementById = () => canvas;
document.createElement = () => ({
    addEventListener(event, callback) { if (event === "click") clicked = callback; },
    focus() {},
});
global.location = {reload() { reloaded = true; }};
env.obs_exit();
assert.equal(canvas.style.display, "none");
clicked();
assert.equal(reloaded, true);

// A second writer and a changed length must not replace a record or touch guards.
localStorage.setItem = (key, value) => { storage[key] = value; };
assert.equal(env.obs_write(123, 100, 2), 0);
assert.equal(env.obs_read(123, 0, 0), payload.length);
storage["openburseg.save.123"] = btoa("xyz");
memory.grow(1);
const grown = new Uint8Array(memory.buffer);
grown.fill(55, 65535, 65540);
assert.equal(env.obs_read(123, 65536, payload.length), 0);
assert.equal(env.obs_read(123, 65536, 3), 3);
assert.deepEqual([...grown.slice(65535, 65540)], [55, 120, 121, 122, 55]);
assert.equal(env.obs_write(124, 100, (8 << 20) + 1), 0);
