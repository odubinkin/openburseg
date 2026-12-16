---
id: "202612160839-7293RT"
title: "Extend the native mission replay reference"
result_summary: "Pinned native replay checkpoints and removed direct native-to-WASM state comparison from the specification"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 14
origin:
  system: "manual"
depends_on:
  - "202612160826-8V6P8G"
  - "202612160827-P63MG1"
tags:
  - "code"
  - "refactoring-02"
verify:
  - "Run the existing native replay tests with authored checkpoints, stream length checks and a deliberate extra draw."
  - "python3 tools/test_coverage.py public --offline --browser"
  - "python3 tools/test_coverage.py full --offline"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T09:25:01.949Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T09:36:23.445Z"
  updated_by: "CODER"
  note: "Both focused replay tests passed in debug and release. Native checkpoints bracket a scenario reload, the test detects an injected RNG draw at observation 13, and truncated and extended streams are rejected. Source check, workspace, graphical host, ignored extractor, public --browser and full offline suite passed. The full run included 685 library tests and 81 graphical host tests; Chromium completed pack retry, live mission, camera, Settings and FM/PCM checks. Policy routing, doctor and git diff --check passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T09:36:24.018Z"
  updated_by: "EVALUATOR"
  note: "Native replay checkpoints and revised WASM verification scope passed."
  evaluated_sha: "6e4bbdc2c08c2304cd9ece0c7075549e3e16f371"
  blueprint_digest: "e2fdc02a84899c7935fbd75e8d7f535d6d3729b6af9c24ff25440bb82a330f84"
  evidence_refs:
    - ".agentplane/tasks/202612160839-7293RT/README.md"
    - ".agentplane/tasks/202612160839-7293RT/quality/20261216-093624018-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160839-7293RT/quality/20261216-093624018-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160839-7293RT/quality/20261216-093624018-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160839-7293RT/blueprint/resolved-snapshot.json"
    - "cargo test --locked -p openburseg --lib replay_tests --release"
    - "python3 tools/test_coverage.py full --offline"
  findings:
    - "The reference is implemented in the existing scheduler tests, with deliberate divergence and stream length cases. The existing browser build and smoke checks passed without a separate comparison driver."
commit:
  hash: "6e4bbdc2c08c2304cd9ece0c7075549e3e16f371"
  message: "🧩 7293RT code: pin native replay checkpoints and retain existing WASM checks"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: native checkpoint comparison detects an extra draw and length mismatches; the existing browser and full test suite passed."
events:
  -
    type: "status"
    at: "2026-12-16T09:14:09.328Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T09:36:23.445Z"
    author: "CODER"
    state: "ok"
    note: "Both focused replay tests passed in debug and release. Native checkpoints bracket a scenario reload, the test detects an injected RNG draw at observation 13, and truncated and extended streams are rejected. Source check, workspace, graphical host, ignored extractor, public --browser and full offline suite passed. The full run included 685 library tests and 81 graphical host tests; Chromium completed pack retry, live mission, camera, Settings and FM/PCM checks. Policy routing, doctor and git diff --check passed."
  -
    type: "status"
    at: "2026-12-16T09:36:26.963Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: native checkpoint comparison detects an extra draw and length mismatches; the existing browser and full test suite passed."
doc_version: 3
doc_updated_at: "2026-12-16T09:36:26.964Z"
doc_updated_by: "CODER"
description: "Use the existing synthetic Rust replay tests to detect regressions between native revisions. Update the specification to keep the existing WASM build and browser checks and remove direct cross-target state comparison."
sections:
  Summary: "Pin a native synthetic replay reference in the existing scheduler tests and retain the existing WASM build and browser checks under the revised specification."
  Scope: "The existing native scheduler replay, compact authored comparisons, strict record counts and the corresponding text in docs/specs/refactoring-02.md."
  Plan: "Revise the specification and extend the existing native replay test. Keep the production build and browser verification entry points unchanged. Pin authored reference observations, compare counts before samples, and demonstrate detection of shortened, extended and deliberately altered streams."
  Verify Steps: |-
    1. The existing synthetic replay verifies the record count before pairing and rejects a truncated or extended stream.
    2. A native comparison uses authored fixtures, fixed seed and inputs, and independent checkpoints for simulation and display. Verify a deliberate extra draw is found at the first differing tick. Exercise direct entry and a campaign reload. Keep timing separate from correctness.
    3. Retain the existing WASM and browser checks. Run python3 tools/test_coverage.py public --offline --browser and python3 tools/test_coverage.py full --offline. Run source check, workspace and graphical tests, ignored extractor tests, policy routing and git diff --check.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T09:36:23.445Z — VERIFY — ok

    By: CODER

    Note: Both focused replay tests passed in debug and release. Native checkpoints bracket a scenario reload, the test detects an injected RNG draw at observation 13, and truncated and extended streams are rejected. Source check, workspace, graphical host, ignored extractor, public --browser and full offline suite passed. The full run included 685 library tests and 81 graphical host tests; Chromium completed pack retry, live mission, camera, Settings and FM/PCM checks. Policy routing, doctor and git diff --check passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T09:30:27.476Z, excerpt_hash=sha256:465ae6ffb3f2296dd7d034a9c6b8f91c708bfa5c384d86925df52054c2fd0b53

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160839-7293RT/blueprint/resolved-snapshot.json
    - old_digest: e2fdc02a84899c7935fbd75e8d7f535d6d3729b6af9c24ff25440bb82a330f84
    - current_digest: e2fdc02a84899c7935fbd75e8d7f535d6d3729b6af9c24ff25440bb82a330f84
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160839-7293RT

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160839-7293RT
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
  Findings: "The user removed the direct native-to-WASM state-comparison requirement. The revised specification uses the existing WASM build and browser checks and compares native builds with authored fixtures. The temporary browser replay prototype was discarded. The native test pins six phase digests in two intervals around direct loading and scenario reload. It detects an extra draw at tick 13 and rejects both missing and extra records. Focused replay tests passed in both debug and release."
id_source: "generated"
---
## Summary

Pin a native synthetic replay reference in the existing scheduler tests and retain the existing WASM build and browser checks under the revised specification.

## Scope

The existing native scheduler replay, compact authored comparisons, strict record counts and the corresponding text in docs/specs/refactoring-02.md.

## Plan

Revise the specification and extend the existing native replay test. Keep the production build and browser verification entry points unchanged. Pin authored reference observations, compare counts before samples, and demonstrate detection of shortened, extended and deliberately altered streams.

## Verify Steps

1. The existing synthetic replay verifies the record count before pairing and rejects a truncated or extended stream.
2. A native comparison uses authored fixtures, fixed seed and inputs, and independent checkpoints for simulation and display. Verify a deliberate extra draw is found at the first differing tick. Exercise direct entry and a campaign reload. Keep timing separate from correctness.
3. Retain the existing WASM and browser checks. Run python3 tools/test_coverage.py public --offline --browser and python3 tools/test_coverage.py full --offline. Run source check, workspace and graphical tests, ignored extractor tests, policy routing and git diff --check.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T09:36:23.445Z — VERIFY — ok

By: CODER

Note: Both focused replay tests passed in debug and release. Native checkpoints bracket a scenario reload, the test detects an injected RNG draw at observation 13, and truncated and extended streams are rejected. Source check, workspace, graphical host, ignored extractor, public --browser and full offline suite passed. The full run included 685 library tests and 81 graphical host tests; Chromium completed pack retry, live mission, camera, Settings and FM/PCM checks. Policy routing, doctor and git diff --check passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T09:30:27.476Z, excerpt_hash=sha256:465ae6ffb3f2296dd7d034a9c6b8f91c708bfa5c384d86925df52054c2fd0b53

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160839-7293RT/blueprint/resolved-snapshot.json
- old_digest: e2fdc02a84899c7935fbd75e8d7f535d6d3729b6af9c24ff25440bb82a330f84
- current_digest: e2fdc02a84899c7935fbd75e8d7f535d6d3729b6af9c24ff25440bb82a330f84
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160839-7293RT

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160839-7293RT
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

The user removed the direct native-to-WASM state-comparison requirement. The revised specification uses the existing WASM build and browser checks and compares native builds with authored fixtures. The temporary browser replay prototype was discarded. The native test pins six phase digests in two intervals around direct loading and scenario reload. It detects an extra draw at tick 13 and rejects both missing and extra records. Focused replay tests passed in both debug and release.
