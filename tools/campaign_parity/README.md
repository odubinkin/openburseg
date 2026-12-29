# Refactoring 07 comparisons

Run offline from the repository root, in addition to the Rust and provenance
checks in [the per-stage gate](../../docs/specs/refactoring-07.md#per-stage-gate).
The stock checks require local assets, the installed WASM target and the
Playwright installation under target/web-smoke. Keep raw traces under target.

```sh
export CARGO_NET_OFFLINE=true
network=d899a386ed3d17a2146aa85b35b98a3da4f7bf1a
python3 -B tools/campaign_parity/run.py --network-reference "$network" --stock --host --browser --wire
python3 -B tools/campaign_parity/run.py --stock --host --browser --wire
python3 -B tools/campaign_parity/seats.py --network-reference "$network" --repeat
python3 -B tools/campaign_parity/load.py --network-reference "$network"
```

The first command with run.py establishes the pinned pair. The second compares
the working tree with the same main commit (624b6e8). Both compare the
120-sample replay before and after scheduler instrumentation. The 1,456
native files comprise 720 authored observations, 648 stock observations, 36
save records, 16 market records, two panel and two yard records, one campaign
save and two resumed streams, 19 actor streams and ten host streams. See
PASSES in run.py and CASES in host_probe.py for case identities. The Chromium
probe compares the authored start and all 27 stock entries plus order vectors.
Native host transitions run separately. Historical --reviewed and --before-fix
runs check the previously known discrepancy and cannot qualify a stage.

seats.py uses room 4, match 8, houses 0/1/2, seed [2,2,2] and 20 ms steps.
It compares tick 0 through 150. Each issuer moves its first owned unit by
fixture actor ID at tick 1, uses an invalid handle at tick 2 and stops at
tick 76 after a replacement snapshot at tick 75. The fixed roster supplies
stable actor IDs. The observer records the handle mapping separately.
It checks duplicate admission, cached replies and repeated deltas. The
negative controls change a receipt bit and append an unauthorized marker
to disposable observations. --repeat repeats the pinned run before comparing
the working tree.

Run load.py with no competing builds. Without --network-reference it still
selects the historical 5035cd4. For each speed alternate three reference
and three candidate runs, each with 60 warm-up and 600 measured ticks.
Misses count measured durations above the selected interval. Receipts,
rejections and completed passes count all 660 ticks for each seat.

After the alternating timings, load.py repeats both speeds once per build with
three display adapters. It counts actual constructions after initialization
in each disposable build. Display times include all 1,980 syncs per run.
The separate observer runs do not contribute to authority timing samples.
