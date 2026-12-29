const test = require("node:test");
const assert = require("node:assert/strict");
const vm = require("node:vm");
const fs = require("node:fs");

test("pack transfers recheck lengths, refresh memory and protect both guards", async () => {
    const env = {}, handlers = {}, memory = new WebAssembly.Memory({initial: 1});
    const input = {dataset: {}, addEventListener(name, fn) { handlers[name] = fn; }};
    vm.runInNewContext(fs.readFileSync(__dirname + "/pack-picker.js", "utf8"), {
        Uint8Array, wasm_exports: {memory}, document: {getElementById: () => input},
        miniquad_add_plugin(plugin) { plugin.register_plugin({env}); },
    });
    env.openburseg_pack_prepare(32 << 20);
    const data = Uint8Array.of(9, 8, 7);
    for (const size of [0, (32 << 20) + 1, 2, 3]) {
        let reads = 0;
        input.files = [{size, arrayBuffer: async () => { reads++; return data.buffer; }}];
        await handlers.change();
        assert.equal(reads, Number(size === 2 || size === 3));
        assert.equal(env.openburseg_pack_pending_bytes(), size === 3 ? 3 : 0);
    }
    memory.grow(1);
    const bytes = new Uint8Array(memory.buffer);
    bytes.fill(55, 65535, 65540);
    for (const length of [0, 2, 4]) assert.equal(env.openburseg_pack_copy(65536, length), 0);
    assert.equal(env.openburseg_pack_copy(bytes.length - 2, 3), 0);
    assert.equal(env.openburseg_pack_copy(65536, 3), 1);
    assert.deepEqual([...bytes.slice(65535, 65540)], [55, 9, 8, 7, 55]);
    assert.equal(env.openburseg_pack_copy(65536, 3), 0);
});
