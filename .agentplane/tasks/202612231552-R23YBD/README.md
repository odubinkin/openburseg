---
id: "202612231552-R23YBD"
title: "Default multiplayer clients to the public WSS relay"
result_summary: "Prefill multiplayer with the public relay and respect INI overrides"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 9
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-23T15:53:15.188Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-23T15:54:05.568Z"
  updated_by: "CODER"
  note: "Three build configurations passed the persistence test, including a manual INI edit. Desktop check and diff check passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-23T15:54:05.857Z"
  updated_by: "EVALUATOR"
  note: "Public relay default and override priority covered."
  evaluated_sha: "3829a0db147b6cda715aced5248ecaf734631bef"
  blueprint_digest: "4af9275b399e5cc5be31a5008136627d3897c3dfe156fa96ee21c7d2613a9cf5"
  evidence_refs:
    - ".agentplane/tasks/202612231552-R23YBD/README.md"
    - ".agentplane/tasks/202612231552-R23YBD/quality/20261223-155405857-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612231552-R23YBD/quality/20261223-155405857-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612231552-R23YBD/quality/20261223-155405857-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612231552-R23YBD/blueprint/resolved-snapshot.json"
    - "3829a0db147b6cda715aced5248ecaf734631bef"
    - "cargo test --offline --locked --features graphical --bin openburseg relay_settings"
  findings:
    - "Deployment configuration unchanged."
commit:
  hash: "3829a0db147b6cda715aced5248ecaf734631bef"
  message: "✨ R23YBD code: prefill the multiplayer endpoint with the public relay"
comments:
  -
    author: "CODER"
    body: "Start: apply the user-requested public relay default to the multiplayer field and verify INI priority."
  -
    author: "CODER"
    body: "Verified: default relay and INI overrides pass all three offline build configurations."
events:
  -
    type: "status"
    at: "2026-12-23T15:53:15.817Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: apply the user-requested public relay default to the multiplayer field and verify INI priority."
  -
    type: "verify"
    at: "2026-12-23T15:54:05.568Z"
    author: "CODER"
    state: "ok"
    note: "Three build configurations passed the persistence test, including a manual INI edit. Desktop check and diff check passed."
  -
    type: "status"
    at: "2026-12-23T15:54:08.349Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: default relay and INI overrides pass all three offline build configurations."
doc_version: 3
doc_updated_at: "2026-12-23T15:54:08.350Z"
doc_updated_by: "CODER"
description: "Use the requested public relay for standard builds while retaining build and INI overrides."
sections:
  Summary: "Prefill the multiplayer menu with the public relay in ordinary builds."
  Scope: "Settings, menu hint, persistence tests and network instructions."
  Plan: "Set the requested client default, retain INI and build overrides, document and test precedence."
  Verify Steps: |-
    1. Run offline relay_settings tests with unset, empty and custom BURSEG_RELAY values.
    2. Check the graphical client offline and run git diff --check.
  Verification: |-
    Pending local checks.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-23T15:54:05.568Z — VERIFY — ok

    By: CODER

    Note: Three build configurations passed the persistence test, including a manual INI edit. Desktop check and diff check passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T15:54:05.311Z, excerpt_hash=sha256:9a3fbccaef253b9839da0bd21da80a4a4244945db7b29c55675a59456eb03146

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231552-R23YBD/blueprint/resolved-snapshot.json
    - old_digest: 4af9275b399e5cc5be31a5008136627d3897c3dfe156fa96ee21c7d2613a9cf5
    - current_digest: 4af9275b399e5cc5be31a5008136627d3897c3dfe156fa96ee21c7d2613a9cf5
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612231552-R23YBD

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612231552-R23YBD
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the client default commit."
  Findings: |-
    Command: cargo test --offline --locked --features graphical --bin openburseg relay_settings
    Result: pass. Evidence: one test passed each with BURSEG_RELAY unset, empty and wss://relay.example.com. Scope: default endpoint, explicit INI priority, edits and reset.
    Command: cargo check --offline --locked --features graphical --bin openburseg
    Result: pass. Evidence: dev profile finished. Scope: graphical client.
    Command: git diff --check
    Result: pass. Evidence: no diagnostics. Scope: implementation diff. No live service connection attempted.
id_source: "generated"
---
## Summary

Prefill the multiplayer menu with the public relay in ordinary builds.

## Scope

Settings, menu hint, persistence tests and network instructions.

## Plan

Set the requested client default, retain INI and build overrides, document and test precedence.

## Verify Steps

1. Run offline relay_settings tests with unset, empty and custom BURSEG_RELAY values.
2. Check the graphical client offline and run git diff --check.

## Verification

Pending local checks.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-23T15:54:05.568Z — VERIFY — ok

By: CODER

Note: Three build configurations passed the persistence test, including a manual INI edit. Desktop check and diff check passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T15:54:05.311Z, excerpt_hash=sha256:9a3fbccaef253b9839da0bd21da80a4a4244945db7b29c55675a59456eb03146

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231552-R23YBD/blueprint/resolved-snapshot.json
- old_digest: 4af9275b399e5cc5be31a5008136627d3897c3dfe156fa96ee21c7d2613a9cf5
- current_digest: 4af9275b399e5cc5be31a5008136627d3897c3dfe156fa96ee21c7d2613a9cf5
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612231552-R23YBD

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612231552-R23YBD
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the client default commit.

## Findings

Command: cargo test --offline --locked --features graphical --bin openburseg relay_settings
Result: pass. Evidence: one test passed each with BURSEG_RELAY unset, empty and wss://relay.example.com. Scope: default endpoint, explicit INI priority, edits and reset.
Command: cargo check --offline --locked --features graphical --bin openburseg
Result: pass. Evidence: dev profile finished. Scope: graphical client.
Command: git diff --check
Result: pass. Evidence: no diagnostics. Scope: implementation diff. No live service connection attempted.
