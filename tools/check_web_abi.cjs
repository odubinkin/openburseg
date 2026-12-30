// Check the built data-free client without starting a window or loading game data.
const assert = require("node:assert/strict");
const fs = require("node:fs");
function load(file) {
    const module = new WebAssembly.Module(fs.readFileSync(file));
    const imports = WebAssembly.Module.imports(module);
    const env = Object.fromEntries(imports.map(({name}) => [name, () => {
        throw new Error("unexpected call to " + name);
    }]));
    const client = new WebAssembly.Instance(module, {env}).exports;
    for (const name of ["openburseg_pack", "openburseg_network", "dune2_web_audio"]) {
        assert.equal(client[name + "_crate_version"](), 1);
    }
    for (const frames of [0, 1, 1024, 1025, 0xffffffff]) {
        assert.equal(client.dune2_web_audio_render(frames), 0);
    }
    const sorted = entries => entries.map(item => JSON.stringify(item)).sort();
    return [sorted(imports), sorted(WebAssembly.Module.exports(module))];
}
const [reference, candidate] = process.argv.slice(2);
assert.deepEqual(load(candidate), load(reference));
console.log("Browser symbol sets, three version probes and missing stream checks passed");
