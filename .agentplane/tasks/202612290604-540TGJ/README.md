---
id: "202612290604-540TGJ"
title: "Specify shared campaign behavior and ROM-free testing"
result_summary: "Documented shared battlefield rules and regression gates"
status: "DONE"
priority: "med"
owner: "DOCS"
revision: 11
origin:
  system: "manual"
depends_on: []
tags:
  - "docs"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-29T06:04:39.826Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-29T06:07:37.930Z"
  updated_by: "CODER"
  note: "Specified shared simulation boundaries, main compatibility tests and ROM provenance gates in docs/specs/refactoring-06.md"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-29T06:07:37.393Z"
  updated_by: "EVALUATOR"
  note: "All four goals have explicit acceptance gates and ordered migration steps."
  evaluated_sha: "82d10d68d6a56aa269b26c3d43443830e8c134c3"
  blueprint_digest: "6d9e484a1d74958b27613af823914cbd300c335967eb694c7f894bda663bf14c"
  evidence_refs:
    - ".agentplane/tasks/202612290604-540TGJ/README.md"
    - ".agentplane/tasks/202612290604-540TGJ/quality/20261229-060737393-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612290604-540TGJ/quality/20261229-060737393-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612290604-540TGJ/quality/20261229-060737393-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612290604-540TGJ/blueprint/resolved-snapshot.json"
    - "docs/specs/refactoring-06.md"
    - "ap doctor"
    - "node .agentplane/policy/check-routing.mjs"
  findings:
    - "The spec distinguishes code observations from runtime claims and identifies the outstanding protocol fixture warning."
commit:
  hash: "82d10d68d6a56aa269b26c3d43443830e8c134c3"
  message: "📝 540TGJ docs: specify shared battlefield rules and campaign regression gates"
comments:
  -
    author: "DOCS"
    body: "Start: Trace campaign paths and specify parity and ROM provenance checks."
  -
    author: "DOCS"
    body: "Verified: Checked the specification against both revisions, validated links and passed routing and doctor."
events:
  -
    type: "status"
    at: "2026-12-29T06:04:40.528Z"
    author: "DOCS"
    from: "TODO"
    to: "DOING"
    note: "Start: Trace campaign paths and specify parity and ROM provenance checks."
  -
    type: "verify"
    at: "2026-12-29T06:07:25.433Z"
    author: "DOCS"
    state: "ok"
    note: "Reviewed docs/specs/refactoring-06.md against both revisions. All 23 links resolve, routing and doctor pass. Existing packet provenance warning recorded as follow-up."
  -
    type: "verify"
    at: "2026-12-29T06:07:30.776Z"
    author: "CODER"
    state: "ok"
    note: "Specified shared simulation boundaries, main compatibility tests and ROM provenance gates in docs/specs/refactoring-06.md"
  -
    type: "verify"
    at: "2026-12-29T06:07:37.930Z"
    author: "CODER"
    state: "ok"
    note: "Specified shared simulation boundaries, main compatibility tests and ROM provenance gates in docs/specs/refactoring-06.md"
  -
    type: "status"
    at: "2026-12-29T06:07:45.297Z"
    author: "DOCS"
    from: "DOING"
    to: "DONE"
    note: "Verified: Checked the specification against both revisions, validated links and passed routing and doctor."
doc_version: 3
doc_updated_at: "2026-12-29T06:07:45.298Z"
doc_updated_by: "DOCS"
description: "Compare network and main, define incremental migration, compatibility and data provenance gates in docs/specs/refactoring-06.md"
sections:
  Summary: |-
    Specify shared campaign behavior and ROM-free testing

    Compare network and main, define incremental migration, compatibility and data provenance gates in docs/specs/refactoring-06.md
  Scope: |-
    - In scope: Compare network and main, define incremental migration, compatibility and data provenance gates in docs/specs/refactoring-06.md.
    - Out of scope: unrelated refactors not required for "Specify shared campaign behavior and ROM-free testing".
  Plan: "Compare local main and network paths, document shared behavior, migration and provenance in refactoring-06.md, validate and close."
  Verify Steps: "Check local links and cited code against main and network. Confirm explicit exceptions, differential tests, synthetic data and history audit criteria. Run node .agentplane/policy/check-routing.mjs and ap doctor. Review Git scope."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-29T06:07:25.433Z — VERIFY — ok

    By: DOCS

    Note: Reviewed docs/specs/refactoring-06.md against both revisions. All 23 links resolve, routing and doctor pass. Existing packet provenance warning recorded as follow-up.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T06:07:18.303Z, excerpt_hash=sha256:67c1888ccfc013da34b4222daa103acc6f350682c72bd9e7fa3b9ae647634ac9

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612290604-540TGJ/blueprint/resolved-snapshot.json
    - old_digest: 6d9e484a1d74958b27613af823914cbd300c335967eb694c7f894bda663bf14c
    - current_digest: 6d9e484a1d74958b27613af823914cbd300c335967eb694c7f894bda663bf14c
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612290604-540TGJ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612290604-540TGJ
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-29T06:07:30.776Z — VERIFY — ok

    By: CODER

    Note: Specified shared simulation boundaries, main compatibility tests and ROM provenance gates in docs/specs/refactoring-06.md
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T06:07:25.496Z, excerpt_hash=sha256:67c1888ccfc013da34b4222daa103acc6f350682c72bd9e7fa3b9ae647634ac9

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612290604-540TGJ/blueprint/resolved-snapshot.json
    - old_digest: 6d9e484a1d74958b27613af823914cbd300c335967eb694c7f894bda663bf14c
    - current_digest: 6d9e484a1d74958b27613af823914cbd300c335967eb694c7f894bda663bf14c
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612290604-540TGJ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612290604-540TGJ --result verified-202612290604-540TGJ --commit 82d10d68d6a56aa269b26c3d43443830e8c134c3
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-29T06:07:37.930Z — VERIFY — ok

    By: CODER

    Note: Specified shared simulation boundaries, main compatibility tests and ROM provenance gates in docs/specs/refactoring-06.md
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T06:07:30.832Z, excerpt_hash=sha256:67c1888ccfc013da34b4222daa103acc6f350682c72bd9e7fa3b9ae647634ac9

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612290604-540TGJ/blueprint/resolved-snapshot.json
    - old_digest: 6d9e484a1d74958b27613af823914cbd300c335967eb694c7f894bda663bf14c
    - current_digest: 6d9e484a1d74958b27613af823914cbd300c335967eb694c7f894bda663bf14c
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612290604-540TGJ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612290604-540TGJ --result verified-202612290604-540TGJ --commit 82d10d68d6a56aa269b26c3d43443830e8c134c3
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
  Findings: |-
    Command: node .agentplane/policy/check-routing.mjs
    Result: pass
    Evidence: policy routing OK.
    Command: ap doctor
    Result: pass
    Evidence: zero errors and warnings.
    Scope: docs/specs/refactoring-06.md
    Links: all 23 relative targets exist, including network.md, multiplayer-parity.md and multiplayer-orders-and-audio.md. Reviewed against main 624b6e8 and network 5035cd4.
    Command: python3 -B tools/provenance.py public
    Result: fail
    Evidence: existing src/network/protocol.rs:265 expected Join packet literal. Documented for implementation. Read-only research finding outside docs acceptance. No runtime or private ROM audit performed.
id_source: "generated"
---
## Summary

Specify shared campaign behavior and ROM-free testing

Compare network and main, define incremental migration, compatibility and data provenance gates in docs/specs/refactoring-06.md

## Scope

- In scope: Compare network and main, define incremental migration, compatibility and data provenance gates in docs/specs/refactoring-06.md.
- Out of scope: unrelated refactors not required for "Specify shared campaign behavior and ROM-free testing".

## Plan

Compare local main and network paths, document shared behavior, migration and provenance in refactoring-06.md, validate and close.

## Verify Steps

Check local links and cited code against main and network. Confirm explicit exceptions, differential tests, synthetic data and history audit criteria. Run node .agentplane/policy/check-routing.mjs and ap doctor. Review Git scope.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-29T06:07:25.433Z — VERIFY — ok

By: DOCS

Note: Reviewed docs/specs/refactoring-06.md against both revisions. All 23 links resolve, routing and doctor pass. Existing packet provenance warning recorded as follow-up.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T06:07:18.303Z, excerpt_hash=sha256:67c1888ccfc013da34b4222daa103acc6f350682c72bd9e7fa3b9ae647634ac9

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612290604-540TGJ/blueprint/resolved-snapshot.json
- old_digest: 6d9e484a1d74958b27613af823914cbd300c335967eb694c7f894bda663bf14c
- current_digest: 6d9e484a1d74958b27613af823914cbd300c335967eb694c7f894bda663bf14c
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612290604-540TGJ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612290604-540TGJ
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-29T06:07:30.776Z — VERIFY — ok

By: CODER

Note: Specified shared simulation boundaries, main compatibility tests and ROM provenance gates in docs/specs/refactoring-06.md
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T06:07:25.496Z, excerpt_hash=sha256:67c1888ccfc013da34b4222daa103acc6f350682c72bd9e7fa3b9ae647634ac9

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612290604-540TGJ/blueprint/resolved-snapshot.json
- old_digest: 6d9e484a1d74958b27613af823914cbd300c335967eb694c7f894bda663bf14c
- current_digest: 6d9e484a1d74958b27613af823914cbd300c335967eb694c7f894bda663bf14c
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612290604-540TGJ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612290604-540TGJ --result verified-202612290604-540TGJ --commit 82d10d68d6a56aa269b26c3d43443830e8c134c3
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-29T06:07:37.930Z — VERIFY — ok

By: CODER

Note: Specified shared simulation boundaries, main compatibility tests and ROM provenance gates in docs/specs/refactoring-06.md
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T06:07:30.832Z, excerpt_hash=sha256:67c1888ccfc013da34b4222daa103acc6f350682c72bd9e7fa3b9ae647634ac9

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612290604-540TGJ/blueprint/resolved-snapshot.json
- old_digest: 6d9e484a1d74958b27613af823914cbd300c335967eb694c7f894bda663bf14c
- current_digest: 6d9e484a1d74958b27613af823914cbd300c335967eb694c7f894bda663bf14c
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612290604-540TGJ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612290604-540TGJ --result verified-202612290604-540TGJ --commit 82d10d68d6a56aa269b26c3d43443830e8c134c3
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

Command: node .agentplane/policy/check-routing.mjs
Result: pass
Evidence: policy routing OK.
Command: ap doctor
Result: pass
Evidence: zero errors and warnings.
Scope: docs/specs/refactoring-06.md
Links: all 23 relative targets exist, including network.md, multiplayer-parity.md and multiplayer-orders-and-audio.md. Reviewed against main 624b6e8 and network 5035cd4.
Command: python3 -B tools/provenance.py public
Result: fail
Evidence: existing src/network/protocol.rs:265 expected Join packet literal. Documented for implementation. Read-only research finding outside docs acceptance. No runtime or private ROM audit performed.
