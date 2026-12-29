# Battlefield rule comparison

The campaign reference is `624b6e8c4bd61e074b9f931b92686a12610956e1`.
The reviewed multiplayer host is `5035cd41542e0185f25a0caf2d7725319dff4e3e`.
The current Multiplayer entry, menu layout and hit testing remain in place.
Comparison begins on accepted campaign entry or direct launch and includes the
return transition. The only change to `src/startup.rs` is a Rustdoc comment.

## Reproduction

Run from the repository root. The first four commands use authored resources.
The full paired run needs the local extracted resources, the WASM target and
Chromium. The observers are injected into disposable copies below `target`.
The pinned inputs are read with `git archive`. Generated saves, traces and
pixels are local comparison inputs only.

```sh
python3 -B tools/provenance.py public
cargo test --locked -p openburseg --lib scheduler::replay_tests
cargo test --locked -p openburseg --lib world::network_tests
cargo test --locked --workspace
python3 -B tools/campaign_parity/run.py --stock --host --browser --wire
cargo test --locked -p openburseg --lib world::network_tests -- --include-ignored
cargo check --locked -p openburseg --features graphical --bin openburseg
python3 -B tools/campaign_parity/load.py
```

Use `python3 -B tools/campaign_parity/run.py --reviewed --stock --browser`
to reproduce the original missing-row case. At mask 1 the building is
unrestricted, the row is absent and a ship is active. Main emits no cue.
The reviewed branch emits effect 47. Stage 02 restores the BUILD check,
row lookup and flight check in that order. The eight combinations also
compare balances, outstanding cargo, stock, return value and RNG.

## Per-change evidence

Every row passed provenance, eight replay tests and the workspace suite.
The library column counts passing tests in the main library within that
suite. The paired column counts native observation files, including streams
of multiple actor visits. A difference is a mismatching file.

| Stage | Commit | Seat tests | Library | Native differences / files |
| --- | --- | ---: | ---: | ---: |
| 01 | d35f322 | 55 | 795 | 1 / 1424 expected |
| 02 | deb0554 | 55 | 796 | 0 / 1456 |
| 03 | 27f239a | 57 | 798 | 0 / 1456 |
| 04 | 2194c24 | 58 | 799 | 0 / 1456 |
| 05 | f802163 | 60 | 801 | 0 / 1456 |
| 06 | 0cc02bf | 62 | 803 | 0 / 1456 |
| 07 palace | cba8a32 | 63 | 804 | 0 / 1456 |
| 07 panels | 6301086 | 63 | 804 | 0 / 1456 |
| 07 controller | ad3a4ed | 63 | 804 | 0 / 1456 |
| 07 targets | f468786 | 64 | 805 | 0 / 1456 |
| 07 scheduler | 95807d3 | 65 | 806 | 0 / 1456 |
| 08 | This report | 68 | 810 | 0 / 1456 |

Stages 05 through 07 reused the native reference recorded at stage 04.
The last run rebuilt both trees. The original 406 source inventory findings
were addressed independently in `a1fa368` before stage 01.

## Campaign observations

- Native runs cover two 120-tick authored starts, eight opening ticks for
  each of 27 stock missions, panel and refinery operations, actor-boundary
  traces, reinforcement retries, interrupted passes and the two replay
  controls for dropped input and an extra random draw.
- Ten native host tests exercise entry, ordinary and final victory,
  defeat, branching, checkpoint loading, settings, save and restore, panel
  transitions and speed changes. In both disposable trees the pause test
  navigates by keyboard because the historical mouse coordinate selects
  a different item. Audio observations precede the device.
- OBS1 and OBS2 cases cover the canonical writer, legacy reader, effect
  encodings and malformed data. The candidate reads the same main snapshot
  twice. Between reads it runs a three-seat host for 24 ticks and resolves
  two surrenders. The next 20 passes and ordered sound commands after each
  load are checked against main.
- Chromium runs the WASM scenario observer for 120 authored and 216 stock
  ticks. Observations include state, requested input, pass and frame reports,
  camera, ordered sound and raster bytes. Protocol vectors are checked in
  the candidate. The graphical transition tests run natively. The browser
  comparison covers the scenario API. It does not replay the entire graphical
  shell or play all 27 missions to completion.

## Rule ownership and paired checks

| Rule | Campaign caller | Seat or bot caller | Shared implementation and policy | Evidence |
| --- | --- | --- | --- | --- |
| Retained product | Control::apply_inner, B | SeatScene::secondary, issue_facility | Building::can_repeat, Control::repeat, quick_production_blocked. Host checks the quoted choice and live capacity. | repeat_is_bound_to_an_idle_producers_retained_choice, guest_repeat_rechecks_quota_after_preview |
| New product, upgrade, cancellation | Control::apply_inner | SeatScene::product, issue_facility | confirm_product, panel_upgrade_product. Only the projection supplies projected_upgrade. | projected_yard_upgrade_requires_live_infrastructure_for_each_house |
| Repair | Ordinary and market cards | Repair | Building::needs_repair and set_building_repair. Economy visits charge credits. | repair_charges_only_at_economy_visits |
| Place refinery | Control::apply_inner | Place | place_player_product with issuing owner and session viewport | second_refinery_dispatches_its_own_harvester_for_host_and_guest, paired_refinery |
| Market | starport_purchase | SeatScene::product, purchase | transport_available, starport_order_batch_inner. Network checkout validates the complete quote before transactional allocation. Campaign retains signed arithmetic and row refunds. | paired_market, last_market_item_commits_once_without_a_loser_debit, aircraft_pool_closing_after_preview_refuses_the_entire_batch |
| Pending purchase | Immediate local result | Client and Server results, Battlefield::receive | SeatScene::complete_purchase binds command and port. Only an open, matching panel consumes the cue. | port_waits_for_its_own_result_and_handles_both_poll_orders |
| Move, attack, harvest | contextual_command | issue_unit including bot submissions | World::commit_order after authorization. Blind cells retain coordinates. | explicit_harvest_preserves_attack_and_matches_field_visit, explicit_reroute_and_stale_attack_keep_subject_transactions |
| Selection, entry and own fire | MouseGroup::order | click_with_policy, Host::execute | MouseGroup::hover, can_enter_facility and contextual_command. Canonical receipt positions are independent of visit order. | friendly_fire_is_explicit_and_does_not_authorize_attack, selection_order_matches_campaign_at_one_repair_entrance_over_wire |
| Markers and special actions | nearest_position, contextual_command | SeatScene::click, issue_unit | snap_command, scan_marker and the field effect lifecycle. The adapter scans disclosed markers. | packed_marker_priority_uses_only_disclosed_candidates, self_click_arms_blinks_disarms_and_secondary_finishes |
| Palace | palace_action | Palace | fremen_target with issuing visibility. Network origin ignores the camera and missiles launch without a modal. | fremen_observe_the_issuing_house_before_binding_a_target |
| Controller | run_unit_script, acquire_control | Host scheduler | unit_controller and player_acquisition. Campaign retains the selected Ordos test. Long host budget is independent. | network_unit_pass_ignores_camera_and_binds_actor_controller, control_and_damage_are_projected_per_house |
| Ranking and turrets | scan_combat_fields, scan_combat_buildings, defensive_target | Same scheduler calls | opponents, combat_visible, target_score. Reverse relation order and direction are preserved. | building_scan_uses_reverse_ties_and_rejects_zero_or_hidden_scores, automatic_turret_can_track_aircraft_without_disclosing_the_contact |
| Passes and caps | MissionSimulation::advance_observed | Host::step | Schedule at session creation. Campaign caps the latched owner, match caps all active houses. | house_pass_caps_each_active_seat_under_overflow, simultaneous_losses_bot_victory_and_terminal_freeze |
| Hold, resume and sale | No campaign verb | issue_facility | Network extensions only. Cancellation never receives the sale refund. | network_hold_resume_and_sale_remain_separate_from_cancellation |

The seat tests also exercise rotating assignments, bot construction, per-seat
disclosure, renderer state, remapping after contact loss, reconnect, duplicate
delivery, replay and private receipts. The native parity helper serializes
both Submit and Result. A free repair bay can accept two destinations before
either arrival. The second link replaces the first as in campaign traversal.
Blocked entrants retain their prior order.

Protocol version 2 uses sorted unique subject handles plus a validated
permutation of at most 128 positions. Gameplay rules are version 10.
Replicated schema 4 and the campaign writer layout remain unchanged.

## Host load

The [release workload](../../tools/campaign_parity/load.rs) fills all three
20-unit quotas before seat projection. It submits one move per seat each
tick, checks every receipt and requires all three projections to reach
the authoritative tick. Each run completed 660 ticks and returned 660
accepted commands per seat. Timing excludes the first 60 ticks. The table
uses six alternating runs of the same two release test binaries after the
build jobs ended. Values are in milliseconds.

| Host | Median of run means | Median of run p95s | Slowest single tick |
| --- | ---: | ---: | ---: |
| Reviewed | 0.745 | 0.981 | 17.858 |
| Candidate | 0.757 | 0.869 | 36.497 |

Both hosts sustained the configured 16 and 20 ms intervals on average.
Individual ticks exceeded budget, including a candidate outlier above
two fast intervals. These are local measurements with no hard deadline
guarantee. The measured workload includes admission, simulation and
projection. Rendering and socket I/O are outside this timer.

The separate release qualification passed both bandwidth and load tests.
Six 30-minute virtual sessions cover two speeds and three latency/loss
profiles with a guest interruption. Observed p95 server poll durations
ranged from 87 to 106 microseconds. Local resource tests passed 34 cases.
The expanded seat suite passed 71 cases, including three stock cases that
also appear in the local resource count. The default workspace suite ran
with its usual ignored tests. External relay and isolated WSS deployments
were outside these local checks.

```sh
cargo test --locked --release -p openburseg --lib network::qualification:: -- --ignored --nocapture --test-threads=1
cargo test --locked -p openburseg --lib -- --ignored --skip network::qualification:: --skip network::integration::
```
