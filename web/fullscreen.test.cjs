const assert = require("node:assert/strict");
const test = require("node:test");
const env = {};
global.document = { addEventListener() {}, getElementById: () => ({ addEventListener() {} }) };
global.miniquad_add_plugin = plugin => plugin.register_plugin({env});
require("./pack-picker.js");

test("window mode follows browser permission and actual transitions", async t => {
    assert.equal(env.obs_window_mode(), -1);
    let options;
    document.documentElement = {
        requestFullscreen(value) { options = value; },
    };
    document.exitFullscreen = () => { document.fullscreenElement = null; };
    document.fullscreenEnabled = false;
    assert.equal(env.obs_window_mode(), -1);
    document.fullscreenEnabled = true;
    await env.obs_set_fullscreen(1);
    assert.deepEqual(options, {navigationUI: "hide"});
    assert.equal(env.obs_window_mode(), 0); // Still pending.
    document.fullscreenElement = document.documentElement;
    assert.equal(env.obs_window_mode(), 1);
    document.fullscreenElement = null; // Browser handled Escape.
    assert.equal(env.obs_window_mode(), 0);
    document.fullscreenElement = document.documentElement;
    await env.obs_set_fullscreen(0);
    assert.equal(env.obs_window_mode(), 0);

    const warn = t.mock.method(console, "warn", () => {});
    document.documentElement.requestFullscreen = async () => { throw new Error("Denied"); };
    await env.obs_set_fullscreen(1);
    assert.equal(warn.mock.callCount(), 1);
    assert.equal(env.obs_window_mode(), 0);
});
