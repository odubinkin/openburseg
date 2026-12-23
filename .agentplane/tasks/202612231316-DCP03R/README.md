---
id: "202612231316-DCP03R"
title: "Allow building entry with friendly attacks disabled and release 0.4.4"
result_summary: "Restored building entry with friendly attacks blocked and published v0.4.4"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 11
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-23T13:17:00.510Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-23T13:20:34.688Z"
  updated_by: "CODER"
  note: "Restored building entry with friendly attacks blocked and published v0.4.4"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-23T13:20:27.468Z"
  updated_by: "EVALUATOR"
  note: "Protected building clicks use existing admission rules per unit, with both input paths covered."
  evaluated_sha: "bb62987dfee4e2b48f5611e42e6ec41232dd35a2"
  blueprint_digest: "72ba68eaf8c2bbfb9d07a68a2ab4e5fa4aa8b37e12e26914d5c37f75a9ca01a1"
  evidence_refs:
    - ".agentplane/tasks/202612231316-DCP03R/README.md"
    - ".agentplane/tasks/202612231316-DCP03R/quality/20261223-132027468-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612231316-DCP03R/quality/20261223-132027468-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612231316-DCP03R/quality/20261223-132027468-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612231316-DCP03R/blueprint/resolved-snapshot.json"
    - "src/world/control/group.rs"
    - "bb62987dfee4"
  findings:
    - "Mixed selections preserve previous orders for incompatible units. Release tag matches Cargo."
commit:
  hash: "bb62987dfee4e2b48f5611e42e6ec41232dd35a2"
  message: "🐛 DCP03R code: allow building entry with friendly attacks disabled in 0.4.4"
comments:
  -
    author: "CODER"
    body: "Start: Preserve valid facility orders in both control schemes, test protection and publish the approved patch tag."
  -
    author: "CODER"
    body: "Verified: Restored building entry with friendly attacks blocked and published v0.4.4. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-23T13:17:00.900Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Preserve valid facility orders in both control schemes, test protection and publish the approved patch tag."
  -
    type: "verify"
    at: "2026-12-23T13:20:21.540Z"
    author: "CODER"
    state: "ok"
    note: "835 tests passed, 112 ignored. Source check, Cargo version, notes and diff passed. Remote v0.4.4 resolves to bb62987dfee4."
  -
    type: "verify"
    at: "2026-12-23T13:20:27.813Z"
    author: "CODER"
    state: "ok"
    note: "Restored building entry with friendly attacks blocked and published v0.4.4"
  -
    type: "verify"
    at: "2026-12-23T13:20:34.688Z"
    author: "CODER"
    state: "ok"
    note: "Restored building entry with friendly attacks blocked and published v0.4.4"
  -
    type: "status"
    at: "2026-12-23T13:20:34.900Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Restored building entry with friendly attacks blocked and published v0.4.4. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-23T13:20:34.901Z"
doc_updated_by: "CODER"
description: "Keep valid refinery, repair and capture orders while blocking friendly attacks. Test controls and publish v0.4.4."
sections:
  Summary: |-
    Allow building entry with friendly attacks disabled and release 0.4.4

    Keep valid refinery, repair and capture orders while blocking friendly attacks. Test controls and publish v0.4.4.
  Scope: |-
    - In scope: Keep valid refinery, repair and capture orders while blocking friendly attacks. Test controls and publish v0.4.4.
    - Out of scope: unrelated refactors not required for "Allow building entry with friendly attacks disabled and release 0.4.4".
  Plan: "Use existing entry rules in both input paths. Cover mixed groups and capture. Release plan: version=0.4.4, tag=v0.4.4, scope=OpenBurseg Cargo package, desktop release notes and Git tag."
  Verify Steps: |-
    1. Run cargo test --offline --locked --workspace --features graphical to check facility orders, capture, mixed groups and protected buildings.
    2. Check Cargo metadata, release notes, git diff --check and remote v0.4.4 tag parity.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-23T13:20:21.540Z — VERIFY — ok

    By: CODER

    Note: 835 tests passed, 112 ignored. Source check, Cargo version, notes and diff passed. Remote v0.4.4 resolves to bb62987dfee4.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T13:20:21.276Z, excerpt_hash=sha256:13f06468600e3a99dc6bcfc33417c931e14794796d3029fe8ac1e3abd04725b4

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231316-DCP03R/blueprint/resolved-snapshot.json
    - old_digest: 72ba68eaf8c2bbfb9d07a68a2ab4e5fa4aa8b37e12e26914d5c37f75a9ca01a1
    - current_digest: 72ba68eaf8c2bbfb9d07a68a2ab4e5fa4aa8b37e12e26914d5c37f75a9ca01a1
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612231316-DCP03R

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612231316-DCP03R
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-23T13:20:27.813Z — VERIFY — ok

    By: CODER

    Note: Restored building entry with friendly attacks blocked and published v0.4.4
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T13:20:21.592Z, excerpt_hash=sha256:13f06468600e3a99dc6bcfc33417c931e14794796d3029fe8ac1e3abd04725b4

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231316-DCP03R/blueprint/resolved-snapshot.json
    - old_digest: 72ba68eaf8c2bbfb9d07a68a2ab4e5fa4aa8b37e12e26914d5c37f75a9ca01a1
    - current_digest: 72ba68eaf8c2bbfb9d07a68a2ab4e5fa4aa8b37e12e26914d5c37f75a9ca01a1
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612231316-DCP03R

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612231316-DCP03R --result verified-202612231316-DCP03R --commit bb62987dfee4e2b48f5611e42e6ec41232dd35a2
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-23T13:20:34.688Z — VERIFY — ok

    By: CODER

    Note: Restored building entry with friendly attacks blocked and published v0.4.4
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T13:20:27.867Z, excerpt_hash=sha256:13f06468600e3a99dc6bcfc33417c931e14794796d3029fe8ac1e3abd04725b4

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231316-DCP03R/blueprint/resolved-snapshot.json
    - old_digest: 72ba68eaf8c2bbfb9d07a68a2ab4e5fa4aa8b37e12e26914d5c37f75a9ca01a1
    - current_digest: 72ba68eaf8c2bbfb9d07a68a2ab4e5fa4aa8b37e12e26914d5c37f75a9ca01a1
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612231316-DCP03R

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612231316-DCP03R --result verified-202612231316-DCP03R --commit 949ad1f83f4a475f8dfa2863436a4b4833c8aa0e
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
    Command: cargo test --offline --locked --workspace --features graphical. Result: pass. Evidence: 835 passed, 112 ignored, 0 failed. Scope: classic and modern facility orders, capture, mixed group and friendly fire regression coverage with synthetic fixtures. No manual gameplay session.
    Command: cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check and git diff --cached --check. Result: pass. Evidence: 1178 paths, clean diff. Scope: layout and documentation.
    Command: ap release plan --patch. Result: fail. Evidence: framework-only command. Scope: used Cargo and Git for this Rust desktop release as for v0.4.3. Node pre-push scripts are absent.
    Command: cargo metadata --offline --locked --no-deps --format-version 1, cargo tree --offline --locked -p openburseg --depth 0 and test -s docs/releases/v0.4.4.md. Result: pass. Evidence: 0.4.4 and nonempty notes. Scope: desktop release parity.
    Command: git push origin refs/tags/v0.4.4 and git ls-remote origin 'refs/tags/v0.4.4^{}'. Result: pass. Evidence: bb62987dfee4. Scope: tag only.
id_source: "generated"
---
## Summary

Allow building entry with friendly attacks disabled and release 0.4.4

Keep valid refinery, repair and capture orders while blocking friendly attacks. Test controls and publish v0.4.4.

## Scope

- In scope: Keep valid refinery, repair and capture orders while blocking friendly attacks. Test controls and publish v0.4.4.
- Out of scope: unrelated refactors not required for "Allow building entry with friendly attacks disabled and release 0.4.4".

## Plan

Use existing entry rules in both input paths. Cover mixed groups and capture. Release plan: version=0.4.4, tag=v0.4.4, scope=OpenBurseg Cargo package, desktop release notes and Git tag.

## Verify Steps

1. Run cargo test --offline --locked --workspace --features graphical to check facility orders, capture, mixed groups and protected buildings.
2. Check Cargo metadata, release notes, git diff --check and remote v0.4.4 tag parity.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-23T13:20:21.540Z — VERIFY — ok

By: CODER

Note: 835 tests passed, 112 ignored. Source check, Cargo version, notes and diff passed. Remote v0.4.4 resolves to bb62987dfee4.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T13:20:21.276Z, excerpt_hash=sha256:13f06468600e3a99dc6bcfc33417c931e14794796d3029fe8ac1e3abd04725b4

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231316-DCP03R/blueprint/resolved-snapshot.json
- old_digest: 72ba68eaf8c2bbfb9d07a68a2ab4e5fa4aa8b37e12e26914d5c37f75a9ca01a1
- current_digest: 72ba68eaf8c2bbfb9d07a68a2ab4e5fa4aa8b37e12e26914d5c37f75a9ca01a1
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612231316-DCP03R

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612231316-DCP03R
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-23T13:20:27.813Z — VERIFY — ok

By: CODER

Note: Restored building entry with friendly attacks blocked and published v0.4.4
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T13:20:21.592Z, excerpt_hash=sha256:13f06468600e3a99dc6bcfc33417c931e14794796d3029fe8ac1e3abd04725b4

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231316-DCP03R/blueprint/resolved-snapshot.json
- old_digest: 72ba68eaf8c2bbfb9d07a68a2ab4e5fa4aa8b37e12e26914d5c37f75a9ca01a1
- current_digest: 72ba68eaf8c2bbfb9d07a68a2ab4e5fa4aa8b37e12e26914d5c37f75a9ca01a1
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612231316-DCP03R

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612231316-DCP03R --result verified-202612231316-DCP03R --commit bb62987dfee4e2b48f5611e42e6ec41232dd35a2
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-23T13:20:34.688Z — VERIFY — ok

By: CODER

Note: Restored building entry with friendly attacks blocked and published v0.4.4
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T13:20:27.867Z, excerpt_hash=sha256:13f06468600e3a99dc6bcfc33417c931e14794796d3029fe8ac1e3abd04725b4

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231316-DCP03R/blueprint/resolved-snapshot.json
- old_digest: 72ba68eaf8c2bbfb9d07a68a2ab4e5fa4aa8b37e12e26914d5c37f75a9ca01a1
- current_digest: 72ba68eaf8c2bbfb9d07a68a2ab4e5fa4aa8b37e12e26914d5c37f75a9ca01a1
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612231316-DCP03R

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612231316-DCP03R --result verified-202612231316-DCP03R --commit 949ad1f83f4a475f8dfa2863436a4b4833c8aa0e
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

Command: cargo test --offline --locked --workspace --features graphical. Result: pass. Evidence: 835 passed, 112 ignored, 0 failed. Scope: classic and modern facility orders, capture, mixed group and friendly fire regression coverage with synthetic fixtures. No manual gameplay session.
Command: cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check and git diff --cached --check. Result: pass. Evidence: 1178 paths, clean diff. Scope: layout and documentation.
Command: ap release plan --patch. Result: fail. Evidence: framework-only command. Scope: used Cargo and Git for this Rust desktop release as for v0.4.3. Node pre-push scripts are absent.
Command: cargo metadata --offline --locked --no-deps --format-version 1, cargo tree --offline --locked -p openburseg --depth 0 and test -s docs/releases/v0.4.4.md. Result: pass. Evidence: 0.4.4 and nonempty notes. Scope: desktop release parity.
Command: git push origin refs/tags/v0.4.4 and git ls-remote origin 'refs/tags/v0.4.4^{}'. Result: pass. Evidence: bb62987dfee4. Scope: tag only.
