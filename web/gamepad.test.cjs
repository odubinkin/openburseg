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

test("standard layout maps each button and ignores bumpers", () => {
    const pad = { connected: true, mapping: "standard", buttons: [], axes: [0.3, -0.3] };
    const read = reader(() => [null, pad]);
    for (const [index, mask] of [[0,64], [1,16], [3,256], [6,32], [7,128], [12,1], [13,2],
                                [14,4], [15,8], [4,0], [5,0]]) {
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
