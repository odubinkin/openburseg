// Consume a short queue of transferred stereo blocks on the audio thread.
class OpenBursegPcm extends AudioWorkletProcessor {
    constructor({ processorOptions }) {
        super();
        this.capacity = processorOptions.capacity;
        this.generation = 0;
        this.blocks = [];
        this.offset = 0;
        this.port.onmessage = ({ data }) => {
            if (data.reset) {
                this.generation = data.generation;
                this.blocks.length = 0;
                this.offset = 0;
            } else if (data.generation === this.generation && this.blocks.length < this.capacity) {
                this.blocks.push(data.samples);
            }
        };
    }

    process(_inputs, [output]) {
        const [left, right] = output;
        left.fill(0);
        right.fill(0);
        let written = 0;
        let consumed = 0;
        while (written < left.length && this.blocks.length !== 0) {
            const block = this.blocks[0];
            const count = Math.min(left.length - written, block.length / 2 - this.offset);
            for (let frame = 0; frame < count; frame += 1) {
                const index = 2 * (this.offset + frame);
                left[written + frame] = block[index];
                right[written + frame] = block[index + 1];
            }
            written += count;
            this.offset += count;
            if (this.offset * 2 === block.length) {
                this.offset = 0;
                this.blocks.shift();
                consumed += 1;
            }
        }
        if (consumed !== 0) {
            this.port.postMessage({ generation: this.generation, consumed });
        }
        return true;
    }
}

registerProcessor("openburseg-pcm", OpenBursegPcm);
