---
id: "202612301416-VW7FA1"
title: "Evaluate retained terrain scrolling on native and WebAssembly"
result_summary: "Verified K0 through K5 with native and web release comparisons, device recovery, paired timing and final tests. See performance-scrolling.md."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 10
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-30T14:16:19.969Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-30T15:38:34.328Z"
  updated_by: "CODER"
  note: "Verified K0 through K5 with native and web release comparisons, device recovery, paired timing and final tests. See performance-scrolling.md."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-30T15:38:31.530Z"
  updated_by: "EVALUATOR"
  note: "Verified K0 through K5 with native and web release comparisons, device recovery, paired timing and final tests. See performance-scrolling.md."
  evaluated_sha: "7c58a44537c84f86cd667a886f89e840bd046582"
  blueprint_digest: "b35918632fb3e0178eff07c4aefe49153e4111af58cdcf80142a493b31ff72d1"
  evidence_refs:
    - ".agentplane/tasks/202612301416-VW7FA1/README.md"
    - ".agentplane/tasks/202612301416-VW7FA1/quality/20261230-153831530-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612301416-VW7FA1/quality/20261230-153831530-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612301416-VW7FA1/quality/20261230-153831530-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612301416-VW7FA1/blueprint/resolved-snapshot.json"
    - "docs/specs/performance-scrolling.md"
  findings:
    - "Mixed scroll submissions fell from 76112 to 7945. Fixed extra stationary combat submissions and resize visits. Web resolve has a measured 8 to 12 microsecond cost in Combat and Fade. Tail outliers were order dependent. No GPU timings."
commit:
  hash: "7c58a44537c84f86cd667a886f89e840bd046582"
  message: "⚡ VW7FA1 code: K5 report paired scroll costs, release checks and remaining timing variation"
comments:
  -
    author: "CODER"
    body: "Start: Implement K0 measurement, K1 fixed origins, K2 static ring, K3 dirty cells, K4 recovery and K5 review sequentially with isolated local commits. Keep only verified improvements."
  -
    author: "CODER"
    body: "Verified: Verified K0 through K5 with native and web release comparisons, device recovery, paired timing and final tests. See performance-scrolling.md.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-30T14:16:20.594Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement K0 measurement, K1 fixed origins, K2 static ring, K3 dirty cells, K4 recovery and K5 review sequentially with isolated local commits. Keep only verified improvements."
  -
    type: "verify"
    at: "2026-12-30T15:38:30.099Z"
    author: "CODER"
    state: "ok"
    note: "Verified K0 through K5 with native and web release comparisons, device recovery, paired timing and final tests. See performance-scrolling.md."
  -
    type: "verify"
    at: "2026-12-30T15:38:34.328Z"
    author: "CODER"
    state: "ok"
    note: "Verified K0 through K5 with native and web release comparisons, device recovery, paired timing and final tests. See performance-scrolling.md."
  -
    type: "status"
    at: "2026-12-30T15:38:34.416Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Verified K0 through K5 with native and web release comparisons, device recovery, paired timing and final tests. See performance-scrolling.md.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-30T15:38:34.417Z"
doc_updated_by: "CODER"
description: "Implement K0 measurement, K1 fixed origins, K2 static ring, K3 dirty cells, K4 recovery and K5 review sequentially with isolated local commits. Keep only verified improvements."
sections:
  Summary: |-
    Evaluate retained terrain scrolling on native and WebAssembly

    Implement K0 measurement, K1 fixed origins, K2 static ring, K3 dirty cells, K4 recovery and K5 review sequentially with isolated local commits. Keep only verified improvements.
  Scope: |-
    - In scope: Implement K0 measurement, K1 fixed origins, K2 static ring, K3 dirty cells, K4 recovery and K5 review sequentially with isolated local commits. Keep only verified improvements.
    - Out of scope: unrelated refactors not required for "Evaluate retained terrain scrolling on native and WebAssembly".
  Plan: "Implement K0 measurement, K1 fixed origins, K2 static ring, K3 dirty cells, K4 recovery and K5 review sequentially with isolated local commits. Keep only verified improvements."
  Verify Steps: |-
    1. Measure warmed scrolling and compare pixels on native and Chromium against stable and full redraw for each stage.
    2. Verify changes, jumps, scale, invalidation and recovery. Record timings, limits and rollback.
    3. Run cargo test --locked -p openburseg --features graphical,test-support only at the end and resolve failures.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-30T15:38:30.099Z — VERIFY — ok

    By: CODER

    Note: Verified K0 through K5 with native and web release comparisons, device recovery, paired timing and final tests. See performance-scrolling.md.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T15:38:29.815Z, excerpt_hash=sha256:87e52d03743ff58f6bd15ed97675822b316db65cd9cee501ee596756d8d660c7

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612301416-VW7FA1/blueprint/resolved-snapshot.json
    - old_digest: b35918632fb3e0178eff07c4aefe49153e4111af58cdcf80142a493b31ff72d1
    - current_digest: b35918632fb3e0178eff07c4aefe49153e4111af58cdcf80142a493b31ff72d1
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612301416-VW7FA1

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612301416-VW7FA1
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-30T15:38:34.328Z — VERIFY — ok

    By: CODER

    Note: Verified K0 through K5 with native and web release comparisons, device recovery, paired timing and final tests. See performance-scrolling.md.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T15:38:30.150Z, excerpt_hash=sha256:87e52d03743ff58f6bd15ed97675822b316db65cd9cee501ee596756d8d660c7

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612301416-VW7FA1/blueprint/resolved-snapshot.json
    - old_digest: b35918632fb3e0178eff07c4aefe49153e4111af58cdcf80142a493b31ff72d1
    - current_digest: b35918632fb3e0178eff07c4aefe49153e4111af58cdcf80142a493b31ff72d1
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612301416-VW7FA1

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612301416-VW7FA1 --result verified-202612301416-VW7FA1 --commit 1c0745cbb78b76ac94cd2aa5ea28335f8199be85
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: "Command: bash target/perf/check.sh f64619f trace edge route. Result: pass. Evidence: 92883 matching records per backend against v0.5.0. Scope: release and dev. Command: python3 -B target/perf/kfinaltime.py. Result: pass. Evidence: two five-run series per build and target plus independent full redraws in scroll and dirty. Scope: mixed scroll, tile edits and R1 to R3. Command: bash target/perf/kverify. Result: pass. Evidence: native and WebGL audits completed with 24 recovery and 126 layer comparisons each. Scope: seams, resizes, source changes and recovery. Command: cargo test --locked -p openburseg --features graphical,test-support. Result: pass. Evidence: 1045 top-level passes, 18 ignored. Scope: final suite. Command: cargo test --locked --features graphical,test-support --example render_audit. Result: pass. Evidence: 13 passed. Scope: renderer."
id_source: "generated"
---
## Summary

Evaluate retained terrain scrolling on native and WebAssembly

Implement K0 measurement, K1 fixed origins, K2 static ring, K3 dirty cells, K4 recovery and K5 review sequentially with isolated local commits. Keep only verified improvements.

## Scope

- In scope: Implement K0 measurement, K1 fixed origins, K2 static ring, K3 dirty cells, K4 recovery and K5 review sequentially with isolated local commits. Keep only verified improvements.
- Out of scope: unrelated refactors not required for "Evaluate retained terrain scrolling on native and WebAssembly".

## Plan

Implement K0 measurement, K1 fixed origins, K2 static ring, K3 dirty cells, K4 recovery and K5 review sequentially with isolated local commits. Keep only verified improvements.

## Verify Steps

1. Measure warmed scrolling and compare pixels on native and Chromium against stable and full redraw for each stage.
2. Verify changes, jumps, scale, invalidation and recovery. Record timings, limits and rollback.
3. Run cargo test --locked -p openburseg --features graphical,test-support only at the end and resolve failures.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-30T15:38:30.099Z — VERIFY — ok

By: CODER

Note: Verified K0 through K5 with native and web release comparisons, device recovery, paired timing and final tests. See performance-scrolling.md.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T15:38:29.815Z, excerpt_hash=sha256:87e52d03743ff58f6bd15ed97675822b316db65cd9cee501ee596756d8d660c7

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612301416-VW7FA1/blueprint/resolved-snapshot.json
- old_digest: b35918632fb3e0178eff07c4aefe49153e4111af58cdcf80142a493b31ff72d1
- current_digest: b35918632fb3e0178eff07c4aefe49153e4111af58cdcf80142a493b31ff72d1
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612301416-VW7FA1

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612301416-VW7FA1
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-30T15:38:34.328Z — VERIFY — ok

By: CODER

Note: Verified K0 through K5 with native and web release comparisons, device recovery, paired timing and final tests. See performance-scrolling.md.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T15:38:30.150Z, excerpt_hash=sha256:87e52d03743ff58f6bd15ed97675822b316db65cd9cee501ee596756d8d660c7

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612301416-VW7FA1/blueprint/resolved-snapshot.json
- old_digest: b35918632fb3e0178eff07c4aefe49153e4111af58cdcf80142a493b31ff72d1
- current_digest: b35918632fb3e0178eff07c4aefe49153e4111af58cdcf80142a493b31ff72d1
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612301416-VW7FA1

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612301416-VW7FA1 --result verified-202612301416-VW7FA1 --commit 1c0745cbb78b76ac94cd2aa5ea28335f8199be85
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

Command: bash target/perf/check.sh f64619f trace edge route. Result: pass. Evidence: 92883 matching records per backend against v0.5.0. Scope: release and dev. Command: python3 -B target/perf/kfinaltime.py. Result: pass. Evidence: two five-run series per build and target plus independent full redraws in scroll and dirty. Scope: mixed scroll, tile edits and R1 to R3. Command: bash target/perf/kverify. Result: pass. Evidence: native and WebGL audits completed with 24 recovery and 126 layer comparisons each. Scope: seams, resizes, source changes and recovery. Command: cargo test --locked -p openburseg --features graphical,test-support. Result: pass. Evidence: 1045 top-level passes, 18 ignored. Scope: final suite. Command: cargo test --locked --features graphical,test-support --example render_audit. Result: pass. Evidence: 13 passed. Scope: renderer.
