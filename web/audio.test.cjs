// Offline tests use generated stereo samples and a stub WASM renderer.
const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { test } = require("node:test");
const vm = require("node:vm");

const script = name => readFileSync(require.resolve("./" + name), "utf8");

function processor() {
    let Worklet;
    const messages = [];
    vm.runInNewContext(script("audio-worklet.js"), {
        AudioWorkletProcessor: class {
            port = { postMessage: message => messages.push(message) };
        },
        registerProcessor: (name, type) => {
            assert.equal(name, "openburseg-pcm");
            Worklet = type;
        },
    });
    const node = new Worklet({ processorOptions: { capacity: 3 } });
    return {
        send: data => node.port.onmessage({ data }),
        read(frames) {
            const output = [new Float32Array(frames), new Float32Array(frames)];
            assert.equal(node.process([], [output]), true);
            return output.map(channel => Array.from(channel));
        },
        messages,
    };
}

test("worklet splits and combines blocks in order, then emits underrun silence", () => {
    const device = processor();
    device.send({ generation: 0, samples: Float32Array.of(1, -1, 2, -2) });
    device.send({ generation: 0, samples: Float32Array.of(3, -3, 4, -4) });
    assert.deepEqual(device.read(1), [[1], [-1]]);
    assert.equal(device.messages.length, 0);
    assert.deepEqual(device.read(4), [[2, 3, 4, 0], [-2, -3, -4, 0]]);
    assert.equal(device.messages[0].consumed, 2);
    assert.deepEqual(device.read(2), [[0, 0], [0, 0]]);
});

test("reset discards partially played and queued samples from the previous generation", () => {
    const device = processor();
    device.send({ generation: 0, samples: Float32Array.of(1, -1, 2, -2) });
    assert.deepEqual(device.read(1), [[1], [-1]]);
    device.send({ reset: true, generation: 1 });
    device.send({ generation: 0, samples: Float32Array.of(3, -3) });
    device.send({ generation: 1, samples: Float32Array.of(4, -4) });
    assert.deepEqual(device.read(2), [[4, 0], [-4, 0]]);
    assert.equal(device.messages[0].generation, 1);
});

test("bridge bounds prefill, replaces old banks and ignores stale acknowledgements", async () => {
    const imports = { env: {} };
    const nodes = [];
    const memory = new WebAssembly.Memory({initial: 1});
    let renders = 0;
    let finishModule;
    class Context {
        sampleRate = 48000;
        state = "running";
        audioWorklet = { addModule: () => new Promise(resolve => { finishModule = resolve; }) };
        addEventListener() {}
        createScriptProcessor() { throw new Error("unexpected legacy backend"); }
    }
    class Node {
        constructor() {
            this.messages = [];
            this.port = {
                postMessage: data => this.messages.push(data),
                close: () => { this.portClosed = true; },
            };
            nodes.push(this);
        }
        connect() {}
        disconnect() { this.disconnected = true; }
    }
    vm.runInNewContext(script("audio.js"), {
        AudioContext: Context,
        AudioWorkletNode: Node,
        console,
        document: { baseURI: "http://localhost/game/" },
        Float32Array,
        miniquad_add_plugin: plugin => plugin.register_plugin(imports),
        performance,
        queueMicrotask,
        URL,
        wasm_exports: {
            memory,
            dune2_web_audio_render(frames) {
                assert.equal(frames, 512);
                renders += 1;
                if (renders === 2) memory.grow(1);
                const samples = new Float32Array(memory.buffer, 4, frames * 2);
                for (let i = 0; i < frames; i++) {
                    samples[2 * i] = renders + i;
                    samples[2 * i + 1] = -renders - i;
                }
                return 4;
            },
        },
        window: { addEventListener() {} },
    });

    // A bank can be replaced while addModule is still pending.
    const bridge = imports.env;
    assert.equal(bridge.dune2_web_audio_open(48000, 1024), 1);
    assert.equal(bridge.dune2_web_audio_ready(), 1);
    bridge.dune2_web_audio_close();
    assert.equal(bridge.dune2_web_audio_open(48000, 1024), 1);
    finishModule();
    await new Promise(setImmediate);
    assert.equal(nodes.length, 1);
    const first = nodes[0];
    assert.equal(renders, 3);
    for (const [i, message] of first.messages.entries()) {
        assert.equal(message.samples[1022], i + 512);
        assert.equal(message.samples[1023], -i - 512);
    }
    assert.deepEqual(first.messages.map(message => message.samples[0]), [1, 2, 3]);
    first.port.onmessage({ data: { generation: 0, consumed: 1 } });
    assert.equal(renders, 4);

    bridge.dune2_web_audio_reset();
    await new Promise(setImmediate);
    assert.equal(first.messages[4].reset, true);
    assert.equal(renders, 7);
    first.port.onmessage({ data: { generation: 0, consumed: 3 } });
    assert.equal(renders, 7);
    first.port.onmessage({ data: { generation: 1, consumed: 2 } });
    assert.equal(renders, 9);

    bridge.dune2_web_audio_close();
    assert.equal(first.disconnected, true);
    assert.equal(first.portClosed, true);
    assert.equal(first.port.onmessage, null);
    assert.equal(bridge.dune2_web_audio_open(48000, 1024), 1);
    await new Promise(setImmediate);
    assert.equal(nodes.length, 2);
    assert.equal(renders, 12);
});

for (const gesture of ["pointerdown", "keydown", "click"]) {
    test("suspended startup waits for running audio after " + gesture, () => {
        const imports = { env: {} };
        const listeners = {};
        let now = 0;
        let attempts = 0;
        let context;
        class Context {
            constructor() { context = this; }
            sampleRate = 48000;
            state = "suspended";
            addEventListener() {}
            createScriptProcessor() { return { connect() {} }; }
            resume() {
                attempts++;
                return new Promise(() => {});
            }
        }
        const dialog = {
            open: false,
            showModal() { this.open = true; },
            close() { this.open = false; },
            addEventListener(type, listener) { listeners[type] = listener; },
            querySelector() { return this; },
        };
        vm.runInNewContext(script("audio.js"), {
            AudioContext: Context, URL, console,
            performance: { now: () => now },
            document: { baseURI: "http://localhost/", getElementById: () => dialog },
            window: { addEventListener: dialog.addEventListener },
            miniquad_add_plugin: plugin => plugin.register_plugin(imports),
        });
        const bridge = imports.env;
        assert.equal(bridge.dune2_web_audio_open(48000, 1024), 1);
        assert.equal(attempts, 1);
        assert.equal(bridge.dune2_web_audio_ready(), 0);
        assert.equal(dialog.open, false);
        now = 500;
        assert.equal(bridge.dune2_web_audio_ready(), 0);
        assert.equal(dialog.open, true);
        let consumed = false;
        listeners[gesture]({
            type: gesture, key: "Enter", preventDefault() {},
            stopImmediatePropagation() { consumed = true; },
        });
        assert.equal(consumed, gesture === "keydown");
        assert.equal(attempts, 2);
        assert.equal(bridge.dune2_web_audio_ready(), 0);
        context.state = "running";
        assert.equal(bridge.dune2_web_audio_ready(), 1);
        assert.equal(dialog.open, false);
        context.state = "suspended";
        assert.equal(bridge.dune2_web_audio_ready(), 1, "later bank switches must not block");
    });
}
