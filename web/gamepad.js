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
            const [x, y, rx, ry] = pad.axes;
            if (y < -0.4) mask |= 1;
            if (y > 0.4) mask |= 2;
            if (x < -0.4) mask |= 4;
            if (x > 0.4) mask |= 8;
            if (ry < -0.4) mask |= 1 << 10;
            if (ry > 0.4) mask |= 2 << 10;
            if (rx < -0.4) mask |= 4 << 10;
            if (rx > 0.4) mask |= 8 << 10;
            if (pad.buttons[4]?.pressed) mask |= 1 << 14;
            if (pad.buttons[5]?.pressed) mask |= 1 << 15;
            if (pad.buttons[2]?.pressed) mask |= 1 << 16;
            // Unbound buttons also dismiss the menu pointer.
            [8, 10, 11, 16, 17].forEach((index, bit) => {
                if (pad.buttons[index]?.pressed) mask |= 1 << (17 + bit);
            });
            // Up, down, left, right, B, LT, A, RT, Y, Start.
            [12, 13, 14, 15, 1, 6, 0, 7, 3, 9].forEach((index, bit) => {
                const button = pad.buttons[index];
                const trigger = index === 6 || index === 7;
                if (button?.pressed || (trigger && button?.value >= 0.35)) mask |= 1 << bit;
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
