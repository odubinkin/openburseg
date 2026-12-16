---
id: "202612161002-9XEE89"
title: "Expand native replay workloads and diagnostics"
result_summary: "Authored native workload checkpoints, field diagnostics and synthetic display stall coverage"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 8
origin:
  system: "manual"
depends_on:
  - "202612160839-2JW2YA"
  - "202612160839-7293RT"
  - "202612160839-QPZTH1"
tags:
  - "code"
  - "refactoring-02"
verify:
  - "Native reference detects a rounding or extra-draw divergence and identifies the first mismatching tick, phase and field; compare all display observations and count end-of-stream before comparing values."
  - "Run source checker, workspace, graphical host, ignored extractor, public browser and full local checks."
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T10:03:04.850Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T11:38:38.244Z"
  updated_by: "CODER"
  note: "Source checker, public provenance, locked workspace, existing graphical and browser checks, ignored extractor, and the full native and Chromium runs passed (714 library, 83 graphical host). Recorded synthetic native replay passes in debug and release and detects an injected random change, count changes, retries, and display boundaries."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T11:38:39.011Z"
  updated_by: "EVALUATOR"
  note: "The authored native scheduler and display reference covers the declared workloads and diagnostics."
  evaluated_sha: "586cb57d181d09383ec7e79a0da8d75fabc55ae7"
  blueprint_digest: "534c2e402d954a98e6d9b1594c7d7e0f89dd2ab8b055c97beee86a1e24c182b7"
  evidence_refs:
    - ".agentplane/tasks/202612161002-9XEE89/README.md"
    - ".agentplane/tasks/202612161002-9XEE89/quality/20261216-113839011-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612161002-9XEE89/quality/20261216-113839011-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612161002-9XEE89/quality/20261216-113839011-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612161002-9XEE89/blueprint/resolved-snapshot.json"
    - "target/refactoring-02-replay/full.log"
  findings:
    - "The first differing interval reruns with field diagnostics, record count is checked first, and the existing WebAssembly build and browser smoke pass. The fixture files contain authored digests."
commit:
  hash: "586cb57d181d09383ec7e79a0da8d75fabc55ae7"
  message: "🧩 9XEE89 code: record authored native workload and report field divergences"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: explicit native replay diagnostics, release and debug agreement, and full native and browser suites passed."
events:
  -
    type: "status"
    at: "2026-12-16T11:25:42.454Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T11:38:38.244Z"
    author: "CODER"
    state: "ok"
    note: "Source checker, public provenance, locked workspace, existing graphical and browser checks, ignored extractor, and the full native and Chromium runs passed (714 library, 83 graphical host). Recorded synthetic native replay passes in debug and release and detects an injected random change, count changes, retries, and display boundaries."
  -
    type: "status"
    at: "2026-12-16T11:38:42.596Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: explicit native replay diagnostics, release and debug agreement, and full native and browser suites passed."
doc_version: 3
doc_updated_at: "2026-12-16T11:38:42.597Z"
doc_updated_by: "CODER"
description: "Complete the native reference workload matrix and mismatch diagnostics in the existing test-only mission replay. Record authored stationary and moving actors, churn, effects, route failures, retries and display observations with fixed logical inputs. Reuse host stall/menu coverage and existing browser verification."
sections:
  Summary: |-
    Expand native replay workloads and diagnostics

    Complete the native reference workload matrix and mismatch diagnostics in the existing test-only mission replay. Record authored stationary and moving actors, churn, effects, route failures, retries and display observations with fixed logical inputs. Reuse host stall/menu coverage and existing browser verification.
  Scope: |-
    - In scope: Complete the native reference workload matrix and mismatch diagnostics in the existing test-only mission replay. Record authored stationary and moving actors, churn, effects, route failures, retries and display observations with fixed logical inputs. Reuse host stall/menu coverage and existing browser verification.
    - Out of scope: unrelated refactors not required for "Expand native replay workloads and diagnostics".
  Plan: "Complete synthetic workload and digest coverage using the existing native replay and host test boundaries. Record compact reference observations and check count, phase and field diagnostics. Keep the existing browser verification path."
  Verify Steps: |-
    1. Exercise the authored native replay workloads including stationary actors, movement, repeated creation/release, dense effects, route failure, blocked retry, menu return, camera motion and a one-second observation stall.
    2. Count records before comparison. Hash fixed-width field groups in stable order and include each display observation. Report the first changed tick, phase and field using focused trace diagnostics. Demonstrate detection of a deliberately injected change and retain native release/debug agreement.
    3. Run source checker, workspace, graphical host, public browser, ignored extractor and full local checks.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T11:38:38.244Z — VERIFY — ok

    By: CODER

    Note: Source checker, public provenance, locked workspace, existing graphical and browser checks, ignored extractor, and the full native and Chromium runs passed (714 library, 83 graphical host). Recorded synthetic native replay passes in debug and release and detects an injected random change, count changes, retries, and display boundaries.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T11:25:42.454Z, excerpt_hash=sha256:dd5c3aa436640ec70956f0a46f46b35b612b5801a7b57c070ef32056db514034

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161002-9XEE89/blueprint/resolved-snapshot.json
    - old_digest: 534c2e402d954a98e6d9b1594c7d7e0f89dd2ab8b055c97beee86a1e24c182b7
    - current_digest: 534c2e402d954a98e6d9b1594c7d7e0f89dd2ab8b055c97beee86a1e24c182b7
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161002-9XEE89

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612161002-9XEE89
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
  Findings: ""
id_source: "generated"
---
## Summary

Expand native replay workloads and diagnostics

Complete the native reference workload matrix and mismatch diagnostics in the existing test-only mission replay. Record authored stationary and moving actors, churn, effects, route failures, retries and display observations with fixed logical inputs. Reuse host stall/menu coverage and existing browser verification.

## Scope

- In scope: Complete the native reference workload matrix and mismatch diagnostics in the existing test-only mission replay. Record authored stationary and moving actors, churn, effects, route failures, retries and display observations with fixed logical inputs. Reuse host stall/menu coverage and existing browser verification.
- Out of scope: unrelated refactors not required for "Expand native replay workloads and diagnostics".

## Plan

Complete synthetic workload and digest coverage using the existing native replay and host test boundaries. Record compact reference observations and check count, phase and field diagnostics. Keep the existing browser verification path.

## Verify Steps

1. Exercise the authored native replay workloads including stationary actors, movement, repeated creation/release, dense effects, route failure, blocked retry, menu return, camera motion and a one-second observation stall.
2. Count records before comparison. Hash fixed-width field groups in stable order and include each display observation. Report the first changed tick, phase and field using focused trace diagnostics. Demonstrate detection of a deliberately injected change and retain native release/debug agreement.
3. Run source checker, workspace, graphical host, public browser, ignored extractor and full local checks.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T11:38:38.244Z — VERIFY — ok

By: CODER

Note: Source checker, public provenance, locked workspace, existing graphical and browser checks, ignored extractor, and the full native and Chromium runs passed (714 library, 83 graphical host). Recorded synthetic native replay passes in debug and release and detects an injected random change, count changes, retries, and display boundaries.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T11:25:42.454Z, excerpt_hash=sha256:dd5c3aa436640ec70956f0a46f46b35b612b5801a7b57c070ef32056db514034

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161002-9XEE89/blueprint/resolved-snapshot.json
- old_digest: 534c2e402d954a98e6d9b1594c7d7e0f89dd2ab8b055c97beee86a1e24c182b7
- current_digest: 534c2e402d954a98e6d9b1594c7d7e0f89dd2ab8b055c97beee86a1e24c182b7
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161002-9XEE89

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612161002-9XEE89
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
