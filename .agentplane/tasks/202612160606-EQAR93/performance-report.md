# Refactoring performance comparison

Baseline `24dd29b54ccfba17076c9640adad50585bde3c01`. Refactored `5749370de55df1c3c33615bb42043fb218525b10`. Apple M1, macOS 27.2.1, Chromium 160.0.8195.19, rustc 1.91.0 (f8297e351 2025-10-28).

The release binaries use the same local asset manifest and a deterministic input schedule. The graphical route covers idle, scrolling, 24 additional units, pointer-only movement, viewport resize, pause, the construction menu, and a deliberate one-second stall. The native swap interval was disabled. Core Graphics reported a 60 Hz main display. The native run delivered approximately 60 presentations per second with a 120-per-second target. Headless Chromium used timer-driven presentation requests. Frame CPU starts before the host step and ends at presentation. Effective frequency uses elapsed wall time with the deliberate stall removed.

Each platform, build and requested rate has five runs. The first run warms the renderer with 30 seconds of frame requests at the target rate. The wall-clock warm-up can be longer at a rate the host cannot deliver. Subsequent runs have a one-second setup in logical time. The logical mission begins from the same time in every measurement. Before and after runs alternate serially.

## Graphical replay

Values are medians across the five repeats. Parenthesized pairs show the minimum and maximum run p99.

| Platform | Requested frames/s | Effective frames/s | CPU p95, ms | CPU p99, ms | Frame interval p99, ms | Actor pass p95, ms | Raster p95, ms | Texture uploads | Texture MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| native | 50 | 49.99 → 49.99 | 5.48 → 4.47 | 6.17 → 5.17 (4.90–6.39 → 4.82–5.22) | 21.86 → 21.83 | 2.38 → 2.41 | 3.88 → 3.19 | 666 → 758 | 182.11 → 207.27 |
| native | 60 | 59.98 → 60.02 | 5.60 → 3.74 | 6.08 → 4.58 (4.96–6.64 → 3.07–5.83) | 18.11 → 17.46 | 2.49 → 2.24 | 3.96 → 2.42 | 798 → 777 | 218.20 → 212.46 |
| native | 120 | 60.03 → 60.03 | 6.16 → 5.30 | 6.76 → 6.08 (6.69–7.03 → 5.95–6.36) | 18.66 → 18.76 | 3.03 → 3.28 | 4.23 → 4.73 | 1597 → 888 | 436.68 → 242.81 |
| web | 50 | 50.00 → 50.00 | 2.81 → 2.20 | 3.25 → 2.32 (3.13–3.81 → 2.28–2.88) | 22.82 → 22.11 | 1.12 → 0.96 | 2.03 → 2.13 | 666 → 758 | 182.11 → 207.27 |
| web | 60 | 60.00 → 59.70 | 2.71 → 2.15 | 3.25 → 2.50 (3.06–7.27 → 2.25–5.95) | 23.08 → 28.05 | 1.09 → 0.96 | 2.02 → 2.08 | 798 → 777 | 218.20 → 212.46 |
| web | 120 | 73.15 → 79.95 | 2.59 → 1.76 | 3.00 → 2.17 (2.83–6.52 → 2.08–5.02) | 23.16 → 24.40 | 1.11 → 0.95 | 2.01 → 1.99 | 1597 → 888 | 436.68 → 242.81 |

## 30-minute logical mission

Each case advances 90,000 logical 20 ms ticks, with one allocation and retirement every eight ticks. Each run ends with 11,250 retirements, 11,258 issued identities, eight live units and one building. The final gameplay digest matched across both platforms and revisions. Each target and revision has five timed runs. Heap metering runs separately with the same input. The browser yields between batches. Wall times include that yielding and are specific to each target.

| Platform | Wall duration, s | Actor p95 first 5,000 ticks, µs | Actor p95 last 5,000 ticks, µs | Actor p99 last 5,000 ticks, µs | Peak RSS or WASM memory, MiB | Late live heap, MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| native | 40.20 → 2.13 | 76.79 → 18.50 | 1326.42 → 42.75 | 1664.25 → 50.83 | 174.56 → 12.33 | 6.95 → 6.63 |
| web | 47.23 → 8.38 | 80.00 → 25.00 | 1525.00 → 50.00 | 1895.00 → 70.00 | 22.62 → 12.75 | 6.56 → 6.41 |

## Audio and data

Native AudioQueue callback intervals were sampled at the device callback. Chromium measurements include ScriptProcessor delivery for the baseline, plus the device clock and main-thread message intervals for the worklet. The callback types use different buffer protocols. Raw case values are in summary.json and frame-samples.csv. Chromium audio samples and proprietary assets are excluded from the report.
