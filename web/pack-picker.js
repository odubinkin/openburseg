(function () {
    "use strict";
    const panel = document.getElementById("pack-picker");
    const controls = document.getElementById("local-pack-controls");
    const input = document.getElementById("local-pack");
    const status = document.getElementById("pack-status");
    let limit = 0;
    let pending = null;

    function retry(message) {
        pending = null;
        status.textContent = message;
        controls.hidden = false;
        input.disabled = false;
    }

    async function loadServerPack(url) {
        controls.hidden = true;
        status.textContent = "Loading the server asset pack…";
        const controller = new AbortController();
        const timeout = setTimeout(() => controller.abort(), 10000);
        try {
            const response = await fetch(url, {
                mode: "same-origin",
                cache: "no-cache",
                signal: controller.signal,
            });
            if (!response.ok || !response.body) throw new Error("Asset pack unavailable");
            const reader = response.body.getReader();
            const chunks = [];
            let size = 0;
            while (true) {
                const {done, value} = await reader.read();
                if (done) break;
                size += value.byteLength;
                if (size > limit) throw new Error("Asset pack exceeds the size limit");
                chunks.push(value);
            }
            if (size === 0) throw new Error("Asset pack is empty");

            const bytes = new Uint8Array(size);
            let offset = 0;
            for (const chunk of chunks) {
                bytes.set(chunk, offset);
                offset += chunk.byteLength;
            }
            status.textContent = "Checking the server asset pack…";
            pending = bytes;
        } catch {
            retry("Choose a local asset pack to continue.");
        } finally {
            clearTimeout(timeout);
            controller.abort();
        }
    }

    input.addEventListener("cancel", () => {
        retry("Selection canceled. Choose a local asset pack to continue.");
    });
    input.addEventListener("change", async () => {
        const file = input.files[0];
        // Clear the selection so the same path can be retried.
        input.value = "";
        if (!file) {
            retry("Selection canceled. Choose a local asset pack to continue.");
            return;
        }
        if (file.size > limit) {
            retry("The selected file exceeds the asset pack size limit.");
            return;
        }
        if (file.size === 0) {
            retry("The selected asset pack is empty.");
            return;
        }
        input.disabled = true;
        status.textContent = "Checking the selected asset pack…";
        try {
            const data = await file.arrayBuffer();
            if (data.byteLength !== file.size || data.byteLength > limit) throw new Error();
            pending = new Uint8Array(data);
        } catch {
            retry("The selected file could not be read. Choose a local asset pack to retry.");
        }
    });

    miniquad_add_plugin({
        name: "openburseg_pack",
        version: 1,
        register_plugin(imports) {
            imports.env.obs_window_mode = () => {
                if (!document.fullscreenEnabled || !document.documentElement.requestFullscreen ||
                    !document.exitFullscreen) return -1;
                return document.fullscreenElement ? 1 : 0;
            };
            imports.env.obs_set_fullscreen = async enabled => {
                try {
                    if (enabled) {
                        await document.documentElement.requestFullscreen({navigationUI: "hide"});
                    } else {
                        await document.exitFullscreen();
                    }
                } catch (error) {
                    // Permission or user activation can expire before the menu tick.
                    console.warn("Fullscreen request failed", error);
                }
            };
            imports.env.obs_exit = () => {
                document.getElementById("glcanvas").style.display = "none";
                const restart = document.createElement("button");
                restart.textContent = "Play again";
                restart.addEventListener("click", () => location.reload());
                status.textContent = "Game closed.";
                panel.replaceChildren(status, restart);
                panel.hidden = false;
                restart.focus();
            };
            const prefix = "openburseg.save.";
            const saveLimit = 8 * 1024 * 1024; // openburseg::save::MAX_BYTES
            imports.env.obs_now = () => Date.now();
            imports.env.obs_local_time = millis => {
                const date = new Date(millis);
                return date.getDate() * 1e8 + (date.getMonth() + 1) * 1e6
                    + (date.getFullYear() % 100) * 1e4 + date.getHours() * 100 + date.getMinutes();
            };
            imports.env.obs_read = (id, ptr, len) => {
                try {
                    let bytes;
                    if (id === 0) {
                        const ids = Object.keys(localStorage).filter(k => k.startsWith(prefix))
                            .map(k => Number(k.slice(prefix.length))).filter(Number.isSafeInteger);
                        if (ids.length > saveLimit / 8) return 0;
                        bytes = new Uint8Array(new BigUint64Array(ids.map(BigInt)).buffer);
                    } else {
                        const value = localStorage.getItem(prefix + id);
                        if (!value || value.length > 4 * Math.ceil(saveLimit / 3)) return 0;
                        bytes = Uint8Array.from(atob(value), ch => ch.charCodeAt(0));
                    }
                    if (bytes.length > saveLimit) return 0;
                    if (!len) return bytes.length;
                    if (len !== bytes.length) return 0;
                    new Uint8Array(wasm_exports.memory.buffer, ptr, len).set(bytes);
                    return len;
                } catch { return 0; }
            };
            imports.env.obs_write = (id, ptr, len) => {
                try {
                    if (len <= 0 || len > saveLimit || localStorage.getItem(prefix + id) != null) return 0;
                    const bytes = new Uint8Array(wasm_exports.memory.buffer, ptr, len);
                    let value = "";
                    for (let i = 0; i < len; i += 8192) {
                        value += String.fromCharCode(...bytes.subarray(i, i + 8192));
                    }
                    localStorage.setItem(prefix + id, btoa(value));
                    return 1;
                } catch { return 0; }
            };
            imports.env.openburseg_pack_prepare = maximumBytes => {
                limit = maximumBytes;
                if (panel.dataset.serverPack) {
                    void loadServerPack(panel.dataset.serverPack);
                } else {
                    retry("Choose a local asset pack to continue.");
                }
            };
            imports.env.openburseg_pack_pending_bytes = () => pending?.byteLength ?? 0;
            imports.env.openburseg_pack_copy = (destination, length) => {
                if (length <= 0 || pending?.byteLength !== length || length > limit ||
                    (destination >>> 0) + length > wasm_exports.memory.buffer.byteLength) return 0;
                new Uint8Array(wasm_exports.memory.buffer, destination >>> 0, length).set(pending);
                pending = null;
                return 1;
            };
            imports.env.openburseg_pack_complete = accepted => {
                if (accepted) {
                    panel.hidden = true;
                    document.getElementById("glcanvas").focus();
                } else {
                    retry("This file is not a valid OpenBurseg asset pack. Choose a file to retry.");
                }
            };
        },
    });
})();
