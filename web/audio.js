(function () {
    "use strict";
    const workletUrl = new URL("audio-worklet.js", document.currentScript?.src || document.baseURI);
    const workletFrames = 512;
    const capacity = 3;
    let context = null;
    let workletReady = null;
    let stream = null;
    let started = false;
    let prompt = null;
    let promptAfter = 0;

    function resume(event) {
        if (prompt && event?.type === "keydown") {
            if (event.repeat || event.key === "Tab") return;
            event.stopImmediatePropagation();
            event.preventDefault();
        }
        if (context?.state === "suspended" || context?.state === "interrupted") {
            // Autoplay may require another user activation.
            context.resume().catch(() => {});
        }
    }

    window.addEventListener("keydown", resume, { capture: true });
    window.addEventListener("pointerdown", resume, { capture: true });

    // Poll from the startup future. A blocked resume() can stay pending indefinitely.
    function ready() {
        if (started) return 1;
        if (context.state !== "running") {
            if (!prompt && performance.now() >= promptAfter) {
                prompt = document.getElementById("audio-start");
                prompt.addEventListener("cancel", event => event.preventDefault());
                prompt.querySelector("button").addEventListener("click", resume);
                prompt.showModal();
            }
            return 0;
        }
        started = true;
        if (prompt) {
            prompt.close();
            prompt = null;
        }
        return 1;
    }

    function render(frames) {
        if (!Number.isInteger(frames) || frames <= 0 || frames > 1024) return null;
        const pointer = wasm_exports.dune2_web_audio_render(frames) >>> 0;
        if (!pointer || pointer % 4) return null;
        // Rendering may grow WASM memory. Borrow only the current buffer.
        const buffer = wasm_exports.memory.buffer;
        if (pointer + frames * 8 > buffer.byteLength) return null;
        return new Float32Array(buffer, pointer, frames * 2);
    }

    function fill(active) {
        if (active !== stream || !active.node?.port || context.state !== "running") {
            return;
        }
        while (active.inFlight < capacity) {
            const view = render(workletFrames);
            if (!view) {
                return;
            }
            // Transfer a copy before making another call that may grow
            // WASM memory or overwrite its reusable output buffer.
            const samples = view.slice();
            active.node.port.postMessage({ generation: active.generation, samples }, [samples.buffer]);
            active.inFlight += 1;
        }
    }

    function disconnect(active) {
        const node = active.node;
        active.node = null;
        if (node?.port) {
            node.port.onmessage = null;
            node.port.close();
            node.onprocessorerror = null;
        } else if (node) {
            node.onaudioprocess = null;
        }
        node?.disconnect();
    }

    function close() {
        if (stream) {
            const ended = stream;
            stream = null;
            disconnect(ended);
        }
    }

    function reset() {
        const active = stream;
        if (!active?.node?.port) {
            return;
        }
        active.generation += 1;
        active.inFlight = 0;
        active.node.port.postMessage({ reset: true, generation: active.generation });
        // Rust's reset import returns before the next render call.
        queueMicrotask(() => fill(active));
    }

    function connectFallback(active) {
        const node = context.createScriptProcessor(active.fallbackFrames, 0, 2);
        active.node = node;
        node.onaudioprocess = ({ outputBuffer }) => {
            if (active !== stream || node !== active.node) {
                return;
            }
            const count = outputBuffer.length;
            const samples = render(count);
            if (!samples) {
                return;
            }
            const left = outputBuffer.getChannelData(0);
            const right = outputBuffer.getChannelData(1);
            for (let frame = 0; frame < count; frame += 1) {
                left[frame] = samples[frame * 2];
                right[frame] = samples[frame * 2 + 1];
            }
        };
        node.connect(context.destination);
    }

    function connectWorklet(active) {
        const node = new AudioWorkletNode(context, "openburseg-pcm", {
            numberOfInputs: 0,
            numberOfOutputs: 1,
            outputChannelCount: [2],
            processorOptions: { capacity },
        });
        active.node = node;
        node.port.onmessage = ({ data }) => {
            if (active === stream && node === active.node && data.generation === active.generation) {
                active.inFlight -= data.consumed;
                fill(active);
            }
        };
        node.onprocessorerror = () => {
            if (active === stream && node === active.node) {
                fallback(active);
            }
        };
        node.connect(context.destination);
        fill(active);
    }

    function fallback(active) {
        if (active !== stream) {
            return;
        }
        try {
            disconnect(active);
            connectFallback(active);
        } catch (error) {
            close();
            console.error("OpenBurseg Web Audio:", error);
        }
    }

    function open(rate, frames) {
        if (stream) {
            return 0;
        }
        try {
            if (!context) {
                context = new AudioContext({ sampleRate: rate });
                // Allow normal asynchronous startup to settle without flashing a dialog.
                promptAfter = performance.now() + 150;
                context.addEventListener("statechange", () => {
                    if (stream) {
                        fill(stream);
                    }
                });
                if (context.audioWorklet && typeof AudioWorkletNode === "function") {
                    workletReady = context.audioWorklet.addModule(workletUrl);
                }
            }
            if (context.sampleRate !== rate) {
                throw new Error(`audio sample rate ${context.sampleRate}, expected ${rate}`);
            }
            const active = { node: null, generation: 0, inFlight: 0, fallbackFrames: frames };
            stream = active;
            if (workletReady) {
                workletReady.then(() => {
                    if (active === stream) {
                        connectWorklet(active);
                    }
                }).catch(() => fallback(active));
            } else {
                connectFallback(active);
            }
            resume();
            return 1;
        } catch (error) {
            close();
            console.error("OpenBurseg Web Audio:", error);
            return 0;
        }
    }

    miniquad_add_plugin({
        name: "dune2_web_audio",
        version: 1,
        register_plugin(imports) {
            imports.env.dune2_web_audio_open = open;
            imports.env.dune2_web_audio_ready = ready;
            imports.env.dune2_web_audio_reset = reset;
            imports.env.dune2_web_audio_close = close;
        },
    });
})();
