// WebSocket messages remain byte arrays, including all 64-bit protocol fields.
(() => {
    let generation = 0;
    let socket, queue, size, resumed = false;
    const limit = 1024 * 1024;
    const memory = (ptr, length) => new Uint8Array(wasm_exports.memory.buffer, ptr, length);
    const close = () => {
        const old = socket;
        socket = null;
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
                    generation = (generation % 2147483647) + 1;
                    return generation;
                } catch {
                    close();
                    return 0;
                }
            };
            api.obs_ws_close = id => { if (id === generation) close(); };
            api.obs_ws_status = () => socket?.readyState ?? 3;
            api.obs_ws_resumed = () => {
                const answer = resumed;
                resumed = false;
                return Number(answer);
            };
            api.obs_ws_send = (ptr, length) => {
                if (socket?.readyState !== 1 || length > 16384 ||
                    socket.bufferedAmount + length > limit) return 0;
                socket.send(memory(ptr, length).slice());
                return 1;
            };
            api.obs_ws_read = (ptr, capacity) => {
                if (!queue.length) return 0;
                const bytes = queue.shift();
                size -= bytes.length;
                if (bytes.length > capacity) return -1;
                memory(ptr, bytes.length).set(bytes);
                return bytes.length;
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
