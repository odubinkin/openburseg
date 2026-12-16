---
id: "202612160839-733P4Q"
title: "Simplify equivalent mission and presentation arithmetic"
result_summary: "Simplified equivalent fixed-point, distance, orientation, cargo and campaign time calculations."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 9
origin:
  system: "manual"
depends_on:
  - "202612160839-P6N2RD"
tags:
  - "code"
  - "refactoring-02"
verify:
  - "Run exhaustive synthetic equivalence comparisons, boundary and spending lifecycle tests, per-change replays, and isolated performance measurements."
  - "python3 tools/test_coverage.py full --offline"
  - "python3 tools/test_coverage.py public --offline --browser"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T09:30:50.014Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T09:57:35.260Z"
  updated_by: "CODER"
  note: "Integer edge and exhaustive comparisons, all factory visits, release kernel checks and native replay checkpoints passed. Source checker, workspace, graphical host, ignored extractor, data-free public browser and complete local suite passed; the optimized instrumented run passed 692 library and 81 graphical tests. LLVM reported 39 mismatched function counters in the optimized coverage report."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T09:57:35.745Z"
  updated_by: "EVALUATOR"
  note: "Exact arithmetic and production behavior confirmed in focused and full tests."
  evaluated_sha: "307bccde6c4dcc33b49de7234453a6bca2d0e8ba"
  blueprint_digest: "b255deb191388deb31e340e04a60bc419ab34d756900f8a3f6f543e4fe5f40ec"
  evidence_refs:
    - ".agentplane/tasks/202612160839-733P4Q/README.md"
    - ".agentplane/tasks/202612160839-733P4Q/quality/20261216-095735745-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160839-733P4Q/quality/20261216-095735745-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160839-733P4Q/quality/20261216-095735745-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160839-733P4Q/blueprint/resolved-snapshot.json"
    - "307bccde6c4d; exhaustive boundary tests; native replay; warmed kernel observations; full suite and browser smoke"
  findings:
    - "Health and production keep coordinated upward divisor reduction and word carry. Native timings are isolated and unchanged logical inputs match; the stable coverage result here is the test outcome rather than the optimized LLVM percentage."
commit:
  hash: "307bccde6c4dcc33b49de7234453a6bca2d0e8ba"
  message: "🧩 733P4Q code: simplify exact integer arithmetic and preserve word rounding"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: Integer boundaries, per-credit production, native replay and the complete local and public suite passed."
events:
  -
    type: "status"
    at: "2026-12-16T09:45:17.555Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T09:57:35.260Z"
    author: "CODER"
    state: "ok"
    note: "Integer edge and exhaustive comparisons, all factory visits, release kernel checks and native replay checkpoints passed. Source checker, workspace, graphical host, ignored extractor, data-free public browser and complete local suite passed; the optimized instrumented run passed 692 library and 81 graphical tests. LLVM reported 39 mismatched function counters in the optimized coverage report."
  -
    type: "status"
    at: "2026-12-16T09:57:38.440Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Integer boundaries, per-credit production, native replay and the complete local and public suite passed."
doc_version: 3
doc_updated_at: "2026-12-16T09:57:38.440Z"
doc_updated_by: "CODER"
description: "Independently verify and simplify fixed-point health and production credit scaling, cargo HUD scaling, distinct cell distances, orientation advance and campaign elapsed time. Preserve spending, wrapping, legacy overflow and signed deadlines."
sections:
  Summary: |-
    Simplify equivalent mission and presentation arithmetic

    Independently verify and simplify fixed-point health and production credit scaling, cargo HUD scaling, distinct cell distances, orientation advance and campaign elapsed time. Preserve spending, wrapping, legacy overflow and signed deadlines.
  Scope: |-
    - In scope: Independently verify and simplify fixed-point health and production credit scaling, cargo HUD scaling, distinct cell distances, orientation advance and campaign elapsed time. Preserve spending, wrapping, legacy overflow and signed deadlines.
    - Out of scope: unrelated refactors not required for "Simplify equivalent mission and presentation arithmetic".
  Plan: "Port the arithmetic equivalence models and make small isolated changes for fixed-point health and production, cargo HUD, distance rounding, orientation and campaign elapsed time. Preserve all existing narrowing, wrapping and legacy saturation behavior."
  Verify Steps: |-
    1. Verify fixed-point health and production across shift boundaries and the debit lifecycle. Verify cargo and cell scaling, shortest orientation advances and the campaign conversion with independently authored edge and exhaustive tests.
    2. Compare native mission checkpoints between each atomic arithmetic change. Preserve production spending, midpoint flooring and deadline arithmetic. Verify isolated operations separately and report the measured spread.
    3. Run the source checker, Rust workspace, graphical host, public browser, ignored extractor and full local suites after the arithmetic milestone.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T09:57:35.260Z — VERIFY — ok

    By: CODER

    Note: Integer edge and exhaustive comparisons, all factory visits, release kernel checks and native replay checkpoints passed. Source checker, workspace, graphical host, ignored extractor, data-free public browser and complete local suite passed; the optimized instrumented run passed 692 library and 81 graphical tests. LLVM reported 39 mismatched function counters in the optimized coverage report.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T09:54:42.242Z, excerpt_hash=sha256:a13de28ee12bb5b400dcab6737073efcca1eff8ba58b5eb7b02c028a22b9beca

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160839-733P4Q/blueprint/resolved-snapshot.json
    - old_digest: b255deb191388deb31e340e04a60bc419ab34d756900f8a3f6f543e4fe5f40ec
    - current_digest: b255deb191388deb31e340e04a60bc419ab34d756900f8a3f6f543e4fe5f40ec
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160839-733P4Q

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160839-733P4Q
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
    Equivalence: the synthetic reference halving loop matched all 1,114,112 health pairs; factory visits matched per-visit work, wrapped charge and retained fractional carry at eight independent reduction boundaries, with full and damaged player/AI factories and credit-block/restart checks. All 65,536 cell and heading pairs, signed cargo boundary balances, and both campaign rates through overflow matched the previous behavior. The native mission checkpoints passed before and after each arithmetic group.

    Timing: Apple M1, arm64 macOS, rustc 1.91.0, optimized release library and opt-level 3 probe, 8,192 generated inputs and 256 iterations per run. Nine alternated measurements after two warm-ups, checksums equal. In the final PAL loop, fixed-point division medians were 5.988 to 2.075 ns/call (ranges 5.900–6.042 and 2.073–2.172); elapsed conversion 3.181 to 2.111 (3.175–3.192 and 2.108–2.472). In the NTSC loop elapsed conversion was 3.200 to 2.123 (3.187–3.213 and 2.107–2.138). The short distance and orientation readings varied with code layout between runs, so no project-level performance inference was made. No gameplay or browser timing claim. An initial factory reference missed wrapped carry into a word, and passed against the unchanged production code after encoding that wrap. The source and test fixtures are authored or arithmetic boundary cases.
id_source: "generated"
---
## Summary

Simplify equivalent mission and presentation arithmetic

Independently verify and simplify fixed-point health and production credit scaling, cargo HUD scaling, distinct cell distances, orientation advance and campaign elapsed time. Preserve spending, wrapping, legacy overflow and signed deadlines.

## Scope

- In scope: Independently verify and simplify fixed-point health and production credit scaling, cargo HUD scaling, distinct cell distances, orientation advance and campaign elapsed time. Preserve spending, wrapping, legacy overflow and signed deadlines.
- Out of scope: unrelated refactors not required for "Simplify equivalent mission and presentation arithmetic".

## Plan

Port the arithmetic equivalence models and make small isolated changes for fixed-point health and production, cargo HUD, distance rounding, orientation and campaign elapsed time. Preserve all existing narrowing, wrapping and legacy saturation behavior.

## Verify Steps

1. Verify fixed-point health and production across shift boundaries and the debit lifecycle. Verify cargo and cell scaling, shortest orientation advances and the campaign conversion with independently authored edge and exhaustive tests.
2. Compare native mission checkpoints between each atomic arithmetic change. Preserve production spending, midpoint flooring and deadline arithmetic. Verify isolated operations separately and report the measured spread.
3. Run the source checker, Rust workspace, graphical host, public browser, ignored extractor and full local suites after the arithmetic milestone.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T09:57:35.260Z — VERIFY — ok

By: CODER

Note: Integer edge and exhaustive comparisons, all factory visits, release kernel checks and native replay checkpoints passed. Source checker, workspace, graphical host, ignored extractor, data-free public browser and complete local suite passed; the optimized instrumented run passed 692 library and 81 graphical tests. LLVM reported 39 mismatched function counters in the optimized coverage report.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T09:54:42.242Z, excerpt_hash=sha256:a13de28ee12bb5b400dcab6737073efcca1eff8ba58b5eb7b02c028a22b9beca

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160839-733P4Q/blueprint/resolved-snapshot.json
- old_digest: b255deb191388deb31e340e04a60bc419ab34d756900f8a3f6f543e4fe5f40ec
- current_digest: b255deb191388deb31e340e04a60bc419ab34d756900f8a3f6f543e4fe5f40ec
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160839-733P4Q

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160839-733P4Q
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

Equivalence: the synthetic reference halving loop matched all 1,114,112 health pairs; factory visits matched per-visit work, wrapped charge and retained fractional carry at eight independent reduction boundaries, with full and damaged player/AI factories and credit-block/restart checks. All 65,536 cell and heading pairs, signed cargo boundary balances, and both campaign rates through overflow matched the previous behavior. The native mission checkpoints passed before and after each arithmetic group.

Timing: Apple M1, arm64 macOS, rustc 1.91.0, optimized release library and opt-level 3 probe, 8,192 generated inputs and 256 iterations per run. Nine alternated measurements after two warm-ups, checksums equal. In the final PAL loop, fixed-point division medians were 5.988 to 2.075 ns/call (ranges 5.900–6.042 and 2.073–2.172); elapsed conversion 3.181 to 2.111 (3.175–3.192 and 2.108–2.472). In the NTSC loop elapsed conversion was 3.200 to 2.123 (3.187–3.213 and 2.107–2.138). The short distance and orientation readings varied with code layout between runs, so no project-level performance inference was made. No gameplay or browser timing claim. An initial factory reference missed wrapped carry into a word, and passed against the unchanged production code after encoding that wrap. The source and test fixtures are authored or arithmetic boundary cases.
