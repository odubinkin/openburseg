# Multiplayer campaign parity

This companion to [network.md](network.md) tracks gaps between the campaign and a network seat. The authority runs gameplay. Guests and replays consume a filtered view. A local display world never simulates gameplay. Keep campaign timing, RNG, selection and audio behavior intact.

## Audit and acceptance criteria

| ID | Gap | Required behavior and implementation |
|---|---|---|
| 1 | Devastator self-click guards | Use campaign special action arming, cancellation and expiry. |
| 2 | MCV deploys immediately | Use the same eligibility check, delay, feedback and cancellation as the campaign. |
| 3 | Infantry fires at capturable buildings | Resolve entry via campaign traversal before deciding to attack. |
| 4 | One action for a mixed group | Resolve a contextual click per eligible subject, including harvesters. Keep entity targets bound to authorized handles. |
| 5 | Busy producers reject changes | Delegate replacement and protected completion to campaign production. |
| 6 | Full cost required up front | Use the ordinary economy installments and insufficient-credit state. |
| 7 | Only completed upgrade level is visible | Replicate active upgrade state for owner HUD, progress and cancellation. |
| 8 | No target feedback | Preserve authorized target pulses on attack. |
| 9 | No special action feedback | Display armed state and blink phase through seat updates. |
| 10 | No ready yard marker | Run the shared indicator decision with local selection. |
| 11 | No palace marker | Respect cooldown and local targeting. |
| 12 | No power warning | Show and clear the shared shortage marker with power and repair changes. |
| 13 | No camera shake | Deliver authorized shake events and use local cosmetic timing and randomness. |
| 14 | Dying bodies remain visible | Respect authoritative body suppression independently of contact lifetime. |
| 15 | Missing command sounds | Play selection, acknowledgment and special action feedback only for entitled players. |
| 16 | Missing death, production and panel sounds | Use campaign sound dispatch for witnessed deaths, private production and local modal events. Avoid duplicate impact playback. |
| 17 | Partial rejection is silent | Show successful and total counts from per-subject receipts on host and guest. |

## Integration and verification

Reuse [campaign controls](../../src/world/control/input.rs), [production](../../src/world/construction/production.rs) and [status](../../src/world/construction/status.rs). Keep existing explicit orders for automated callers. Validate subjects, targets and bounds on the authority. Never resolve a blind cell order into a hidden contact. Scope feedback at its source. Transient feedback plays once on live delivery, without replaying history on snapshot installation. Version incompatible wire changes.

Exercise synthetic worlds through real order execution, filtered projections, snapshots, deltas and presentation. Compare with campaign decisions, including negative cases for hidden actors, invalid commands, expiry and cancellation. Run offline library and graphical tests, desktop and WebAssembly checks, formatting and diff review. Commit only source, documentation and task records. Never embed ROM excerpts or extracted assets in fixtures or implementation.

## Implementation and regression map

The compatible pair is view schema 3 and rules 4. Both endpoints must upgrade together. Replays with an older schema or rules version require the corresponding earlier client. Campaign saves keep their existing format.

- **1–4 and 9** — [SeatScene](../../src/world/control/seat.rs) emits a cell and optional handle. [Host execution](../../src/world/skirmish/execute.rs) validates each subject and resolves the operand before calling the shared command handler. A second primary click disarms a special action. Secondary input leaves it armed with zero time remaining for the next actor pass.
- **5–7** — Both modes use the ordinary product confirmation path, including protected completions and refunds. The owner receives the retained choice and remaining upgrade work. The first funded economy visit clears a credit block. A subsequent visit advances the order.
- **8–14** — [Projection](../../src/network/projection.rs) sends visible body state and the owner's armed flag. Target feedback uses the campaign pulse clock per issuing seat so an attacker cannot reset another player's action timer. A visibility transition flushes immediately. Building markers depend on the local selection. Camera displacement uses local cosmetic state.
- **15–17** — Interaction sounds stay local. The authority authorizes private acknowledgments and witnessed events before streaming. The [replica](../../src/network/stream.rs) suppresses duplicate and recovery cues. Host and guest show the applied count on a partial receipt.

[Parity tests](../../src/world/network_tests/parity.rs) exercise all four groups using synthetic scenarios. The [session test](../../src/network/integration.rs) drives a host and two clients through encoded orders, receipts, sound delivery and replay.
