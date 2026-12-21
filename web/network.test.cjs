const test = require("node:test");
const assert = require("node:assert/strict");
const vm = require("node:vm");
const fs = require("node:fs");

test("browser isolation, byte order, replacement and pressure", () => {
    const env = {};
    const memory = new Uint8Array(131072);
    const sockets = [];
    class Socket {
        constructor() { sockets.push(this); this.readyState = 1; this.bufferedAmount = 0; }
        send(bytes) { this.data = bytes; }
        close() { this.readyState = 3; }
    }
    vm.runInNewContext(fs.readFileSync(__dirname + "/network.js", "utf8"), {
        WebSocket: Socket, Uint8Array, ArrayBuffer, URL, TextDecoder,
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
    sockets[1].bufferedAmount = 1 << 20;
    assert.equal(env.obs_ws_send(0, packet.length),0);
    sockets[1].onmessage({data:new ArrayBuffer(65537)});
    assert.equal(env.obs_ws_status(),3);
});
