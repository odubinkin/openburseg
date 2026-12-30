const test = require("node:test");
const assert = require("node:assert/strict");
const vm = require("node:vm");
const fs = require("node:fs");

test("browser isolation, byte order, replacement and pressure", () => {
    const env = {};
    const memory = new Uint8Array(131072);
    const sockets = [], timers = [];
    class Socket {
        constructor() { sockets.push(this); this.readyState = 1; this.bufferedAmount = 0; }
        send(bytes) { this.data = bytes; }
        close() { this.readyState = 3; }
    }
    vm.runInNewContext(fs.readFileSync(__dirname + "/network.js", "utf8"), {
        WebSocket: Socket, setTimeout: fn => timers.push(fn), Uint8Array, ArrayBuffer, URL, TextDecoder,
        wasm_exports: {memory}, document: {addEventListener() {}},
        miniquad_add_plugin(plugin) { plugin.register_plugin({env}); },
    });
    function open(url) {
        memory.set(new TextEncoder().encode(url));
        return env.obs_ws_open(0, url.length);
    }
    assert.equal(open("ws://external.invalid"), 0);
    assert.equal(open("wss://relay.invalid"), 1);
    const packet = Uint8Array.of(1,0,3,0,0,0,0,0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,1);
    memory.set(packet);
    assert.equal(env.obs_ws_send(0, packet.length), 1);
    memory.fill(0);
    assert.deepEqual(sockets[0].data, packet);
    assert.equal(open("wss://relay.invalid"), 2);
    env.obs_ws_close(1);
    assert.equal(env.obs_ws_status(), 1);
    sockets[0].onmessage({data:packet.buffer});
    assert.equal(env.obs_ws_read(0, 128), 0);
    sockets[1].onmessage({data:packet.buffer});
    assert.equal(env.obs_ws_read(10, 128), packet.length);
    assert.deepEqual(memory.slice(10,10+packet.length),packet);
    memory.fill(77);
    for (const [ptr, size] of [[10, packet.length - 1], [memory.length - 1, packet.length]]) {
        sockets[1].onmessage({data: packet.buffer});
        assert.equal(env.obs_ws_read(ptr, size), -1);
        assert.equal(env.obs_ws_read(10, 128), 0);
    }
    assert.ok(memory.every(byte => byte === 77));
    sockets[1].onmessage({data: packet.buffer});
    assert.equal(env.obs_ws_read(10, packet.length), packet.length);
    assert.equal(memory[9], 77);
    assert.equal(memory[10 + packet.length], 77);
    sockets[1].send = () => { throw new Error("closed"); };
    assert.equal(env.obs_ws_send(10, packet.length), 0);
    sockets[1].bufferedAmount = 1 << 20;
    assert.equal(env.obs_ws_send(0, packet.length),0);
    sockets[1].onmessage({data:new ArrayBuffer(65537)});
    assert.equal(env.obs_ws_status(),3);
    assert.equal(open("wss://relay.invalid"), 3);
    sockets[2].close();
    sockets[2].onclose();
    assert.equal(env.obs_ws_status(), 0);
    timers.shift()();
    sockets[3].onopen();
    sockets[3].close();
    sockets[3].onclose();
    assert.equal(timers.length, 0);
    assert.equal(env.obs_ws_status(), 3);
});

test("replay picker rejects oversized files and stale completions", async () => {
    const env = {}, memory = new Uint8Array(64);
    let picker;
    vm.runInNewContext(fs.readFileSync(__dirname + "/network.js", "utf8"), {
        Uint8Array, wasm_exports: {memory},
        document: {addEventListener() {}, createElement() { return picker = {click() {}}; }},
        miniquad_add_plugin(plugin) { plugin.register_plugin({env}); },
    });
    env.obs_pick_replay();
    picker.files = [{size: (256 << 20) + 1}];
    await picker.onchange();
    assert.equal(env.obs_replay_size(), -2);
    env.obs_pick_replay();
    const data = Uint8Array.of(7, 9, 12);
    picker.files = [{size: 3, arrayBuffer: async () => data.buffer}];
    picker.oncancel();
    assert.equal(env.obs_replay_size(), -1);
    env.obs_pick_replay();
    picker.files = [{size: 4, arrayBuffer: async () => data.buffer}];
    await picker.onchange();
    assert.equal(env.obs_replay_size(), -2);
    env.obs_pick_replay();
    picker.files = [{size: 3, arrayBuffer: async () => data.buffer}];
    const stale = picker.onchange();
    env.obs_pick_replay();
    await stale;
    assert.equal(env.obs_replay_size(), 0);
    picker.files = [{size: 3, arrayBuffer: async () => data.buffer}];
    await picker.onchange();
    assert.equal(env.obs_replay_size(), 3);
    memory.fill(55);
    assert.equal(env.obs_read_replay(62, 3), 0);
    assert.equal(env.obs_read_replay(8, 2), 0);
    assert.equal(env.obs_read_replay(8, 3), 1);
    assert.deepEqual(memory.slice(8, 11), data);
    assert.equal(memory[7], 55);
    assert.equal(memory[11], 55);
    assert.equal(env.obs_read_replay(8, 3), 0);
});

test("replay download owns its bytes before navigation", async () => {
    let blob, clicked;
    const env = {}, memory = new WebAssembly.Memory({initial: 1});
    vm.runInNewContext(fs.readFileSync(__dirname + "/network.js", "utf8"), {
        Uint8Array, Blob, wasm_exports: {memory}, setTimeout() {},
        URL: {createObjectURL(value) { blob = value; return "blob:local"; }},
        document: {addEventListener() {}, createElement() { return {click() { clicked = this.download; }}; }},
        miniquad_add_plugin(plugin) { plugin.register_plugin({env}); },
    });
    new Uint8Array(memory.buffer).set([1, 2, 3], 8);
    env.obs_replay(8, 3);
    new Uint8Array(memory.buffer).fill(0);
    memory.grow(1);
    assert.equal(clicked, "openburseg.obsr");
    assert.deepEqual([...new Uint8Array(await blob.arrayBuffer())], [1, 2, 3]);
});

test("saved replay headers and selected recording survive a new browser session", async () => {
    const stores = {headers: new Map(), files: new Map()};
    const indexedDB = {
        open() {
            const req = {result: {
                close() {},
                transaction() {
                    const tx = {objectStore(name) {
                        const store = stores[name];
                        return {
                            add(value, key) { store.set(key, value); },
                            delete(key) { store.delete(key); },
                            get(key) { return {result: store.get(key)}; },
                            getAll() { return {result: [...store.values()]}; }
                        };
                    }};
                    setImmediate(() => tx.oncomplete());
                    return tx;
                }
            }};
            queueMicrotask(() => req.onsuccess());
            return req;
        }
    };
    const memory = new Uint8Array(1024);
    function session() {
        const env = {};
        vm.runInNewContext(fs.readFileSync(__dirname + "/network.js", "utf8"), {
            Uint8Array, Blob, indexedDB, wasm_exports: {memory}, setTimeout() {},
            URL: {createObjectURL() { return "blob:local"; }},
            document: {addEventListener() {}, createElement() { return {click() {}}; }},
            miniquad_add_plugin(plugin) { plugin.register_plugin({env}); }
        });
        return env;
    }
    const flush = async () => {
        await new Promise(resolve => setImmediate(resolve));
        await new Promise(resolve => setImmediate(resolve));
    };
    const original = Uint8Array.from({length: 512}, (_, i) => i % 251);
    memory.set(original);
    session().obs_replay(0, original.length);
    memory.fill(0);
    await flush();
    const env = session();
    env.obs_library_list();
    await flush();
    assert.equal(env.obs_library_count(), 1);
    const stamp = env.obs_library_row(0, 0);
    assert.deepEqual(memory.slice(0, 128), original.slice(0, 128));
    assert.equal(memory[128], 0);
    env.obs_library_open(stamp);
    await flush();
    assert.equal(env.obs_replay_size(), original.length);
    assert.equal(env.obs_read_replay(0, original.length), 1);
    assert.deepEqual(memory.slice(0, original.length), original);

    // Download two windows, growing no WASM buffers between IndexedDB writes.
    const guest = session();
    guest.obs_archive_reset();
    for (const offset of [0, 256]) {
        memory.set(original.subarray(offset, offset + 256));
        const write = () => guest.obs_archive_window(offset, 0, 256, Number(offset === 256));
        assert.equal(write(), 0);
        memory.fill(0);
        assert.equal(write(), 0);
        await flush();
        await flush();
        assert.equal(write(), 1);
    }
    assert.equal(stores.files.size, 1);
    guest.obs_archive_open();
    await flush();
    assert.equal(guest.obs_read_replay(0, original.length), 1);
    assert.deepEqual(memory.slice(0, original.length), original);
    guest.obs_archive_save();
    await flush();
    const last = [...stores.files.keys()].at(-1);
    const reopened = session();
    reopened.obs_library_open(last);
    await flush();
    await flush();
    assert.equal(reopened.obs_read_replay(0, original.length), 1);
    assert.deepEqual(memory.slice(0, original.length), original);
});
