// WebSocket messages remain byte arrays, including all 64-bit protocol fields.
(() => {
    let generation = 0;
    let socket, queue, size, resumed = false, retrying = false;
    const limit = 1024 * 1024;
    const memory = (ptr, length) => new Uint8Array(wasm_exports.memory.buffer, ptr >>> 0, length);
    const close = () => {
        const old = socket;
        socket = null;
        retrying = false;
        if (old) old.close();
        queue = [];
        size = 0;
    };
    document.addEventListener("visibilitychange", () => {
        if (!document.hidden && socket) resumed = true;
    });
    miniquad_add_plugin({
        name: "openburseg_network",
        version: 1,
        register_plugin(imports) {
            const api = imports.env;
            api.obs_ws_open = (ptr, length) => {
                close();
                resumed = false;
                try {
                    const url = new URL(new TextDecoder().decode(memory(ptr, length)));
                    if (url.protocol !== "wss:" && !(url.protocol === "ws:" &&
                        ["localhost", "127.0.0.1", "[::1]"].includes(url.hostname))) return 0;
                    if (url.username || url.password || url.search || url.hash) return 0;
                    // Retry only failed handshakes. Once open, the Rust session
                    // owns reconnection and must authenticate the new route.
                    const connect = attempts => {
                        retrying = false;
                        const ws = new WebSocket(url);
                        socket = ws;
                        ws.binaryType = "arraybuffer";
                        ws.onmessage = ({ data }) => {
                            if (socket !== ws) return;
                            if (!(data instanceof ArrayBuffer) || !data.byteLength ||
                                data.byteLength > 65536 || queue.length >= 512 ||
                                data.byteLength + size > limit) {
                                close();
                                return;
                            }
                            queue.push(new Uint8Array(data));
                            size += data.byteLength;
                        };
                        let opened = false;
                        ws.onopen = () => { opened = true; };
                        ws.onclose = () => {
                            if (socket !== ws || opened || !attempts) return;
                            retrying = true;
                            setTimeout(() => {
                                if (socket !== ws) return;
                                try { connect(attempts - 1); } catch { close(); }
                            }, 500);
                        };
                    };
                    connect(2);
                    generation = (generation % 2147483647) + 1;
                    return generation;
                } catch {
                    close();
                    return 0;
                }
            };
            api.obs_ws_close = id => { if (id === generation) close(); };
            // Deliver a final rejection or match result before reporting closure.
            api.obs_ws_status = () => queue?.length ? 1 : retrying ? 0 : (socket?.readyState ?? 3);
            api.obs_ws_resumed = () => {
                const answer = resumed;
                resumed = false;
                return Number(answer);
            };
            api.obs_ws_send = (ptr, length) => {
                if (socket?.readyState !== 1 || length > 16384 ||
                    socket.bufferedAmount + length > limit) return 0;
                try {
                    socket.send(memory(ptr, length).slice());
                    return 1;
                } catch { return 0; }
            };
            api.obs_ws_read = (ptr, capacity) => {
                if (!queue.length) return 0;
                const bytes = queue.shift();
                size -= bytes.length;
                if (bytes.length > capacity || (ptr >>> 0) + bytes.length > wasm_exports.memory.buffer.byteLength) return -1;
                memory(ptr, bytes.length).set(bytes);
                return bytes.length;
            };
            let pick = 0, selected, state = 0;
            api.obs_pick_replay = () => {
                const id = ++pick;
                selected = undefined;
                state = 0;
                const input = document.createElement("input");
                input.type = "file";
                input.accept = ".obsr";
                input.oncancel = () => { if (id === pick) state = -1; };
                input.onchange = async () => {
                    if (id !== pick) return;
                    const file = input.files[0];
                    if (!file?.size || file.size > 256 * 1024 * 1024) {
                        state = -2;
                        return;
                    }
                    try {
                        const data = await file.arrayBuffer();
                        if (id !== pick) return;
                        if (data.byteLength !== file.size || data.byteLength > 256 * 1024 * 1024) throw new Error();
                        selected = new Uint8Array(data);
                        state = selected.length;
                    } catch {
                        if (id === pick) state = -2;
                    }
                };
                input.click();
            };
            api.obs_replay_size = () => state;
            api.obs_read_replay = (ptr, length) => {
                if (length <= 0 || selected?.length !== length ||
                    (ptr >>> 0) + length > wasm_exports.memory.buffer.byteLength) return 0;
                memory(ptr >>> 0, length).set(selected);
                selected = undefined;
                state = 0;
                return 1;
            };
            api.obs_replay = (ptr, length) => {
                const link = document.createElement("a");
                link.href = URL.createObjectURL(new Blob([memory(ptr, length).slice()]));
                link.download = "openburseg.obsr";
                link.click();
                setTimeout(() => URL.revokeObjectURL(link.href), 1000);
            };
        },
    });
})();
