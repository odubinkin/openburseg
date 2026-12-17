---
id: "202612171347-V0D340"
title: "Restore primary click actions in Modern mouse controls"
result_summary: "Restore Modern click orders and cancel with both handedness mappings"
status: "DONE"
priority: "high"
owner: "CODER"
revision: 9
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check"
  - "cargo test --offline --locked --all-features --bin openburseg host::tests::pointer"
  - "git diff --check"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T13:47:52.427Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T13:52:13.542Z"
  updated_by: "CODER"
  note: "Restore Modern click orders and cancel with both handedness mappings"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T13:52:02.410Z"
  updated_by: "EVALUATOR"
  note: "Modern input now uses primary clicks for orders and secondary clicks for cancellation."
  evaluated_sha: "575b87be5d068bcb3a17260d54b4e500abefbcfe"
  blueprint_digest: "57b850f083e2522143278b64cb02304b5413433a1890b2caf27144595b317e98"
  evidence_refs:
    - ".agentplane/tasks/202612171347-V0D340/README.md"
    - ".agentplane/tasks/202612171347-V0D340/quality/20261217-135202410-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612171347-V0D340/quality/20261217-135202410-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612171347-V0D340/quality/20261217-135202410-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612171347-V0D340/blueprint/resolved-snapshot.json"
    - "575b87be5d068bcb3a17260d54b4e500abefbcfe"
    - "target/V0D340-pointer.log"
    - "target/V0D340-group.log"
  findings:
    - "Seven public host pointer tests passed, including both handedness layouts, drag cancellation, Classic behavior, and orders in the displayed Extended view."
    - "The world group test and source checker passed."
commit:
  hash: "575b87be5d068bcb3a17260d54b4e500abefbcfe"
  message: "🎮 V0D340 code: use primary clicks for Modern orders and secondary clicks to cancel"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: Modern primary click selects and orders, secondary click cancels, and the targeted host and world tests pass."
events:
  -
    type: "status"
    at: "2026-12-17T13:47:58.873Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-17T13:51:47.031Z"
    author: "CODER"
    state: "ok"
    note: "The Modern primary and secondary gestures work in both handedness modes, including selection, group orders, drag cancellation, and zoomed targeting."
  -
    type: "verify"
    at: "2026-12-17T13:52:13.542Z"
    author: "CODER"
    state: "ok"
    note: "Restore Modern click orders and cancel with both handedness mappings"
  -
    type: "status"
    at: "2026-12-17T13:52:13.703Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Modern primary click selects and orders, secondary click cancels, and the targeted host and world tests pass."
doc_version: 3
doc_updated_at: "2026-12-17T13:52:13.703Z"
doc_updated_by: "CODER"
description: "Route Modern mouse selection and contextual orders through the primary button and cancellation through the secondary button, retaining drag selection and handedness."
sections:
  Summary: |-
    Restore primary click actions in Modern mouse controls

    Route Modern mouse selection and contextual orders through the primary button and cancellation through the secondary button, retaining drag selection and handedness.
  Scope: |-
    - In scope: Route Modern mouse selection and contextual orders through the primary button and cancellation through the secondary button, retaining drag selection and handedness.
    - Out of scope: unrelated refactors not required for "Restore primary click actions in Modern mouse controls".
  Plan: "Use the primary click for selection and contextual orders in Modern controls and the secondary press for cancellation. Keep frame-latched gestures, the handedness preference, the drag box, and Classic input. Update the focused host tests and note the policy in the existing controls guide."
  Verify Steps: |-
    1. Run `cargo test --offline --locked --all-features --bin openburseg host::tests::pointer`. Check physical button mapping in both handedness modes, contextual orders, cancellation, selection and drag behavior, and displayed projection targeting.
    2. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check`. Expect zero source layout and Rustdoc violations.
    3. Run `git diff --check`. Expect no whitespace errors. The dependent version and integration task reruns public CI including the browser smoke checks.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T13:51:47.031Z — VERIFY — ok

    By: CODER

    Note: The Modern primary and secondary gestures work in both handedness modes, including selection, group orders, drag cancellation, and zoomed targeting.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T13:47:58.873Z, excerpt_hash=sha256:3a09e417281c52e72c35d9019f1d5e37eea0baeb8b469b2919f7561994d6c05d

    Details:

    Command: cargo test --offline --locked --all-features --bin openburseg host::tests::pointer
    Result: pass. Evidence: seven passed, three native-data tests ignored by the public suite. Scope: both handedness mappings, primary click, selection rectangle, secondary cancellation, Classic mapping and displayed projection.

    Command: cargo test --offline --locked --all-features --lib world::control::group
    Result: pass. Evidence: the group test covers two movement targets, enemy targeting, selection cancellation and switching to a different friendly unit.

    Command: cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check
    Result: pass. Evidence: 290 production Rust files and 95 test-only Rust files validated with zero violations. Scope: source layout and Rustdoc.

    Command: git diff --check
    Result: pass. Scope: Modern mouse change, targeted tests and the existing controls guide.

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171347-V0D340/blueprint/resolved-snapshot.json
    - old_digest: 57b850f083e2522143278b64cb02304b5413433a1890b2caf27144595b317e98
    - current_digest: 57b850f083e2522143278b64cb02304b5413433a1890b2caf27144595b317e98
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612171347-V0D340

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612171347-V0D340
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-17T13:52:13.542Z — VERIFY — ok

    By: CODER

    Note: Restore Modern click orders and cancel with both handedness mappings
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T13:51:47.119Z, excerpt_hash=sha256:3a09e417281c52e72c35d9019f1d5e37eea0baeb8b469b2919f7561994d6c05d

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171347-V0D340/blueprint/resolved-snapshot.json
    - old_digest: 57b850f083e2522143278b64cb02304b5413433a1890b2caf27144595b317e98
    - current_digest: 57b850f083e2522143278b64cb02304b5413433a1890b2caf27144595b317e98
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612171347-V0D340

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612171347-V0D340 --result verified-202612171347-V0D340 --commit bc6f94f57676e72c3c9d6029eda29cd5153f7e47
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
  Findings: ""
id_source: "generated"
---
## Summary

Restore primary click actions in Modern mouse controls

Route Modern mouse selection and contextual orders through the primary button and cancellation through the secondary button, retaining drag selection and handedness.

## Scope

- In scope: Route Modern mouse selection and contextual orders through the primary button and cancellation through the secondary button, retaining drag selection and handedness.
- Out of scope: unrelated refactors not required for "Restore primary click actions in Modern mouse controls".

## Plan

Use the primary click for selection and contextual orders in Modern controls and the secondary press for cancellation. Keep frame-latched gestures, the handedness preference, the drag box, and Classic input. Update the focused host tests and note the policy in the existing controls guide.

## Verify Steps

1. Run `cargo test --offline --locked --all-features --bin openburseg host::tests::pointer`. Check physical button mapping in both handedness modes, contextual orders, cancellation, selection and drag behavior, and displayed projection targeting.
2. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check`. Expect zero source layout and Rustdoc violations.
3. Run `git diff --check`. Expect no whitespace errors. The dependent version and integration task reruns public CI including the browser smoke checks.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T13:51:47.031Z — VERIFY — ok

By: CODER

Note: The Modern primary and secondary gestures work in both handedness modes, including selection, group orders, drag cancellation, and zoomed targeting.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T13:47:58.873Z, excerpt_hash=sha256:3a09e417281c52e72c35d9019f1d5e37eea0baeb8b469b2919f7561994d6c05d

Details:

Command: cargo test --offline --locked --all-features --bin openburseg host::tests::pointer
Result: pass. Evidence: seven passed, three native-data tests ignored by the public suite. Scope: both handedness mappings, primary click, selection rectangle, secondary cancellation, Classic mapping and displayed projection.

Command: cargo test --offline --locked --all-features --lib world::control::group
Result: pass. Evidence: the group test covers two movement targets, enemy targeting, selection cancellation and switching to a different friendly unit.

Command: cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check
Result: pass. Evidence: 290 production Rust files and 95 test-only Rust files validated with zero violations. Scope: source layout and Rustdoc.

Command: git diff --check
Result: pass. Scope: Modern mouse change, targeted tests and the existing controls guide.

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171347-V0D340/blueprint/resolved-snapshot.json
- old_digest: 57b850f083e2522143278b64cb02304b5413433a1890b2caf27144595b317e98
- current_digest: 57b850f083e2522143278b64cb02304b5413433a1890b2caf27144595b317e98
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612171347-V0D340

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612171347-V0D340
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-17T13:52:13.542Z — VERIFY — ok

By: CODER

Note: Restore Modern click orders and cancel with both handedness mappings
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T13:51:47.119Z, excerpt_hash=sha256:3a09e417281c52e72c35d9019f1d5e37eea0baeb8b469b2919f7561994d6c05d

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171347-V0D340/blueprint/resolved-snapshot.json
- old_digest: 57b850f083e2522143278b64cb02304b5413433a1890b2caf27144595b317e98
- current_digest: 57b850f083e2522143278b64cb02304b5413433a1890b2caf27144595b317e98
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612171347-V0D340

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612171347-V0D340 --result verified-202612171347-V0D340 --commit bc6f94f57676e72c3c9d6029eda29cd5153f7e47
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
