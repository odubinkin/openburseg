---
id: "202612311026-B85F3P"
title: "Fix cursor edges, multiplayer placement, room admission and destruction charts"
result_summary: "Fixed edge access, grid alignment, solo lobby expiry and attacker statistics with 1049 passing tests."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 13
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-31T10:27:08.534Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-31T10:43:34.752Z"
  updated_by: "CODER"
  note: "Fixed edge access, grid alignment, solo lobby expiry and attacker statistics with 1049 passing tests."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-31T10:43:22.798Z"
  updated_by: "EVALUATOR"
  note: "Verified four gameplay changes against the approved scope and reviewed compatibility."
  evaluated_sha: "bbd01ccc6d15c3b3dedc1a068057bf63ba110b7d"
  blueprint_digest: "40ae99a60dffc662fa6124c3801a6536229593120ac10aa882c893383edb788c"
  evidence_refs:
    - ".agentplane/tasks/202612311026-B85F3P/README.md"
    - ".agentplane/tasks/202612311026-B85F3P/quality/20261231-104322798-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612311026-B85F3P/quality/20261231-104322798-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612311026-B85F3P/quality/20261231-104322798-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612311026-B85F3P/blueprint/resolved-snapshot.json"
    - "cargo test --offline -p openburseg --features graphical --lib --bin openburseg --quiet"
    - "cargo test --offline -p openburseg-relay --quiet"
    - "ap doctor"
    - "node .agentplane/policy/check-routing.mjs"
  findings:
    - "Solo lobby expiry is reproducible, Ready preserves seats. Replays retain legacy labels. First lethal hits count once."
commit:
  hash: "bbd01ccc6d15c3b3dedc1a068057bf63ba110b7d"
  message: "🐛 B85F3P code: align cursor and placement, renew lobbies and credit attackers"
comments:
  -
    author: "CODER"
    body: "Start: Trace cursor, grid, room state and per-house combat counters and add regression tests."
  -
    author: "CODER"
    body: "Verified: Fixed edge access, grid alignment, solo lobby expiry and attacker statistics with 1049 passing tests.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-31T10:27:13.659Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Trace cursor, grid, room state and per-house combat counters and add regression tests."
  -
    type: "verify"
    at: "2026-12-31T10:43:02.109Z"
    author: "CODER"
    state: "ok"
    note: "1049 tests passed across library, client and relay, 11 ignored by default. Native graphical check, formatting and git diff checks passed. No external deployment."
  -
    type: "verify"
    at: "2026-12-31T10:43:16.350Z"
    author: "CODER"
    state: "ok"
    note: "Fixed edge access, grid alignment, solo lobby expiry and attacker statistics with 1049 passing tests."
  -
    type: "verify"
    at: "2026-12-31T10:43:27.369Z"
    author: "CODER"
    state: "ok"
    note: "Fixed edge access, grid alignment, solo lobby expiry and attacker statistics with 1049 passing tests."
  -
    type: "verify"
    at: "2026-12-31T10:43:34.752Z"
    author: "CODER"
    state: "ok"
    note: "Fixed edge access, grid alignment, solo lobby expiry and attacker statistics with 1049 passing tests."
  -
    type: "status"
    at: "2026-12-31T10:43:34.842Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Fixed edge access, grid alignment, solo lobby expiry and attacker statistics with 1049 passing tests.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-31T10:43:34.843Z"
doc_updated_by: "CODER"
description: "Address four approved gameplay and multiplayer issues with regression coverage."
sections:
  Summary: |-
    Fix cursor edges, multiplayer placement, room admission and destruction charts

    Address four approved gameplay and multiplayer issues with regression coverage.
  Scope: |-
    - In scope: Address four approved gameplay and multiplayer issues with regression coverage.
    - Out of scope: unrelated refactors not required for "Fix cursor edges, multiplayer placement, room admission and destruction charts".
  Plan: "Remove cursor inset, unify placement coordinates, diagnose and fix relay admission including Ready, attribute chart counts to attackers and test locally."
  Verify Steps: |-
    1. Run offline Rust tests covering pointer edges, grid alignment, lobby admission and destruction credit. Check the relay separately if changed.
    2. Run git diff --check and review status for unintended files.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-31T10:43:02.109Z — VERIFY — ok

    By: CODER

    Note: 1049 tests passed across library, client and relay, 11 ignored by default. Native graphical check, formatting and git diff checks passed. No external deployment.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-31T10:43:01.827Z, excerpt_hash=sha256:538c0b145c424a439d4b00016f9d10b1f40664f92405114b8cea6297cd48b9b6

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612311026-B85F3P/blueprint/resolved-snapshot.json
    - old_digest: 40ae99a60dffc662fa6124c3801a6536229593120ac10aa882c893383edb788c
    - current_digest: 40ae99a60dffc662fa6124c3801a6536229593120ac10aa882c893383edb788c
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612311026-B85F3P

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612311026-B85F3P
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-31T10:43:16.350Z — VERIFY — ok

    By: CODER

    Note: Fixed edge access, grid alignment, solo lobby expiry and attacker statistics with 1049 passing tests.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-31T10:43:11.804Z, excerpt_hash=sha256:538c0b145c424a439d4b00016f9d10b1f40664f92405114b8cea6297cd48b9b6

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612311026-B85F3P/blueprint/resolved-snapshot.json
    - old_digest: 40ae99a60dffc662fa6124c3801a6536229593120ac10aa882c893383edb788c
    - current_digest: 40ae99a60dffc662fa6124c3801a6536229593120ac10aa882c893383edb788c
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612311026-B85F3P

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612311026-B85F3P --result verified-202612311026-B85F3P --commit bbd01ccc6d15c3b3dedc1a068057bf63ba110b7d
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-31T10:43:27.369Z — VERIFY — ok

    By: CODER

    Note: Fixed edge access, grid alignment, solo lobby expiry and attacker statistics with 1049 passing tests.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-31T10:43:16.405Z, excerpt_hash=sha256:538c0b145c424a439d4b00016f9d10b1f40664f92405114b8cea6297cd48b9b6

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612311026-B85F3P/blueprint/resolved-snapshot.json
    - old_digest: 40ae99a60dffc662fa6124c3801a6536229593120ac10aa882c893383edb788c
    - current_digest: 40ae99a60dffc662fa6124c3801a6536229593120ac10aa882c893383edb788c
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612311026-B85F3P

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612311026-B85F3P --result verified-202612311026-B85F3P --commit bbd01ccc6d15c3b3dedc1a068057bf63ba110b7d
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-31T10:43:34.752Z — VERIFY — ok

    By: CODER

    Note: Fixed edge access, grid alignment, solo lobby expiry and attacker statistics with 1049 passing tests.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-31T10:43:27.422Z, excerpt_hash=sha256:538c0b145c424a439d4b00016f9d10b1f40664f92405114b8cea6297cd48b9b6

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612311026-B85F3P/blueprint/resolved-snapshot.json
    - old_digest: 40ae99a60dffc662fa6124c3801a6536229593120ac10aa882c893383edb788c
    - current_digest: 40ae99a60dffc662fa6124c3801a6536229593120ac10aa882c893383edb788c
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612311026-B85F3P

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612311026-B85F3P --result verified-202612311026-B85F3P --commit e86632ac4c8d5df22b0d12383074a8b575ccd3d8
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
    Ordinary relative motion and modified pan enforced the inset. Placement rendered intermediate pixels despite a latched cell. Ready leaves two seats open. Solo lobbies lacked traffic renewing the ten-minute expiry. Heartbeats now renew open lobbies and distinct responses identify rejection causes. The remote incident cannot be confirmed without logs. No deployment or two-machine test was performed. Rules 13 distinguish attacker totals from old victim totals. Two runs agreed on the updated trace after the rules change. Fixed the fixture borrow and used the required code commit scope after hook validation.
    - Command cargo test --offline -p openburseg --features graphical --lib --bin openburseg --quiet. Result pass. Evidence 885 library and 156 client checks passed, 11 ignored by default. Scope includes pointer corners, shaken placement, Ready, parity and attacker credit.
    - Command cargo test --offline -p openburseg-relay --quiet. Result pass. Evidence 8 passed. Scope covers lobby renewal, capacity and rejection reasons.
    - Command cargo check --offline -p openburseg --bin openburseg --features graphical. Result pass. Evidence dev build completed. Scope native graphical client.
    - Command git diff --check. Result pass. Evidence no whitespace errors. Scope implementation.
id_source: "generated"
---
## Summary

Fix cursor edges, multiplayer placement, room admission and destruction charts

Address four approved gameplay and multiplayer issues with regression coverage.

## Scope

- In scope: Address four approved gameplay and multiplayer issues with regression coverage.
- Out of scope: unrelated refactors not required for "Fix cursor edges, multiplayer placement, room admission and destruction charts".

## Plan

Remove cursor inset, unify placement coordinates, diagnose and fix relay admission including Ready, attribute chart counts to attackers and test locally.

## Verify Steps

1. Run offline Rust tests covering pointer edges, grid alignment, lobby admission and destruction credit. Check the relay separately if changed.
2. Run git diff --check and review status for unintended files.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-31T10:43:02.109Z — VERIFY — ok

By: CODER

Note: 1049 tests passed across library, client and relay, 11 ignored by default. Native graphical check, formatting and git diff checks passed. No external deployment.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-31T10:43:01.827Z, excerpt_hash=sha256:538c0b145c424a439d4b00016f9d10b1f40664f92405114b8cea6297cd48b9b6

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612311026-B85F3P/blueprint/resolved-snapshot.json
- old_digest: 40ae99a60dffc662fa6124c3801a6536229593120ac10aa882c893383edb788c
- current_digest: 40ae99a60dffc662fa6124c3801a6536229593120ac10aa882c893383edb788c
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612311026-B85F3P

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612311026-B85F3P
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-31T10:43:16.350Z — VERIFY — ok

By: CODER

Note: Fixed edge access, grid alignment, solo lobby expiry and attacker statistics with 1049 passing tests.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-31T10:43:11.804Z, excerpt_hash=sha256:538c0b145c424a439d4b00016f9d10b1f40664f92405114b8cea6297cd48b9b6

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612311026-B85F3P/blueprint/resolved-snapshot.json
- old_digest: 40ae99a60dffc662fa6124c3801a6536229593120ac10aa882c893383edb788c
- current_digest: 40ae99a60dffc662fa6124c3801a6536229593120ac10aa882c893383edb788c
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612311026-B85F3P

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612311026-B85F3P --result verified-202612311026-B85F3P --commit bbd01ccc6d15c3b3dedc1a068057bf63ba110b7d
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-31T10:43:27.369Z — VERIFY — ok

By: CODER

Note: Fixed edge access, grid alignment, solo lobby expiry and attacker statistics with 1049 passing tests.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-31T10:43:16.405Z, excerpt_hash=sha256:538c0b145c424a439d4b00016f9d10b1f40664f92405114b8cea6297cd48b9b6

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612311026-B85F3P/blueprint/resolved-snapshot.json
- old_digest: 40ae99a60dffc662fa6124c3801a6536229593120ac10aa882c893383edb788c
- current_digest: 40ae99a60dffc662fa6124c3801a6536229593120ac10aa882c893383edb788c
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612311026-B85F3P

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612311026-B85F3P --result verified-202612311026-B85F3P --commit bbd01ccc6d15c3b3dedc1a068057bf63ba110b7d
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-31T10:43:34.752Z — VERIFY — ok

By: CODER

Note: Fixed edge access, grid alignment, solo lobby expiry and attacker statistics with 1049 passing tests.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-31T10:43:27.422Z, excerpt_hash=sha256:538c0b145c424a439d4b00016f9d10b1f40664f92405114b8cea6297cd48b9b6

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612311026-B85F3P/blueprint/resolved-snapshot.json
- old_digest: 40ae99a60dffc662fa6124c3801a6536229593120ac10aa882c893383edb788c
- current_digest: 40ae99a60dffc662fa6124c3801a6536229593120ac10aa882c893383edb788c
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612311026-B85F3P

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612311026-B85F3P --result verified-202612311026-B85F3P --commit e86632ac4c8d5df22b0d12383074a8b575ccd3d8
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

Ordinary relative motion and modified pan enforced the inset. Placement rendered intermediate pixels despite a latched cell. Ready leaves two seats open. Solo lobbies lacked traffic renewing the ten-minute expiry. Heartbeats now renew open lobbies and distinct responses identify rejection causes. The remote incident cannot be confirmed without logs. No deployment or two-machine test was performed. Rules 13 distinguish attacker totals from old victim totals. Two runs agreed on the updated trace after the rules change. Fixed the fixture borrow and used the required code commit scope after hook validation.
- Command cargo test --offline -p openburseg --features graphical --lib --bin openburseg --quiet. Result pass. Evidence 885 library and 156 client checks passed, 11 ignored by default. Scope includes pointer corners, shaken placement, Ready, parity and attacker credit.
- Command cargo test --offline -p openburseg-relay --quiet. Result pass. Evidence 8 passed. Scope covers lobby renewal, capacity and rejection reasons.
- Command cargo check --offline -p openburseg --bin openburseg --features graphical. Result pass. Evidence dev build completed. Scope native graphical client.
- Command git diff --check. Result pass. Evidence no whitespace errors. Scope implementation.
