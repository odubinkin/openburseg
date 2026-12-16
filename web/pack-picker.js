(function () {
    "use strict";
    const panel = document.getElementById("pack-picker");
    const input = document.getElementById("local-pack");
    const status = document.getElementById("pack-status");
    let limit = 0;
    let pending = null;

    function retry(message) {
        pending = null;
        status.textContent = message;
        input.disabled = false;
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
            pending = new Uint8Array(await file.arrayBuffer());
        } catch {
            retry("The selected file could not be read. Choose a local asset pack to retry.");
        }
    });

    miniquad_add_plugin({
        name: "openburseg_pack",
        version: 1,
        register_plugin(imports) {
            imports.env.openburseg_pack_prepare = maximumBytes => {
                limit = maximumBytes;
                retry("Choose a local asset pack to continue.");
            };
            imports.env.openburseg_pack_pending_bytes = () => pending?.byteLength ?? 0;
            imports.env.openburseg_pack_copy = (destination, length) => {
                if (pending?.byteLength !== length || length > limit) return 0;
                new Uint8Array(wasm_exports.memory.buffer, destination, length).set(pending);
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
