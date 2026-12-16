---
id: "202612160839-0VXNFJ"
title: "Measure map and actor history copying"
result_summary: "Shared map payloads independently and limited actor page detachment to matching BUILD operands."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 9
origin:
  system: "manual"
depends_on:
  - "202612160839-MP911F"
tags:
  - "code"
  - "refactoring-02"
verify:
  - "Check map sharing, actor history and rollback against the native reference. Measure native and WASM timings separately."
  - "python3 tools/test_coverage.py public --offline --browser"
  - "python3 tools/test_coverage.py full --offline"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T09:50:33.851Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T10:21:37.227Z"
  updated_by: "CODER"
  note: "Read-only and rollback snapshot fixtures, selective actor page detachment and native replay passed. Separate timing and counter experiments repeated the 90,000-tick history workload and varied retirement and live counts independently. The source checker, Rust workspace and graphical tests, ignored extractor, public browser and full local suite passed with 698 library and 81 host tests and both smoke runs."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T10:21:54.186Z"
  updated_by: "EVALUATOR"
  note: "Shared terrain payloads preserve observable state and materially reduce read-only copies."
  evaluated_sha: "6297973ed797c10ce81958d2f0afc25094b551d0"
  blueprint_digest: "0bf85a0545a5222e1c9a75b4d94cee9ff52aae688126b0d4bcaa530d735504dc"
  evidence_refs:
    - ".agentplane/tasks/202612160839-0VXNFJ/README.md"
    - ".agentplane/tasks/202612160839-0VXNFJ/quality/20261216-102154186-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160839-0VXNFJ/quality/20261216-102154186-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160839-0VXNFJ/quality/20261216-102154186-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160839-0VXNFJ/blueprint/resolved-snapshot.json"
    - "56f1b8327a0e; targeted map and admission tests; five paired native measurements; phase counters; complete suite and browser smoke"
  findings:
    - "Measured history slopes remain in record scans and page-directory references. Release timing ranges overlap and no effect on browser frame delivery is inferred. Broad reveals, occupancy aliases and rollback preserve their original semantics."
commit:
  hash: "6297973ed797c10ce81958d2f0afc25094b551d0"
  message: "🧩 0VXNFJ task: persist measured terrain sharing verification"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: Snapshot sharing, rollback, native replay, native profiles and the complete test suite passed. Implementation: 56f1b8327a0e."
events:
  -
    type: "status"
    at: "2026-12-16T10:06:51.877Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T10:21:37.227Z"
    author: "CODER"
    state: "ok"
    note: "Read-only and rollback snapshot fixtures, selective actor page detachment and native replay passed. Separate timing and counter experiments repeated the 90,000-tick history workload and varied retirement and live counts independently. The source checker, Rust workspace and graphical tests, ignored extractor, public browser and full local suite passed with 698 library and 81 host tests and both smoke runs."
  -
    type: "status"
    at: "2026-12-16T10:22:08.673Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Snapshot sharing, rollback, native replay, native profiles and the complete test suite passed. Implementation: 56f1b8327a0e."
doc_version: 3
doc_updated_at: "2026-12-16T10:22:08.674Z"
doc_updated_by: "CODER"
description: "Separate map payload copies, actor page detachments, setup data, and retained history under success and abort. Trial map copy-on-write if material, narrow admission rebinding to matching records, and benchmark release scans separately."
sections:
  Summary: |-
    Measure map and actor history copying

    Separate map payload copies, actor page detachments, setup data, and retained history under success and abort. Trial map copy-on-write if material, narrow admission rebinding to matching records, and benchmark release scans separately.
  Scope: |-
    - In scope: Separate map payload copies, actor page detachments, setup data, and retained history under success and abort. Trial map copy-on-write if material, narrow admission rebinding to matching records, and benchmark release scans separately.
    - Out of scope: unrelated refactors not required for "Measure map and actor history copying".
  Plan: |-
    1. Profile remaining fixed map copies and actor history separately after the transaction task.
    2. Trial independent copy-on-write map layers and narrow admission rebinding after identifying actual writes and candidate page detachments.
    3. Verify read-only, commit and rollback paths and record fixed and history-dependent costs separately.
  Verify Steps: |-
    1. Measure fixed map payload copying and retained history separately. Vary retired count at fixed live population and live population at fixed history. Count transactions, map copies, dirty cells, actor page directory copies, detached pages and records visited. Record release scans and aborted trials separately.
    2. For a material fixed map cost, share cells and restoration independently with copy-on-write while keeping the slice API. Require zero payload copies for reads and unchanged publication and rollback for single writes, broad reveals and shared markers. Limit building operand rebinding to affected allocated actors with retained cargo and vacancy exercised.
    3. Compare native reference digests and run the source checker, workspace, graphical host, ignored extractor, public browser and full local suite. Report residual timing spread before considering further storage changes.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T10:21:37.227Z — VERIFY — ok

    By: CODER

    Note: Read-only and rollback snapshot fixtures, selective actor page detachment and native replay passed. Separate timing and counter experiments repeated the 90,000-tick history workload and varied retirement and live counts independently. The source checker, Rust workspace and graphical tests, ignored extractor, public browser and full local suite passed with 698 library and 81 host tests and both smoke runs.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T10:14:09.814Z, excerpt_hash=sha256:d5a9f599f56c19bfa67e6f18cffe766127c050154ea85cb13156e8392958d5c1

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160839-0VXNFJ/blueprint/resolved-snapshot.json
    - old_digest: 0bf85a0545a5222e1c9a75b4d94cee9ff52aae688126b0d4bcaa530d735504dc
    - current_digest: 0bf85a0545a5222e1c9a75b4d94cee9ff52aae688126b0d4bcaa530d735504dc
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160839-0VXNFJ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160839-0VXNFJ
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: |-
    Five alternated arm64 macOS release runs followed two warm-ups on Apple M1 and rustc 1.91.0. The mission generator and logical seeds were fixed across versions. The isolated clone probe used stages 1 and 9, batches of 4,096, and one target-clearing write in the separate mutation case. Stage 1 map-only clone fell from 5.842 µs [5.363, 10.189] to 0.510 [0.501, 0.920]; stage 9 from 8.136 [7.272, 12.727] to 1.917 [1.895, 3.812]. One-write whole-world ranges overlapped. Stage is a content variable, not a model of aging.

    In a local 90,000-tick churn run with eight retained actors and one create/release each eight ticks, wall medians were 2.775 s [2.757, 7.157] and 1.932 [1.731, 3.416]. Actor p95 went from 24.291 to 5.792 µs in the first 5,000 ticks and 47.041 to 34.666 µs in the last 5,000. Last-window p95 run ranges overlapped. Peak RSS medians were 15.734 and 15.375 MiB, with overlapping ranges. Release was timed separately and its late p95 medians of 39.209 and 40.875 µs have overlapping ranges. At 10,000 initially retired actors, release medians remained about 38–39 µs with eight live actors; with no initial history and one live actor they were 1.333 µs. The short eight-live profile and the long late window confirm that history scans remain material, independent of the fixed map clone.

    Verified exact native replay, read sharing, separate detach on marker changes, both layers changed on spice, broad reveal including contact order, and rollback of both terrain layers and RNG. The retained-building operand test uses two live actor pages separated by 32 retirements. A no-op rebind kept the original page, and a new resident detached the dependent page only. Native timing does not establish a browser frame gain.

    An independent untimed counter pass performed 256 observations per workload. Scheduler transactions by phase were 64 Teams, 128 Buildings, 198 Houses and 128 BuildingsAgain on both revisions. With eight live actors, both baseline payload layers detached in every transaction. The trial detached the terrain layer twice and the restoration layer zero times, with one net terrain cell changed and zero net restoration changes. The deliberate abort touched and copied one cell in each layer on both revisions and published neither. No actor page detached in the abort. At zero initial history, the ordinary eight-live pass copied 1,151 actor page references and detached 129 pages. At 10,000 initially retired actors, the same workload copied 163,025 references and still detached 129 pages. Matching predicates visited 6,896 records initially and 2,886,896 at high history, of which release used 848 and 320,848 visits. These counts are the measured matching passes, including repeated predicate evaluations. The one-live control had 1,038 page references and 4,880 predicate visits. A separate targeted admission test checked that read-only rebinding leaves even the actor page shared.
id_source: "generated"
---
## Summary

Measure map and actor history copying

Separate map payload copies, actor page detachments, setup data, and retained history under success and abort. Trial map copy-on-write if material, narrow admission rebinding to matching records, and benchmark release scans separately.

## Scope

- In scope: Separate map payload copies, actor page detachments, setup data, and retained history under success and abort. Trial map copy-on-write if material, narrow admission rebinding to matching records, and benchmark release scans separately.
- Out of scope: unrelated refactors not required for "Measure map and actor history copying".

## Plan

1. Profile remaining fixed map copies and actor history separately after the transaction task.
2. Trial independent copy-on-write map layers and narrow admission rebinding after identifying actual writes and candidate page detachments.
3. Verify read-only, commit and rollback paths and record fixed and history-dependent costs separately.

## Verify Steps

1. Measure fixed map payload copying and retained history separately. Vary retired count at fixed live population and live population at fixed history. Count transactions, map copies, dirty cells, actor page directory copies, detached pages and records visited. Record release scans and aborted trials separately.
2. For a material fixed map cost, share cells and restoration independently with copy-on-write while keeping the slice API. Require zero payload copies for reads and unchanged publication and rollback for single writes, broad reveals and shared markers. Limit building operand rebinding to affected allocated actors with retained cargo and vacancy exercised.
3. Compare native reference digests and run the source checker, workspace, graphical host, ignored extractor, public browser and full local suite. Report residual timing spread before considering further storage changes.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T10:21:37.227Z — VERIFY — ok

By: CODER

Note: Read-only and rollback snapshot fixtures, selective actor page detachment and native replay passed. Separate timing and counter experiments repeated the 90,000-tick history workload and varied retirement and live counts independently. The source checker, Rust workspace and graphical tests, ignored extractor, public browser and full local suite passed with 698 library and 81 host tests and both smoke runs.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T10:14:09.814Z, excerpt_hash=sha256:d5a9f599f56c19bfa67e6f18cffe766127c050154ea85cb13156e8392958d5c1

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160839-0VXNFJ/blueprint/resolved-snapshot.json
- old_digest: 0bf85a0545a5222e1c9a75b4d94cee9ff52aae688126b0d4bcaa530d735504dc
- current_digest: 0bf85a0545a5222e1c9a75b4d94cee9ff52aae688126b0d4bcaa530d735504dc
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160839-0VXNFJ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160839-0VXNFJ
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

Five alternated arm64 macOS release runs followed two warm-ups on Apple M1 and rustc 1.91.0. The mission generator and logical seeds were fixed across versions. The isolated clone probe used stages 1 and 9, batches of 4,096, and one target-clearing write in the separate mutation case. Stage 1 map-only clone fell from 5.842 µs [5.363, 10.189] to 0.510 [0.501, 0.920]; stage 9 from 8.136 [7.272, 12.727] to 1.917 [1.895, 3.812]. One-write whole-world ranges overlapped. Stage is a content variable, not a model of aging.

In a local 90,000-tick churn run with eight retained actors and one create/release each eight ticks, wall medians were 2.775 s [2.757, 7.157] and 1.932 [1.731, 3.416]. Actor p95 went from 24.291 to 5.792 µs in the first 5,000 ticks and 47.041 to 34.666 µs in the last 5,000. Last-window p95 run ranges overlapped. Peak RSS medians were 15.734 and 15.375 MiB, with overlapping ranges. Release was timed separately and its late p95 medians of 39.209 and 40.875 µs have overlapping ranges. At 10,000 initially retired actors, release medians remained about 38–39 µs with eight live actors; with no initial history and one live actor they were 1.333 µs. The short eight-live profile and the long late window confirm that history scans remain material, independent of the fixed map clone.

Verified exact native replay, read sharing, separate detach on marker changes, both layers changed on spice, broad reveal including contact order, and rollback of both terrain layers and RNG. The retained-building operand test uses two live actor pages separated by 32 retirements. A no-op rebind kept the original page, and a new resident detached the dependent page only. Native timing does not establish a browser frame gain.

An independent untimed counter pass performed 256 observations per workload. Scheduler transactions by phase were 64 Teams, 128 Buildings, 198 Houses and 128 BuildingsAgain on both revisions. With eight live actors, both baseline payload layers detached in every transaction. The trial detached the terrain layer twice and the restoration layer zero times, with one net terrain cell changed and zero net restoration changes. The deliberate abort touched and copied one cell in each layer on both revisions and published neither. No actor page detached in the abort. At zero initial history, the ordinary eight-live pass copied 1,151 actor page references and detached 129 pages. At 10,000 initially retired actors, the same workload copied 163,025 references and still detached 129 pages. Matching predicates visited 6,896 records initially and 2,886,896 at high history, of which release used 848 and 320,848 visits. These counts are the measured matching passes, including repeated predicate evaluations. The one-live control had 1,038 page references and 4,880 predicate visits. A separate targeted admission test checked that read-only rebinding leaves even the actor page shared.
