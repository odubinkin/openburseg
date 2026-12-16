---
id: "202612160606-EQAR93"
title: "Measure refactoring performance against the plan baseline"
result_summary: "Completed the comparative native and Chromium performance benchmark"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 10
origin:
  system: "manual"
depends_on:
  - "202612160555-A7WJV8"
tags:
  - "refactoring-01"
  - "research"
task_kind: "analysis"
mutation_scope: "none"
blueprint_request: "analysis.light"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T06:06:06.885Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T07:04:55.522Z"
  updated_by: "CODER"
  note: "All 60 graphical trials, 20 timed 90000-tick history trials, and four heap runs completed. All 24 history digests matched. The local summary records timing, memory, and effective cadence at each target."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T07:04:56.263Z"
  updated_by: "EVALUATOR"
  note: "Measured both revisions on native and Chromium with complete repeated trial evidence"
  evaluated_sha: "23ede518b23abd95e4161315b6251526afa162ff"
  blueprint_digest: "125a06eb3c9271d2a21e69c756a067626b831d9f84a2f10d1c750a56dacaf46c"
  evidence_refs:
    - ".agentplane/tasks/202612160606-EQAR93/README.md"
    - ".agentplane/tasks/202612160606-EQAR93/quality/20261216-070456263-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160606-EQAR93/quality/20261216-070456263-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160606-EQAR93/quality/20261216-070456263-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160606-EQAR93/blueprint/resolved-snapshot.json"
    - ".agentplane/tasks/202612160606-EQAR93/performance-report.md"
    - "target/refactoring-perf/results/summary.json"
    - "docs/specs/refactoring-01.md"
  findings:
    - "The short report distinguishes measured CPU work and effective delivery. The 120-rate workload completed on both targets and actual delivery was below that requested rate. Long-run outcomes matched."
commit:
  hash: "5e9accbf11fa42a32fbda1adcd8c108b6e5ef044"
  message: "🧩 EQAR93 task: record comparative performance measurements"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: all measured trials completed, matched the expected inputs and produced a checked local comparison with timing, memory and delivery limitations."
events:
  -
    type: "status"
    at: "2026-12-16T06:06:07.521Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T07:04:55.522Z"
    author: "CODER"
    state: "ok"
    note: "All 60 graphical trials, 20 timed 90000-tick history trials, and four heap runs completed. All 24 history digests matched. The local summary records timing, memory, and effective cadence at each target."
  -
    type: "status"
    at: "2026-12-16T07:04:59.532Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: all measured trials completed, matched the expected inputs and produced a checked local comparison with timing, memory and delivery limitations."
doc_version: 3
doc_updated_at: "2026-12-16T07:13:40.453Z"
doc_updated_by: "CODER"
description: "Run a 30-minute logical mission and comparative native and Chromium release measurements using isolated local archives and identical authored inputs."
sections:
  Summary: |-
    Measure refactoring performance against the plan baseline

    Run a 30-minute logical mission and comparative native and Chromium release measurements using isolated local archives and identical authored inputs.
  Scope: |-
    - In scope: Run a 30-minute logical mission and comparative native and Chromium release measurements using isolated local archives and identical authored inputs.
    - Out of scope: unrelated refactors not required for "Measure refactoring performance against the plan baseline".
  Plan: "Build isolated before and after snapshots. Run each 90,000-tick history scenario and the same graphical replay at 50, 60 and 120 presentations per second, repeat each case, and record measurements and limitations."
  Verify Steps: "Verify both snapshot hashes, identical inputs, all long-run tick counts and sample counts. Summarize early and late history costs and frame percentiles, report delivery constraints, and keep all raw assets and generated harnesses in the ignored target tree."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T07:04:55.522Z — VERIFY — ok

    By: CODER

    Note: All 60 graphical trials, 20 timed 90000-tick history trials, and four heap runs completed. All 24 history digests matched. The local summary records timing, memory, and effective cadence at each target.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T07:04:55.276Z, excerpt_hash=sha256:4915f44ecc4abc80688bf0fa90aa17aef424402da0a1f4210cbafc95fc7e146b

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160606-EQAR93/blueprint/resolved-snapshot.json
    - old_digest: 125a06eb3c9271d2a21e69c756a067626b831d9f84a2f10d1c750a56dacaf46c
    - current_digest: 125a06eb3c9271d2a21e69c756a067626b831d9f84a2f10d1c750a56dacaf46c
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160606-EQAR93

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160606-EQAR93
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
    Result: pass. The benchmark matrix completed against 24dd29b and 5749370 on Apple M1.

    Sources and commands:
    - python3 target/refactoring-perf/frame-matrix.py
    - python3 target/refactoring-perf/history-protocol.py
    - python3 target/refactoring-perf/summarize.py
    - [Performance report](performance-report.md)
    - Raw measurements are generated under the ignored `target/refactoring-perf/results/` directory as `summary.json` and `frame-samples.csv`.
    - Compared asset pack bytes, scripted frame inputs and history workload source across snapshots.

    Evidence:
    - 60 graphical trials, five trials per revision, target and requested rate. Native CPU p95 at 50, 60 and 120 improved from 5.48, 5.60 and 6.16 ms to 4.47, 3.74 and 5.30 ms. Chromium CPU p95 went from 2.81, 2.71 and 2.59 ms to 2.20, 2.15 and 1.76 ms.
    - 20 timed history trials and four separate heap trials. Each completed 90,000 ticks and 11,250 actor retirements with eight live units. All 24 ended with digest d698decf0127d7d4.
    - Last-window actor p95 went from 1326.42 to 42.75 microseconds native and from 1525 to 50 microseconds in Chromium. Peak native RSS went from 174.56 to 12.33 MiB. Peak WASM linear memory went from 22.62 to 12.75 MiB.

    Assumptions and limits:
    - The 30-minute workload runs in logical mission time, with authored allocation and retirement inputs.
    - The 120-rate scenario invoked a fixed 120-presentation logical schedule. Effective native cadence was 60.03 before and after on the 60 Hz display. Headless Chromium delivered median effective rates of 73.15 and 79.95.
    - Chromium frame-interval p99 at a 60 FPS target increased from 23.08 to 28.05 ms despite lower CPU work. Delivery timings represent this machine and headless browser.
    - Builds, raw data and benchmark sources are local under ignored target paths. No production code or proprietary data changed in the tracked checkout.

    Scope: RC performance comparison and task metadata only.
extensions:
  implementation_commit:
    hash: "23ede518b23abd95e4161315b6251526afa162ff"
    message: "🧩 EQAR93 task: persist canonical task artifacts"
id_source: "generated"
---
## Summary

Measure refactoring performance against the plan baseline

Run a 30-minute logical mission and comparative native and Chromium release measurements using isolated local archives and identical authored inputs.

## Scope

- In scope: Run a 30-minute logical mission and comparative native and Chromium release measurements using isolated local archives and identical authored inputs.
- Out of scope: unrelated refactors not required for "Measure refactoring performance against the plan baseline".

## Plan

Build isolated before and after snapshots. Run each 90,000-tick history scenario and the same graphical replay at 50, 60 and 120 presentations per second, repeat each case, and record measurements and limitations.

## Verify Steps

Verify both snapshot hashes, identical inputs, all long-run tick counts and sample counts. Summarize early and late history costs and frame percentiles, report delivery constraints, and keep all raw assets and generated harnesses in the ignored target tree.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T07:04:55.522Z — VERIFY — ok

By: CODER

Note: All 60 graphical trials, 20 timed 90000-tick history trials, and four heap runs completed. All 24 history digests matched. The local summary records timing, memory, and effective cadence at each target.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T07:04:55.276Z, excerpt_hash=sha256:4915f44ecc4abc80688bf0fa90aa17aef424402da0a1f4210cbafc95fc7e146b

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160606-EQAR93/blueprint/resolved-snapshot.json
- old_digest: 125a06eb3c9271d2a21e69c756a067626b831d9f84a2f10d1c750a56dacaf46c
- current_digest: 125a06eb3c9271d2a21e69c756a067626b831d9f84a2f10d1c750a56dacaf46c
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160606-EQAR93

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160606-EQAR93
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

Result: pass. The benchmark matrix completed against 24dd29b and 5749370 on Apple M1.

Sources and commands:
- python3 target/refactoring-perf/frame-matrix.py
- python3 target/refactoring-perf/history-protocol.py
- python3 target/refactoring-perf/summarize.py
- [Performance report](performance-report.md)
- Raw measurements are generated under the ignored `target/refactoring-perf/results/` directory as `summary.json` and `frame-samples.csv`.
- Compared asset pack bytes, scripted frame inputs and history workload source across snapshots.

Evidence:
- 60 graphical trials, five trials per revision, target and requested rate. Native CPU p95 at 50, 60 and 120 improved from 5.48, 5.60 and 6.16 ms to 4.47, 3.74 and 5.30 ms. Chromium CPU p95 went from 2.81, 2.71 and 2.59 ms to 2.20, 2.15 and 1.76 ms.
- 20 timed history trials and four separate heap trials. Each completed 90,000 ticks and 11,250 actor retirements with eight live units. All 24 ended with digest d698decf0127d7d4.
- Last-window actor p95 went from 1326.42 to 42.75 microseconds native and from 1525 to 50 microseconds in Chromium. Peak native RSS went from 174.56 to 12.33 MiB. Peak WASM linear memory went from 22.62 to 12.75 MiB.

Assumptions and limits:
- The 30-minute workload runs in logical mission time, with authored allocation and retirement inputs.
- The 120-rate scenario invoked a fixed 120-presentation logical schedule. Effective native cadence was 60.03 before and after on the 60 Hz display. Headless Chromium delivered median effective rates of 73.15 and 79.95.
- Chromium frame-interval p99 at a 60 FPS target increased from 23.08 to 28.05 ms despite lower CPU work. Delivery timings represent this machine and headless browser.
- Builds, raw data and benchmark sources are local under ignored target paths. No production code or proprietary data changed in the tracked checkout.

Scope: RC performance comparison and task metadata only.
