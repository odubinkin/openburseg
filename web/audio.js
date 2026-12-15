(function () {
    "use strict";
    let context = null;
    let stream = null;

    function resume() {
        if (context && context.state === "suspended") {
            // Autoplay may require another user activation.
            context.resume().catch(() => {});
        }
    }

    window.addEventListener("keydown", resume, { capture: true });
    window.addEventListener("pointerdown", resume, { capture: true });

    function close() {
        if (stream) {
            const processor = stream;
            stream = null;
            processor.onaudioprocess = null;
            processor.disconnect();
        }
    }

    function open(rate, frames) {
        if (stream) {
            return 0;
        }
        try {
            if (!context) {
                context = new AudioContext({ sampleRate: rate });
            }
            if (context.sampleRate !== rate) {
                throw new Error(`audio sample rate ${context.sampleRate}, expected ${rate}`);
            }
            // The renderer lives in the main WASM instance. The Web Audio
            // callback on that thread copies into the device's planar buffer.
            const processor = context.createScriptProcessor(frames, 0, 2);
            processor.onaudioprocess = ({ outputBuffer }) => {
                if (processor !== stream) {
                    return;
                }
                const count = outputBuffer.length;
                const pointer = wasm_exports.dune2_web_audio_render(count);
                if (!pointer) {
                    return;
                }
                const interleaved = new Float32Array(wasm_exports.memory.buffer, pointer, count * 2);
                const left = outputBuffer.getChannelData(0);
                const right = outputBuffer.getChannelData(1);
                for (let frame = 0; frame < count; frame += 1) {
                    left[frame] = interleaved[2 * frame];
                    right[frame] = interleaved[2 * frame + 1];
                }
            };
            stream = processor;
            stream.connect(context.destination);
            if (navigator.userActivation?.hasBeenActive) {
                resume();
            }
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
            imports.env.dune2_web_audio_close = close;
        },
    });
})();
