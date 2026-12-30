const test = require("node:test");
const assert = require("node:assert/strict");
const vm = require("node:vm");
const fs = require("node:fs");

function setup(serverPack) {
    const env = {}, handlers = {}, memory = new WebAssembly.Memory({initial: 1});
    const input = {addEventListener(name, fn) { handlers[name] = fn; }};
    const panel = {dataset: {serverPack}}, status = {dataset: {}}, controls = {};
    const elements = {"pack-picker": panel, "pack-status": status, "local-pack": input,
        "local-pack-controls": controls, glcanvas: {focus() {}}};
    vm.runInNewContext(fs.readFileSync(__dirname + "/pack-picker.js", "utf8"), {
        Uint8Array, wasm_exports: {memory}, document: {addEventListener: input.addEventListener, getElementById: id => elements[id]},
        miniquad_add_plugin(plugin) { plugin.register_plugin({env}); },
        AbortController, setTimeout, clearTimeout, fetch: async () => new Response(Uint8Array.of(1,2,3)),
    });
    env.openburseg_pack_prepare(32 << 20);
    return {env, handlers, memory, input, panel, controls, status};
}

test("local ROM transfers recheck lengths, refresh memory and protect both guards", async () => {
    const {env, handlers, memory, input, status} = setup();
    const length = 1 << 20;
    let reads = 0;
    for (const size of [0, length - 1, length + 1, length]) {
        input.files = [{size, arrayBuffer: async () => { reads++; return new ArrayBuffer(3); }}];
        await handlers.change();
        assert.equal(reads, Number(size === length));
        assert.equal(env.openburseg_pack_pending_bytes(), 0);
    }
    input.files = [{size: length, arrayBuffer: async () => new Uint8Array(length).fill(9).buffer}];
    await handlers.change();
    assert.equal(env.openburseg_pack_pending_bytes(), -length);
    memory.grow(17);
    const bytes = new Uint8Array(memory.buffer);
    bytes.fill(55);
    for (const n of [0, length - 1, length + 1]) assert.equal(env.openburseg_pack_copy(65536, n), 0);
    assert.equal(env.openburseg_pack_copy(bytes.length - 2, length), 0);
    assert.equal(env.openburseg_pack_copy(65536, length), 1);
    assert.deepEqual([bytes[65535], bytes[65536], bytes[65536 + length]], [55, 9, 55]);
    assert.equal(env.openburseg_pack_copy(65536, length), 0);
    env.openburseg_pack_complete(0);
    assert.match(status.textContent, /Unsupported ROM/);
    assert.equal(input.disabled, false);
});

test("hosted packs bypass ROM selection until rejected by the decoder", async () => {
    for (const accepted of [0, 1]) {
        const {env, panel, controls} = setup("/assets.pack");
        await new Promise(resolve => setImmediate(resolve));
        assert.equal(controls.hidden, true);
        assert.equal(env.openburseg_pack_pending_bytes(), 3);
        assert.equal(env.openburseg_pack_copy(0, 3), 1);
        env.openburseg_pack_complete(accepted);
        assert.equal(!!panel.hidden, !!accepted);
        assert.equal(controls.hidden, !!accepted);
    }
});

test("drops use the picker limits and cannot replace an in-flight ROM", async () => {
    const {handlers, env, status} = setup();
    let reads = 0;
    const rom = {size: 1 << 20, async arrayBuffer() { reads++; return new ArrayBuffer(this.size); }};
    function drop(...files) {
        let stopped = false, prevented = false;
        const result = handlers.drop({
            type: "drop", dataTransfer: {files, types: ["Files"]},
            preventDefault() { prevented = true; },
            stopImmediatePropagation() { stopped = true; },
        });
        assert.ok(stopped && prevented);
        return result;
    }
    await drop(rom, rom);
    assert.match(status.textContent, /one ROM/);
    await drop({...rom, size: rom.size + 1});
    assert.match(status.textContent, /Unsupported ROM/);
    assert.equal(reads, 0);
    await Promise.all([drop(rom), drop(rom)]);
    assert.equal(reads, 1);
    assert.equal(env.openburseg_pack_pending_bytes(), -rom.size);
});
