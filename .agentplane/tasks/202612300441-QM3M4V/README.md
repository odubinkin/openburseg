---
id: "202612300441-QM3M4V"
title: "Share campaign target acquisition with multiplayer"
result_summary: "Shared observer-based target acquisition, protected seat visibility and verified native campaign decisions across eight missions."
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
  updated_at: "2026-12-30T04:41:57.513Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-30T04:46:35.117Z"
  updated_by: "CODER"
  note: "Shared observer-based target acquisition, protected seat visibility and verified native campaign decisions across eight missions."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-30T04:46:28.559Z"
  updated_by: "EVALUATOR"
  note: "Campaign acquisition retained and network observer eligibility updated."
  evaluated_sha: "93cd609af68c454996857f0992a0cdaabe44494b"
  blueprint_digest: "2047cfa2926d6e92b1634f5a61784162bfc4eb27020ac5ea475f2dcf7fee97df"
  evidence_refs:
    - ".agentplane/tasks/202612300441-QM3M4V/README.md"
    - ".agentplane/tasks/202612300441-QM3M4V/quality/20261230-044628559-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612300441-QM3M4V/quality/20261230-044628559-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612300441-QM3M4V/quality/20261230-044628559-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612300441-QM3M4V/blueprint/resolved-snapshot.json"
    - "cargo test --offline --lib stock_ornithopter -- --ignored"
    - "cargo test --offline"
  findings:
    - "Published structures are targetable without granting manual orders or disclosing a hidden contact."
commit:
  hash: "93cd609af68c454996857f0992a0cdaabe44494b"
  message: "🎯 QM3M4V code: share automatic target knowledge while keeping manual orders visible"
comments:
  -
    author: "CODER"
    body: "Start: Measure stock campaign targets before sharing observer checks with multiplayer."
  -
    author: "CODER"
    body: "Verified: Shared observer-based target acquisition, protected seat visibility and verified native campaign decisions across eight missions.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-30T04:41:57.939Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Measure stock campaign targets before sharing observer checks with multiplayer."
  -
    type: "verify"
    at: "2026-12-30T04:46:28.098Z"
    author: "CODER"
    state: "ok"
    note: "Native targeting baseline matched all eight tested missions, 869 default tests and three stock checks passed, graphical build and whitespace clean."
  -
    type: "verify"
    at: "2026-12-30T04:46:35.117Z"
    author: "CODER"
    state: "ok"
    note: "Shared observer-based target acquisition, protected seat visibility and verified native campaign decisions across eight missions."
  -
    type: "status"
    at: "2026-12-30T04:46:35.204Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Shared observer-based target acquisition, protected seat visibility and verified native campaign decisions across eight missions.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-30T04:46:35.204Z"
doc_updated_by: "CODER"
description: "Measure stock campaign aircraft acquisition and apply the same target knowledge rules to each network house while preserving campaign behavior and fog filtering."
sections:
  Summary: "Compare actual campaign and network automatic combat targeting."
  Scope: "World visibility, skirmish observation, targeting and regressions. Preserve campaign behavior and client disclosure boundaries."
  Plan: "Establish native campaign acquisition with extracted data, share combat knowledge across modes without changing campaign rules, compare both network seats and run offline regressions."
  Verify Steps: "Run cargo test --offline --lib stock_ornithopter -- --ignored before and after, cargo test --offline with local loopback, cargo check --offline --features graphical --bin openburseg, and git diff --check."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-30T04:46:28.098Z — VERIFY — ok

    By: CODER

    Note: Native targeting baseline matched all eight tested missions, 869 default tests and three stock checks passed, graphical build and whitespace clean.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T04:46:27.666Z, excerpt_hash=sha256:6eb5c7d19855144a5809e93a6d0c93294ce98a6cc5c2c5e4ec5847b5fbc7cd71

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300441-QM3M4V/blueprint/resolved-snapshot.json
    - old_digest: 2047cfa2926d6e92b1634f5a61784162bfc4eb27020ac5ea475f2dcf7fee97df
    - current_digest: 2047cfa2926d6e92b1634f5a61784162bfc4eb27020ac5ea475f2dcf7fee97df
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300441-QM3M4V

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612300441-QM3M4V
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-30T04:46:35.117Z — VERIFY — ok

    By: CODER

    Note: Shared observer-based target acquisition, protected seat visibility and verified native campaign decisions across eight missions.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T04:46:28.167Z, excerpt_hash=sha256:6eb5c7d19855144a5809e93a6d0c93294ce98a6cc5c2c5e4ec5847b5fbc7cd71

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300441-QM3M4V/blueprint/resolved-snapshot.json
    - old_digest: 2047cfa2926d6e92b1634f5a61784162bfc4eb27020ac5ea475f2dcf7fee97df
    - current_digest: 2047cfa2926d6e92b1634f5a61784162bfc4eb27020ac5ea475f2dcf7fee97df
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300441-QM3M4V

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612300441-QM3M4V --result verified-202612300441-QM3M4V --commit cfecf7cc00f76258725c6279678339e392e5ba1e
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the scoped implementation commit."
  Findings: |-
    The native campaign uses logical observers. The selected campaign house is public to AI opponents, so applying that initial mask to seat zero would privilege other players. Match contacts use independent seat exploration and logical structure events. No passive detection of unknown enemies was added.

    Command: cargo test --offline --lib stock_ornithopter -- --ignored
    Result: pass
    Evidence: Three passed. Native Atreides stages 2 through 9 scored 0 before scouting and 150, 200, 175, 225, 175, 275, 300, 300 after scouting both before and after changes. Direct publication of the reconstruction event also allowed acquisition.
    Scope: Extracted campaign scenarios with a spawned aircraft, network shot and exploration.

    Command: cargo test --offline
    Result: pass
    Evidence: 869 passed, including loopback and all three seat checks.
    Scope: Automatic targets, projected visibility, manual contact requirement and workspace regressions.

    Command: cargo check --offline --features graphical --bin openburseg
    Result: pass
    Evidence: Finished dev profile.
    Scope: Graphical client build.

    Command: git diff --check
    Result: pass
    Evidence: No output.
    Scope: Edited Rust files.
id_source: "generated"
---
## Summary

Compare actual campaign and network automatic combat targeting.

## Scope

World visibility, skirmish observation, targeting and regressions. Preserve campaign behavior and client disclosure boundaries.

## Plan

Establish native campaign acquisition with extracted data, share combat knowledge across modes without changing campaign rules, compare both network seats and run offline regressions.

## Verify Steps

Run cargo test --offline --lib stock_ornithopter -- --ignored before and after, cargo test --offline with local loopback, cargo check --offline --features graphical --bin openburseg, and git diff --check.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-30T04:46:28.098Z — VERIFY — ok

By: CODER

Note: Native targeting baseline matched all eight tested missions, 869 default tests and three stock checks passed, graphical build and whitespace clean.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T04:46:27.666Z, excerpt_hash=sha256:6eb5c7d19855144a5809e93a6d0c93294ce98a6cc5c2c5e4ec5847b5fbc7cd71

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300441-QM3M4V/blueprint/resolved-snapshot.json
- old_digest: 2047cfa2926d6e92b1634f5a61784162bfc4eb27020ac5ea475f2dcf7fee97df
- current_digest: 2047cfa2926d6e92b1634f5a61784162bfc4eb27020ac5ea475f2dcf7fee97df
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300441-QM3M4V

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612300441-QM3M4V
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-30T04:46:35.117Z — VERIFY — ok

By: CODER

Note: Shared observer-based target acquisition, protected seat visibility and verified native campaign decisions across eight missions.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T04:46:28.167Z, excerpt_hash=sha256:6eb5c7d19855144a5809e93a6d0c93294ce98a6cc5c2c5e4ec5847b5fbc7cd71

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300441-QM3M4V/blueprint/resolved-snapshot.json
- old_digest: 2047cfa2926d6e92b1634f5a61784162bfc4eb27020ac5ea475f2dcf7fee97df
- current_digest: 2047cfa2926d6e92b1634f5a61784162bfc4eb27020ac5ea475f2dcf7fee97df
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300441-QM3M4V

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612300441-QM3M4V --result verified-202612300441-QM3M4V --commit cfecf7cc00f76258725c6279678339e392e5ba1e
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the scoped implementation commit.

## Findings

The native campaign uses logical observers. The selected campaign house is public to AI opponents, so applying that initial mask to seat zero would privilege other players. Match contacts use independent seat exploration and logical structure events. No passive detection of unknown enemies was added.

Command: cargo test --offline --lib stock_ornithopter -- --ignored
Result: pass
Evidence: Three passed. Native Atreides stages 2 through 9 scored 0 before scouting and 150, 200, 175, 225, 175, 275, 300, 300 after scouting both before and after changes. Direct publication of the reconstruction event also allowed acquisition.
Scope: Extracted campaign scenarios with a spawned aircraft, network shot and exploration.

Command: cargo test --offline
Result: pass
Evidence: 869 passed, including loopback and all three seat checks.
Scope: Automatic targets, projected visibility, manual contact requirement and workspace regressions.

Command: cargo check --offline --features graphical --bin openburseg
Result: pass
Evidence: Finished dev profile.
Scope: Graphical client build.

Command: git diff --check
Result: pass
Evidence: No output.
Scope: Edited Rust files.
