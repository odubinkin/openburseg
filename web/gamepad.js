// Standard Gamepad API layout. Match the native host's private input mask.
(() => {
    function sample() {
        if (document.hidden) return 0;
        let pads;
        try {
            pads = navigator.getGamepads?.();
        } catch {
            // Embedded pages may disallow gamepads through Permissions Policy.
            return 0;
        }
        let mask = 0;
        for (const pad of pads ?? []) {
            if (!pad?.connected || pad.mapping !== "standard") continue;
            const [x, y] = pad.axes;
            if (y < -0.4) mask |= 1;
            if (y > 0.4) mask |= 2;
            if (x < -0.4) mask |= 4;
            if (x > 0.4) mask |= 8;
            // Up, down, left, right, B, LT, A, RT, Y.
            [12, 13, 14, 15, 1, 6, 0, 7, 3].forEach((index, bit) => {
                if (pad.buttons[index]?.pressed) mask |= 1 << bit;
            });
        }
        return mask;
    }
    miniquad_add_plugin({
        name: "openburseg_gamepad",
        version: 1,
        register_plugin(imports) {
            imports.env.openburseg_gamepad = sample;
        },
    });
})();
