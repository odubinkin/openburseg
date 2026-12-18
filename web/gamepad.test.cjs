const assert = require("node:assert/strict");
const fs = require("node:fs");
const vm = require("node:vm");
const test = require("node:test");

function reader(getGamepads, hidden = false) {
    const imports = { env: {} };
    vm.runInNewContext(fs.readFileSync(__dirname + "/gamepad.js", "utf8"), {
        navigator: { getGamepads },
        document: { hidden },
        miniquad_add_plugin: plugin => plugin.register_plugin(imports),
    });
    return imports.env.openburseg_gamepad;
}

test("standard layout maps each button including bumpers", () => {
    const pad = { connected: true, mapping: "standard", buttons: [], axes: [0.3, -0.3] };
    const read = reader(() => [null, pad]);
    for (const [index, mask] of [[0,64], [1,16], [2,65536], [3,256], [6,32], [7,128], [12,1], [13,2],
                                [14,4], [15,8], [4,16384], [5,32768], [8,1 << 17], [10,1 << 18], [11,1 << 19], [16,1 << 20]]) {
        pad.buttons[index] = { pressed: true };
        assert.equal(read(), mask);
        pad.buttons[index].pressed = false;
    }
    pad.axes = [-0.8, 0.6];
    assert.equal(read(), 6);
    pad.axes = [0.7, -0.9];
    assert.equal(read(), 9);
    pad.connected = false;
    assert.equal(read(), 0);
});

test("unavailable, hidden and unmapped controllers stay neutral", () => {
    const pad = { connected: true, mapping: "", buttons: [], axes: [1, 1] };
    assert.equal(reader(() => [pad])(), 0);
    pad.mapping = "standard";
    assert.equal(reader(() => [pad], true)(), 0);
    assert.equal(reader(undefined)(), 0);
    assert.equal(reader(() => { throw Error("blocked"); })(), 0);
});

test("right stick, Start and analog triggers use independent controls", () => {
    const pad = { connected: true, mapping: "standard", buttons: [], axes: [0, 0, 0.8, -0.9] };
    const read = reader(() => [pad]);
    assert.equal(read(), 9 << 10);
    pad.axes = [0, 0, -0.7, 0.6];
    pad.buttons[9] = { pressed: true };
    assert.equal(read(), (6 << 10) | 512);
    pad.axes = [];
    pad.buttons = [];
    pad.buttons[6] = { pressed: false, value: 0.55 };
    assert.equal(read(), 32);
    pad.buttons[6].value = 0.1;
    pad.buttons[7] = { pressed: false, value: 0.6 };
    assert.equal(read(), 128);
});
