---
id: "202612291217-0R8QN5"
title: "Plan safe Rust platform refactoring and behavior parity"
result_summary: "Verified safe Rust migration plan, source inventory and parity gates for all supported targets."
status: "DONE"
priority: "med"
owner: "DOCS"
revision: 12
origin:
  system: "manual"
depends_on: []
tags:
  - "docs"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-29T12:18:17.059Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-29T12:21:07.437Z"
  updated_by: "DOCS"
  note: "Verified safe Rust migration plan, source inventory and parity gates for all supported targets."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-29T12:20:53.971Z"
  updated_by: "EVALUATOR"
  note: "The source inventory matches tracked Rust files. Staged checks cover native and browser behavior and local-only provenance."
  evaluated_sha: "36f0b974593c64479fefe5dd7754df1a28b08b5b"
  blueprint_digest: "0ffd594cac8b0b1574bd1ae6daddf346a1b31707489a316caa4493e5f4224403"
  evidence_refs:
    - ".agentplane/tasks/202612291217-0R8QN5/README.md"
    - ".agentplane/tasks/202612291217-0R8QN5/quality/20261229-122053971-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612291217-0R8QN5/quality/20261229-122053971-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612291217-0R8QN5/quality/20261229-122053971-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612291217-0R8QN5/blueprint/resolved-snapshot.json"
    - "docs/specs/refactoring-08.md"
  findings:
    - "All 14 rows reconcile. Synthetic tests, independent comparisons and rollback are explicit. No game code or assets changed."
commit:
  hash: "36f0b974593c64479fefe5dd7754df1a28b08b5b"
  message: "📝 0R8QN5 docs: plan safe Rust platform migration and parity gates"
comments:
  -
    author: "DOCS"
    body: "Start: Document the refreshed platform inventory, synthetic parity checks and safe Rust migration stages."
  -
    author: "DOCS"
    body: "Verified: Verified safe Rust migration plan, source inventory and parity gates for all supported targets.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-29T12:18:18.140Z"
    author: "DOCS"
    from: "TODO"
    to: "DOING"
    note: "Start: Document the refreshed platform inventory, synthetic parity checks and safe Rust migration stages."
  -
    type: "verify"
    at: "2026-12-29T12:20:42.244Z"
    author: "DOCS"
    state: "ok"
    note: "Verified docs/specs/refactoring-08.md against 14 production files and 45 blocks. All 20 local links resolve. Routing, doctor, provenance and whitespace passed. Reviewed synthetic tests, ROM exclusions and unchanged behavior gates."
  -
    type: "verify"
    at: "2026-12-29T12:20:46.732Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612291217-0R8QN5"
  -
    type: "verify"
    at: "2026-12-29T12:20:54.773Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612291217-0R8QN5"
  -
    type: "verify"
    at: "2026-12-29T12:21:07.437Z"
    author: "DOCS"
    state: "ok"
    note: "Verified safe Rust migration plan, source inventory and parity gates for all supported targets."
  -
    type: "status"
    at: "2026-12-29T12:21:07.527Z"
    author: "DOCS"
    from: "DOING"
    to: "DONE"
    note: "Verified: Verified safe Rust migration plan, source inventory and parity gates for all supported targets.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-29T12:21:07.527Z"
doc_updated_by: "DOCS"
description: "Recheck current Rust unsafe sites and write docs/specs/refactoring-08.md with staged behavior checks, synthetic tests and strict exclusions for ROM and derived data."
sections:
  Summary: |-
    Plan safe Rust platform refactoring and behavior parity

    Recheck current Rust unsafe sites and write docs/specs/refactoring-08.md with staged behavior checks, synthetic tests and strict exclusions for ROM and derived data.
  Scope: |-
    - In scope: Recheck current Rust unsafe sites and write docs/specs/refactoring-08.md with staged behavior checks, synthetic tests and strict exclusions for ROM and derived data.
    - Out of scope: unrelated refactors not required for "Plan safe Rust platform refactoring and behavior parity".
  Plan: "Repeat the Rust inventory at 3663036, document a staged migration with parity, provenance and rollback gates in docs/specs/refactoring-08.md, then validate links and repository checks."
  Verify Steps: |-
    1. Recount unsafe blocks by file and check relative links in docs/specs/refactoring-08.md. Confirm synthetic tests, ROM exclusions and behavior gates for each platform.
    2. Run node .agentplane/policy/check-routing.mjs and ap doctor. Expect both to pass.
    3. Run git diff --cached --check and review git status --short --untracked-files=all for scope.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-29T12:20:42.244Z — VERIFY — ok

    By: DOCS

    Note: Verified docs/specs/refactoring-08.md against 14 production files and 45 blocks. All 20 local links resolve. Routing, doctor, provenance and whitespace passed. Reviewed synthetic tests, ROM exclusions and unchanged behavior gates.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T12:20:41.908Z, excerpt_hash=sha256:86b8ab812f4a365b909bd77cd7d067897d7ce5f3afe4080372cae24d5e160a61

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291217-0R8QN5/blueprint/resolved-snapshot.json
    - old_digest: 0ffd594cac8b0b1574bd1ae6daddf346a1b31707489a316caa4493e5f4224403
    - current_digest: 0ffd594cac8b0b1574bd1ae6daddf346a1b31707489a316caa4493e5f4224403
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612291217-0R8QN5

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612291217-0R8QN5
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-29T12:20:46.732Z — VERIFY — ok

    By: CODER

    Note: verified-202612291217-0R8QN5
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T12:20:42.311Z, excerpt_hash=sha256:86b8ab812f4a365b909bd77cd7d067897d7ce5f3afe4080372cae24d5e160a61

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291217-0R8QN5/blueprint/resolved-snapshot.json
    - old_digest: 0ffd594cac8b0b1574bd1ae6daddf346a1b31707489a316caa4493e5f4224403
    - current_digest: 0ffd594cac8b0b1574bd1ae6daddf346a1b31707489a316caa4493e5f4224403
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612291217-0R8QN5

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612291217-0R8QN5 --result verified-202612291217-0R8QN5 --commit 36f0b974593c64479fefe5dd7754df1a28b08b5b
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-29T12:20:54.773Z — VERIFY — ok

    By: CODER

    Note: verified-202612291217-0R8QN5
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T12:20:46.816Z, excerpt_hash=sha256:86b8ab812f4a365b909bd77cd7d067897d7ce5f3afe4080372cae24d5e160a61

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291217-0R8QN5/blueprint/resolved-snapshot.json
    - old_digest: 0ffd594cac8b0b1574bd1ae6daddf346a1b31707489a316caa4493e5f4224403
    - current_digest: 0ffd594cac8b0b1574bd1ae6daddf346a1b31707489a316caa4493e5f4224403
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612291217-0R8QN5

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612291217-0R8QN5 --result verified-202612291217-0R8QN5 --commit 36f0b974593c64479fefe5dd7754df1a28b08b5b
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-29T12:21:07.437Z — VERIFY — ok

    By: DOCS

    Note: Verified safe Rust migration plan, source inventory and parity gates for all supported targets.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T12:20:54.844Z, excerpt_hash=sha256:86b8ab812f4a365b909bd77cd7d067897d7ce5f3afe4080372cae24d5e160a61

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291217-0R8QN5/blueprint/resolved-snapshot.json
    - old_digest: 0ffd594cac8b0b1574bd1ae6daddf346a1b31707489a316caa4493e5f4224403
    - current_digest: 0ffd594cac8b0b1574bd1ae6daddf346a1b31707489a316caa4493e5f4224403
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612291217-0R8QN5

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612291217-0R8QN5 --result verified-202612291217-0R8QN5 --commit 26735d63133e46dfdbd8f593e8473c268b2c12c2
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
    Scope: docs/specs/refactoring-08.md
    Links: LEGAL.md, tools/campaign_parity/README.md, tools/provenance.py and source links (20 local destinations checked).
    Command: node .agentplane/policy/check-routing.mjs
    Result: pass
    Evidence: policy routing OK.
    Command: ap doctor
    Result: pass
    Evidence: zero errors or warnings.
    Command: python3 -B tools/provenance.py public
    Result: pass
    Evidence: 497 source paths, incidental Python escape SyntaxWarning. Markdown reviewed separately.
    Command: git diff --cached --check
    Result: pass
    Evidence: only the plan staged. Python comparison of tracked Rust files matched all 14 rows and 45 production blocks. Runtime qualification is future work.
id_source: "generated"
---
## Summary

Plan safe Rust platform refactoring and behavior parity

Recheck current Rust unsafe sites and write docs/specs/refactoring-08.md with staged behavior checks, synthetic tests and strict exclusions for ROM and derived data.

## Scope

- In scope: Recheck current Rust unsafe sites and write docs/specs/refactoring-08.md with staged behavior checks, synthetic tests and strict exclusions for ROM and derived data.
- Out of scope: unrelated refactors not required for "Plan safe Rust platform refactoring and behavior parity".

## Plan

Repeat the Rust inventory at 3663036, document a staged migration with parity, provenance and rollback gates in docs/specs/refactoring-08.md, then validate links and repository checks.

## Verify Steps

1. Recount unsafe blocks by file and check relative links in docs/specs/refactoring-08.md. Confirm synthetic tests, ROM exclusions and behavior gates for each platform.
2. Run node .agentplane/policy/check-routing.mjs and ap doctor. Expect both to pass.
3. Run git diff --cached --check and review git status --short --untracked-files=all for scope.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-29T12:20:42.244Z — VERIFY — ok

By: DOCS

Note: Verified docs/specs/refactoring-08.md against 14 production files and 45 blocks. All 20 local links resolve. Routing, doctor, provenance and whitespace passed. Reviewed synthetic tests, ROM exclusions and unchanged behavior gates.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T12:20:41.908Z, excerpt_hash=sha256:86b8ab812f4a365b909bd77cd7d067897d7ce5f3afe4080372cae24d5e160a61

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291217-0R8QN5/blueprint/resolved-snapshot.json
- old_digest: 0ffd594cac8b0b1574bd1ae6daddf346a1b31707489a316caa4493e5f4224403
- current_digest: 0ffd594cac8b0b1574bd1ae6daddf346a1b31707489a316caa4493e5f4224403
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612291217-0R8QN5

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612291217-0R8QN5
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-29T12:20:46.732Z — VERIFY — ok

By: CODER

Note: verified-202612291217-0R8QN5
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T12:20:42.311Z, excerpt_hash=sha256:86b8ab812f4a365b909bd77cd7d067897d7ce5f3afe4080372cae24d5e160a61

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291217-0R8QN5/blueprint/resolved-snapshot.json
- old_digest: 0ffd594cac8b0b1574bd1ae6daddf346a1b31707489a316caa4493e5f4224403
- current_digest: 0ffd594cac8b0b1574bd1ae6daddf346a1b31707489a316caa4493e5f4224403
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612291217-0R8QN5

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612291217-0R8QN5 --result verified-202612291217-0R8QN5 --commit 36f0b974593c64479fefe5dd7754df1a28b08b5b
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-29T12:20:54.773Z — VERIFY — ok

By: CODER

Note: verified-202612291217-0R8QN5
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T12:20:46.816Z, excerpt_hash=sha256:86b8ab812f4a365b909bd77cd7d067897d7ce5f3afe4080372cae24d5e160a61

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291217-0R8QN5/blueprint/resolved-snapshot.json
- old_digest: 0ffd594cac8b0b1574bd1ae6daddf346a1b31707489a316caa4493e5f4224403
- current_digest: 0ffd594cac8b0b1574bd1ae6daddf346a1b31707489a316caa4493e5f4224403
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612291217-0R8QN5

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612291217-0R8QN5 --result verified-202612291217-0R8QN5 --commit 36f0b974593c64479fefe5dd7754df1a28b08b5b
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-29T12:21:07.437Z — VERIFY — ok

By: DOCS

Note: Verified safe Rust migration plan, source inventory and parity gates for all supported targets.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T12:20:54.844Z, excerpt_hash=sha256:86b8ab812f4a365b909bd77cd7d067897d7ce5f3afe4080372cae24d5e160a61

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291217-0R8QN5/blueprint/resolved-snapshot.json
- old_digest: 0ffd594cac8b0b1574bd1ae6daddf346a1b31707489a316caa4493e5f4224403
- current_digest: 0ffd594cac8b0b1574bd1ae6daddf346a1b31707489a316caa4493e5f4224403
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612291217-0R8QN5

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612291217-0R8QN5 --result verified-202612291217-0R8QN5 --commit 26735d63133e46dfdbd8f593e8473c268b2c12c2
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

Scope: docs/specs/refactoring-08.md
Links: LEGAL.md, tools/campaign_parity/README.md, tools/provenance.py and source links (20 local destinations checked).
Command: node .agentplane/policy/check-routing.mjs
Result: pass
Evidence: policy routing OK.
Command: ap doctor
Result: pass
Evidence: zero errors or warnings.
Command: python3 -B tools/provenance.py public
Result: pass
Evidence: 497 source paths, incidental Python escape SyntaxWarning. Markdown reviewed separately.
Command: git diff --cached --check
Result: pass
Evidence: only the plan staged. Python comparison of tracked Rust files matched all 14 rows and 45 production blocks. Runtime qualification is future work.
