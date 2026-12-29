# Shared battlefield decisions — qualification record

The integrated comparison used `41c91cc` on local `network`. The checkout was clean
at the start of the final run on `7e6160c`. The radar correction below
was included in the candidate comparison. A targeted display optimization
followed at `c1bb092`. The source counts include that optimization. The initial tip was
`d70b632bb300d6e6ef3bb3d467359413b6f2b89c`. The two independent references were
`624b6e8c4bd61e074b9f931b92686a12610956e1` (local main, campaign) and
`d899a386ed3d17a2146aa85b35b98a3da4f7bf1a` (reviewed network).
The latter differs from the initial tip only in task and documentation files.
Neither reference was updated. Changes under src cover 39 files with 1,970
insertions and 823 deletions, including tests and code moved between files.
For comparison, `git diff --shortstat 5035cd4 d899a38 -- src` reports 66
files, 3,825 insertions and 2,161 deletions for the preceding interval.

## Stage ledger

Use the [offline commands and case manifest](../../tools/campaign_parity/README.md)
with the [qualification commands](refactoring-07.md#per-stage-gate).
The full rows show successful test counts for workspace, scheduler replay,
ordinary network tests and network tests including ignored cases, in that
order. These selections overlap. Each full row also ran public provenance,
graphical compilation, diff checks, native comparisons, Chromium and the
paired seat test. See the next section for the only authorized decision change.

| Stage | Source | Task | Gate | Focused evidence |
| --- | --- | --- | --- | --- |
| 00 | `60ea7dd` | QAGXWM | 857 / 8 / 68 / 71 | `observer_equivalence`, `paired_seats`, baseline pair and negative controls |
| 01 | `e12a949` | N16TVN | 858 / 8 / 69 / 72 | `non_admitted_infantry_clicks_friendly_repair_bay`, `selection_order_matches_campaign_at_one_repair_entrance_over_wire` |
| 02 | `78f73ad` | ZQNJW2 | 859 / 8 / 70 / 73 | `a_previewed_product_cannot_replace_a_destroyed_producers_job` across nine seat and house positions |
| 03 | `bbad18e` | YK154T | 861 / 8 / 70 / 73 | `signed_menu_and_unsigned_batch_boundaries`, `batch_preflight_checks_every_row_before_payment` |
| 04 | `6d5285b` | 9PX1NY | 862 / 8 / 71 / 74 | `refinery_uses_retained_floor_until_the_next_house_visit` |
| 05 | `dbf6f6a` | 4EEPYB | 863 / 8 / 72 / 75 | `host_spawn_and_witness_delivery_ignore_camera_and_later_sight_changes` |
| 06 | `868fdb2` | YGJPJX | 205 targeted | `published_queries_match_previous_cards_and_leave_campaign_bytes_untouched` |
| 07 | `4d28b08` | 2PFYBV | 207 targeted | `disclosed_cards_capture_and_stream_replacement`, `invisible_health_cannot_change_seat_frame_or_click` |
| 08 | `7e6160c`, `41c91cc`, `c1bb092` | KZFV16 | 866 / 8 / 74 / 77 | [session_lifecycle_independent_refresh_resume_and_replay](../../src/network/integration.rs) |

At the user's request, 06 and 07 used the following shorter selection,
source inventory, graphical compilation and diff checks. The independent
comparisons, display measurements and accelerated profiles were deferred
to 08. These two intermediate commits have no independent parity result.

```sh
export CARGO_NET_OFFLINE=true
cargo test --locked -p openburseg --lib -- --include-ignored world::network_tests presentation::live world::control scheduler::replay_tests
cargo test --locked -p openburseg-source-check checks_the_real_inventory
cargo check --locked -p openburseg --features graphical --bin openburseg
git diff --check
git diff --cached --check
```

## Decision inventory and callers

Each row names the implementation commit and a test to locate with
`git grep -n <test> <commit> -- src tools`. Live host validation still runs
at execution. A published card or a local pointer action grants no authority.

| Decision and commit | Previous readers | Current boundary and preserved difference | Test |
| --- | --- | --- | --- |
| [Context](../../src/world/control/click.rs) `e12a949` | Hover and contextual input interpreted contacts independently | MouseGroup and contextual input use classify_click. The host resolves explicit handles before passing the target. A blind coordinate supplies no actor or spice class. Direct Guard, Stop and Return use direct_order. | `blind_click_neither_classifies_hidden_spice_nor_tracks_the_occupant`, `mixed_group_uses_individual_orders_and_reports_partial_rejection` |
| [Facilities](../../src/world/control/facility.rs) `78f73ad` | Menu numbers crossed panel, placement and execution code | FacilityAction resolves panel choices and converts host actions back to live cards. Control and issue_facility use ready_structure. Repeat keeps its retained choice. Sell, Hold and Resume stay network actions. | `guest_repeat_rechecks_quota_after_preview`, `network_hold_resume_and_sale_remain_separate_from_cancellation` |
| [Market](../../src/world/starport/admission.rs) `bbad18e` | Single and batch callers repeated stock and price checks | Offer supplies row facts to campaign purchase and batch checkout. Campaign keeps signed comparisons, wrapping debit, silent missing rows and item refunds. The host checks revision and the complete unsigned batch before committing. The matching open port consumes its receipt once. | `purchase_checks_build_then_row_then_active_flight`, `last_market_item_commits_once_without_a_loser_debit`, `port_waits_for_its_own_result_and_handles_both_poll_orders` |
| [Ownership and sight](../../src/world/visibility.rs) `6d5285b` | Allegiance and target selection read session state locally | opponents, seat_sight and combat_visible read live relations and sight. Controller, permanent census, campaign discovery and automatic turret tracking have separate lifetimes. | `manual_combat_orders_follow_house_across_seat_swaps`, `automatic_turret_can_track_aircraft_without_disclosing_the_contact` |
| [Income](../../src/world/economy.rs) `6d5285b` | Refinery and HOUSE computed floors separately | deposit_spice records group or per-house income. credit_limit uses the retained floor on deposit. Only HOUSE updates the seat floor. | `house_pass_caps_each_active_seat_under_overflow`, stage 04 test |
| [Space and feedback](../../src/world/skirmish.rs) `dbf6f6a` | Spawn loops and animations branched on mode | local_viewport keeps campaign exclusions. impact_site uses physical host bounds. witness_voice samples the footprint at delivery. target_cue separates pulse timing from the recipients. | `off_map_impacts_ignore_local_camera_material`, `witnessed_death_and_shake_are_transient_and_filtered` |
| [Publication](../../src/world/control/read.rs) `868fdb2` | HUD, cursor and radar inspected campaign internals | Panels, RadarRead and preview_placement borrow the published frame. The old card reader is test-only. | stage 06 test, `retained_scene_never_observes_future_banks` |
| [Seat](../../src/world/control/seat/queries.rs) `4d28b08` | The local roster could recompute the product mask and preserve a captured selection | PlayerWorldView supplies menu, aggregate capacity and ready yard. Sampled contacts and structure footprints map clicks and radar to wire handles. The display copy receives transient mask and upgrade values. | stage 07 tests, `seat_selection_survives_roster_compaction_but_not_replacement`, `two_renderers_blind_refresh_and_revoked_contacts` |

### Approved exception

The stage 01 reproducer at `f334b45` was checked against both pins.
With seed [7, 7, 7], tick 0, first order, seat 0, infantry 0 (model 2)
at (8,14) clicked its own repair bay (model 13) at (8,10). The bay only
admitted model 9. With friendly fire enabled, main retained the infantry
and issued AreaGuard targeting the building. The old seat selected the bay
without issuing an order. The user chose the campaign result. The
[regression](../../src/world/network_tests/parity/selection.rs) in
`e12a949` checks both protection settings, target, route and movement.
The existing OwnBuilding message sufficed. This exception is outside the
fixed paired move, invalid handle and stop stream. No historical fixture or
wire version changed to hide it.

### Session branches retained

Counts below are matching lines from `git grep -F '.skirmish' <rev> -- <paths>`
under src/world at `d899a38` and `41c91cc`. They locate direct reads. The count includes accessors and is independent of logical complexity.

| Files | Before → after | Remaining state and evidence |
| --- | --- | --- |
| allegiance.rs, combat/targeting.rs, construction/defense.rs | 3/4/1 → 2/3/1 | UNIT controller, Ordos acquisition, relation orientation, exposure, placed buildings and turret visibility. See stage 04, `building_scan_uses_reverse_ties_and_rejects_zero_or_hidden_scores` and `resized_views_keep_semantic_replay_and_script_budgets`. |
| visibility.rs | 4 → 4 | Seat sight and combat visibility, discovery history and house reveal. See `attack_and_capture_sight_do_not_reach_bystanders` and `zero_sight_aircraft_do_not_trace_their_route_through_fog`. |
| economy.rs, refinery.rs | 1/1 → 2/0 | Income totals and credit floors now live together. See stage 04. |
| transport/spawn.rs, palace.rs, combat/damage/impact.rs | 4/4/2 → 0/3/1 | Local missile UI, host action dispatch, Fremen observer and impact bounds. See stage 05, `fremen_observe_the_issuing_house_before_binding_a_target` and `full_ground_pool_blocks_guest_palace_until_a_slot_is_free`. |
| combat/effect.rs, combat/damage/structure.rs, construction/animation.rs | 3/3/2 → 3/2/0 | Acknowledgment, per-seat display clocks, pulse recipients, losses and campaign death balance. See `target_blink_and_body_retirement_survive_wire_delivery` and `base_voices_follow_the_owner_and_only_visible_losses_reach_opponents`. |
| skirmish.rs | 10 → 12 | Session setup, active houses, technology, disclosure and feedback retain session state. The new viewport and witness helpers concentrate the checks moved from callers. See stages 04–05 and `all_house_assignments_share_limits_and_keep_their_own_technology`. |

### Display lifetime and remaining dependencies

The [adapter](../../src/world/control/seat/display.rs) at `4d28b08` constructs a
local World from a blank map and disclosed records. It cannot read the host.
It must never step the scheduler or execute gameplay commands. The frame
renderer, sprites, panel animation, camera, portrait navigation, shroud,
status indicators and local sound buffer still use it. Shared UI helpers
for selection, recall, hover, secondary repeat and placement preview also
read local records. Thus migration to a strictly drawing-only World remains
partial. Unknown facilities yield no panel and host admission is final.

The scene refreshes contacts, fog, limits, pose, quotes and card flags on
each sync. Structure footprints last for one roster. Indices are local to
that roster. Only surviving handles with unchanged model, owner and
structure origin can carry focus and recall through compaction. A pending
purchase additionally requires the original panel. A stream or match
change or backwards publication tick rebuilds the scene. Animation seeks
alone do not imply a new publication. See the stage 07 tests and
`seat_terrain_animation_matches_running_host_after_snapshot_and_deltas`.

### Radar discrepancy found during integration

The extra [frame comparison](../../tools/campaign_parity/frames.py) on
`7e6160c` against `d899a38` found a difference at byte 186564 of the first
seat 0 RGBA frame. The deterministic fixture starts with a yard selection
at (22,21), moves unit 0 and samples tick 1 at display clock 3. The pixel
was 24 ff b6 ff in the reference and 00 da 91 ff in the candidate (hex).
A missing map disclosure returned a constant radar color instead of the
opaque fog graphic supplied by the display pass. Commit `41c91cc` retains
the fog graphic without looking up hidden terrain. The hidden-health test
now compares all 4,096 radar samples with the legacy local renderer.

The comparison was repeated with the fix. All ten frames and associated
observations matched. The final run was still processing main when the fix
was made. The candidate copy was checked against the corrected source
before native comparisons finished. The 207 targeted tests, source inventory,
graphical build, public provenance and workspace were rerun after correction.

## What was compared

Every full row had zero differences across 1,456 native files, including
30,450 actor visits and 3,210 polls in ten host transitions. The stage 00
[observer](../../tools/campaign_parity/run.py) covers the two authored
120-tick starts, eight opening ticks for each of 27 stock missions, saves,
market rows, production, actor retries and host interactions. Chromium
independently matched 120 authored and 216 stock ticks plus order vectors.
The native host probes exercise pause, speed, branching, defeat, victory,
credits and recovery. There is no claim of browser coverage for those
host transitions. The replay tests include the dropped command and extra
random draw controls and the uninstrumented observation check.

Each [paired seat run](../../tools/campaign_parity/seats.rs) compared 151 host
states and 453 seat observations with nine identical receipts. This includes
duplicates, a rejected handle at tick 2, snapshot replacement at tick 75 and
a stop at tick 76. The two injected differences were detected at tick 1
in seat 0 acceptance and seat 1 marker data. Stage 00 repeated the reference.
For stage 08, `python3 -B tools/campaign_parity/frames.py` additionally
compared ten full RGBA frames with radar and ten sets of panel cards,
selection and cue records to the pin. The observer in `41c91cc` uses
`two_renderers_blind_refresh_and_revoked_contacts` from `41c91cc` and
the same test on the reference, including contact loss and reappearance.

The stock [reload probe](../../tools/campaign_parity/stock.rs) also
resumed the main save for ticks 13–32 before and after a 24-step match
with a bot, two surrenders and a terminal check on the candidate.

In `7e6160c`, the session lifecycle test saves a paused campaign, runs a
three-player match including refresh, disconnect, resume, surrender,
replay seek and rematch, then reloads using the same assets. The income
sentinel survives and re-encoding matches the original bytes.
`all_house_assignments_share_limits_and_keep_their_own_technology` covers
two and three seats and starting rotations. `bot_builds_from_an_ordinary_yard`
covers bot production. The load fixture exercises the rotating first seat
in Authority::step on every tick. The accelerated qualification tests
`load` and `bandwidth` passed at 00 and 08. The load test uses both speeds
with simulated RTT/loss pairs of 5/0, 80/1 and 180/3.

## Release measurements

[full_roster_load](../../tools/campaign_parity/load.rs), introduced in
`60ea7dd` and extended in `4d28b08`, uses 60 units and three issuers.
All 12 authority runs per measured stage completed 660 ticks with 660
completed passes and 660 accepted receipts per seat, no rejections.
Each table cell gives the three runs in order. Durations are microseconds,
with 60 warm-up and 600 measured ticks per run. Reference and candidate
alternate within each speed. Misses count individual intervals over budget.

| Stage | Interval (ms) | Build | Mean | p95 | Peak | Misses |
| --- | ---: | --- | --- | --- | --- | --- |
| 00 | 16 | pin | 1421.14 / 1219.98 / 1062.27 | 1782 / 1500 / 1234 | 3090 / 1987 / 1529 | 0 / 0 / 0 |
| 00 | 16 | candidate | 1295.33 / 1195.56 / 1010.38 | 1635 / 1450 / 1131 | 1957 / 2500 / 1439 | 0 / 0 / 0 |
| 00 | 20 | pin | 1021.96 / 1227.21 / 1077.78 | 1194 / 1508 / 1218 | 1833 / 1996 / 1455 | 0 / 0 / 0 |
| 00 | 20 | candidate | 1030.08 / 1184.03 / 1173.66 | 1227 / 1441 / 1362 | 1748 / 1860 / 1901 | 0 / 0 / 0 |
| 01 | 16 | pin | 932.79 / 989.20 / 1054.08 | 1023 / 1068 / 1170 | 1150 / 1607 / 1323 | 0 / 0 / 0 |
| 01 | 16 | candidate | 789.80 / 1130.65 / 1123.26 | 891 / 1195 / 1215 | 977 / 1389 / 1394 | 0 / 0 / 0 |
| 01 | 20 | pin | 1123.45 / 991.04 / 1098.76 | 1214 / 1056 / 1190 | 1642 / 1138 / 1344 | 0 / 0 / 0 |
| 01 | 20 | candidate | 1121.18 / 1086.52 / 990.72 | 1197 / 1230 / 1050 | 1290 / 3456 / 1272 | 0 / 0 / 0 |
| 04 | 16 | pin | 775.27 / 859.63 / 836.03 | 873 / 891 / 899 | 903 / 1004 / 971 | 0 / 0 / 0 |
| 04 | 16 | candidate | 769.40 / 837.34 / 836.14 | 866 / 881 / 896 | 4780 / 961 / 1065 | 0 / 0 / 0 |
| 04 | 20 | pin | 758.87 / 843.36 / 790.64 | 795 / 882 / 863 | 892 / 1000 / 988 | 0 / 0 / 0 |
| 04 | 20 | candidate | 845.14 / 827.01 / 820.10 | 887 / 884 / 883 | 989 / 1009 / 1158 | 0 / 0 / 0 |
| 05 | 16 | pin | 580.62 / 687.71 / 694.61 | 659 / 725 / 728 | 949 / 1189 / 3136 | 0 / 0 / 0 |
| 05 | 16 | candidate | 638.20 / 681.36 / 670.01 | 704 / 716 / 714 | 761 / 772 / 788 | 0 / 0 / 0 |
| 05 | 20 | pin | 672.89 / 653.17 / 667.65 | 721 / 690 / 717 | 759 / 769 / 747 | 0 / 0 / 0 |
| 05 | 20 | candidate | 664.25 / 660.02 / 671.54 | 713 / 716 / 715 | 756 / 1226 / 1030 | 0 / 0 / 0 |
| 08 | 16 | pin | 992.78 / 1116.13 / 1046.08 | 1088 / 1289 / 1181 | 1317 / 1433 / 1365 | 0 / 0 / 0 |
| 08 | 16 | candidate | 977.58 / 1127.30 / 1133.28 | 1055 / 1221 / 1276 | 1216 / 1335 / 1549 | 0 / 0 / 0 |
| 08 | 20 | pin | 1091.59 / 1043.36 / 1385.22 | 1221 / 1186 / 1977 | 1950 / 1451 / 4860 | 0 / 0 / 0 |
| 08 | 20 | candidate | 1200.51 / 1169.06 / 1152.71 | 1304 / 1346 / 1335 | 13722 / 1690 / 2014 | 0 / 0 / 0 |

The separate stage 08 display runs time one SeatScene sync per player and
tick including warm-up. Rebuild counts exclude the three initial constructors.
Total rebuild time includes the entire sync that triggered each construction.
Rendering and transport are outside these timings.

| Interval (ms) | Build | Updates | Rebuilds | Rebuild total (µs) | Mean (µs) | p95 (µs) | Peak (µs) |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 16 | pin | 1980 | 0 | 0 | 114.24 | 139 | 222 |
| 16 | candidate | 1980 | 0 | 0 | 171.00 | 202 | 355 |
| 20 | pin | 1980 | 0 | 0 | 109.10 | 126 | 206 |
| 20 | candidate | 1980 | 0 | 0 | 181.95 | 233 | 651 |


### Follow-up on display time

The initial display comparison above used `41c91cc`. Two ordered-map
lookups per radar sample duplicated work already done when populating the
frame. Commit `c1bb092` uses frame-local indices and resolves the owner
from the disclosed handle only on occupied cells. The authority is unchanged.
A targeted repeat used the same release fixture with LOAD_DISPLAY=1 and
LOAD_SPEED set to fast or normal. Each speed ran three rounds in the order
pin, initial candidate, optimized candidate. Every round covered 1,980 syncs
and zero rebuilds per build. The stable roster cannot establish the cost of a
nonzero rebuild. These figures describe the repeat on the same machine.
Compare builds within the same series because absolute timings varied.

| Speed | Build | Three mean sync times (µs) | Average (µs) | Three p95 times (µs) |
| --- | --- | --- | ---: | --- |
| fast | `d899a38` | 193.81 / 196.27 / 213.93 | 201.34 | 287 / 275 / 319 |
| fast | `41c91cc` | 367.52 / 290.86 / 361.90 | 340.09 | 512 / 393 / 500 |
| fast | `c1bb092` | 252.21 / 174.34 / 209.27 | 211.94 | 357 / 253 / 282 |
| normal | `d899a38` | 164.23 / 162.90 / 143.54 | 156.89 | 221 / 219 / 204 |
| normal | `41c91cc` | 248.01 / 226.91 / 258.78 | 244.57 | 335 / 292 / 358 |
| normal | `c1bb092` | 182.35 / 142.38 / 159.19 | 161.31 | 268 / 185 / 219 |

The optimized display passed the 207-test selection, source inventory,
graphical check and the independent ten-frame comparison. No second full
run followed this UI change. The release authority means for the earlier
integrated comparison were 1.079 ms at 16 ms and 1.174 ms at 20 ms,
against 1.052 and 1.173 ms on the pin. No interval was missed.
The normal-speed candidate peak was 13.722 ms in one run.

## Limits of the evidence

The standard workspace selection skipped 57 ignored tests. Separate runs
include the three ignored world network cases and the two accelerated
qualification tests. Live relay, external crossplay and exhaustive stock
playthroughs are outside these offline results. The paired fixture does
not compare every order, every bot choice or every pending-window and
reconnect combination. Hidden-health equality covers a specific authored
scene. Other hidden mutations, receipt streams and arbitrary saves remain
unverified. No complete adjacent revision trace matrix was collected. The focused cases, fixed references
and negative controls are the basis of the comparisons above.
