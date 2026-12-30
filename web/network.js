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
            // Keep headers separate so opening the tab never loads all recording data.
            const library = async (mode, action) => {
                const db = await new Promise((resolve, reject) => {
                    const request = indexedDB.open("openburseg-replays", 1);
                    request.onupgradeneeded = () => {
                        request.result.createObjectStore("headers");
                        request.result.createObjectStore("files");
                    };
                    request.onsuccess = () => resolve(request.result);
                    request.onerror = () => reject(request.error);
                });
                try {
                    const tx = db.transaction(["headers", "files"], mode);
                    return await new Promise((resolve, reject) => {
                        const result = action(tx.objectStore("headers"), tx.objectStore("files"));
                        tx.oncomplete = () => resolve(result?.result);
                        tx.onabort = () => reject(tx.error);
                    });
                } finally { db.close(); }
            };
            let headers = [], revision = 0;
            api.obs_library_list = () => {
                const id = ++revision;
                headers = null;
                library("readonly", h => h.getAll()).then(rows => {
                    if (revision === id) headers = rows;
                }).catch(() => { if (revision === id) headers = []; });
            };
            api.obs_library_count = () => headers?.length ?? -1;
            api.obs_library_row = (index, dst) => {
                const { stamp, prefix } = headers[index];
                memory(dst, 128).set(prefix.subarray(0, 128));
                return stamp;
            };
            api.obs_library_open = stamp => {
                const id = ++pick;
                selected = undefined;
                state = 0;
                library("readonly", (_, files) => files.get(stamp)).then(async data => {
                    if (data instanceof Blob) data = new Uint8Array(await data.arrayBuffer());
                    if (id !== pick) return;
                    selected = data;
                    state = data?.length || -2;
                }).catch(() => { if (id === pick) state = -2; });
            };
            // One temporary IndexedDB record per window. Keep only Blob handles
            // while receiving. The completed Blob survives until rematch or exit.
            let archive;
            api.obs_archive_reset = () => {
                archive = { parts: [], next: 0, status: 0, key: "tmp-" + Math.random() };
            };
            api.obs_archive_window = (offset, ptr, length, last) => {
                const job = archive;
                if (!job || offset !== job.next || length <= 0 || length > 262144) return -1;
                if (job.status === 1) {
                    job.next += length;
                    job.status = 0;
                    return 1;
                }
                if (job.status === -1) return -1;
                if (job.busy) return 0;
                job.busy = true;
                const part = new Blob([memory(ptr, length).slice()]);
                if (!offset) job.prefix = memory(ptr, Math.min(128, length)).slice();
                // Read the committed Blob back so large chunks can be disk-backed.
                library("readwrite", (_, f) => f.add(part, job.key))
                    .then(() => library("readwrite", (_, f) => {
                        const request = f.get(job.key);
                        f.delete(job.key);
                        return request;
                    })).then(stored => {
                        if (!stored || stored.size !== length) throw new Error();
                        job.parts.push(stored);
                        if (last) {
                            job.blob = new Blob(job.parts);
                            job.parts = [];
                        }
                        job.busy = false;
                        job.status = 1;
                    }).catch(() => { job.status = -1; });
                return 0;
            };
            api.obs_archive_open = () => {
                const id = ++pick;
                state = 0;
                selected = undefined;
                archive.blob.arrayBuffer().then(buf => {
                    if (id !== pick) return;
                    selected = new Uint8Array(buf);
                    state = selected.length;
                }).catch(() => { if (id === pick) state = -2; });
            };
            api.obs_archive_save = () => save(archive.blob, archive.prefix);
            api.obs_replay = (ptr, length) => {
                const data = memory(ptr, length).slice();
                save(data, data.slice(0, 128));
            };
            const save = (data, prefix) => {
                const stamp = Date.now();
                library("readwrite", (h, files) => {
                    h.add({ stamp, prefix }, stamp);
                    files.add(data, stamp);
                }).catch(() => console.warn("Replay library unavailable, use the downloaded file."));
                const link = document.createElement("a");
                link.href = URL.createObjectURL(new Blob([data]));
                link.download = "openburseg.obsr";
                link.click();
                setTimeout(() => URL.revokeObjectURL(link.href), 1000);
            };
        },
    });
})();
