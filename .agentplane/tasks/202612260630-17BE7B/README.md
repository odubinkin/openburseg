---
id: "202612260630-17BE7B"
title: "Match adaptive pointer size and contrast to the game HUD"
result_summary: "Matched adaptive cursors to the approved 32px white artwork and verified release notes and version 0.4.5."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 10
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-26T06:31:02.019Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-26T06:34:44.560Z"
  updated_by: "CODER"
  note: "Matched adaptive cursors to the approved 32px white artwork and verified release notes and version 0.4.5."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-26T06:34:29.555Z"
  updated_by: "EVALUATOR"
  note: "Approved artwork matches actual packed sprites and release metadata."
  evaluated_sha: "1cada605e501f13965d28ef6fc7b1e584aa12633"
  blueprint_digest: "956e3987a32ed38511bfef27a28ba04b6e07e869a07f0f96d006d0afcfdd32a3"
  evidence_refs:
    - ".agentplane/tasks/202612260630-17BE7B/README.md"
    - ".agentplane/tasks/202612260630-17BE7B/quality/20261226-063429555-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612260630-17BE7B/quality/20261226-063429555-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612260630-17BE7B/quality/20261226-063429555-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612260630-17BE7B/blueprint/resolved-snapshot.json"
    - "cargo test --offline --locked --lib --bins --features graphical"
    - "docs/releases/v0.4.5.md"
  findings:
    - "Eight tiles mirrored vertically provide a 32px frame without expanding cursor banks."
commit:
  hash: "1cada605e501f13965d28ef6fc7b1e584aa12633"
  message: "🎨 17BE7B code: match adaptive pointers to the white 32px battlefield cursors"
comments:
  -
    author: "CODER"
    body: "Start: Prepare original white cursor artwork and local approval previews, with no commits until approved."
  -
    author: "CODER"
    body: "Verified: Matched adaptive cursors to the approved 32px white artwork and verified release notes and version 0.4.5.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-26T06:31:02.404Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Prepare original white cursor artwork and local approval previews, with no commits until approved."
  -
    type: "verify"
    at: "2026-12-26T06:34:29.255Z"
    author: "CODER"
    state: "ok"
    note: "Command: cargo test --offline --locked --lib --bins --features graphical. Result: pass. Evidence: 818 passed, 104 ignored. Scope: cursor, pointer and workspace. Command: target/cursor-review-17BE7B/check and local comparison. Result: pass. Evidence: 2048 pixels match approved artwork at 1x and 5x with a centered hotspot. Scope: both packed and mirrored sprites. Command: git diff --cached --check, node .agentplane/policy/check-routing.mjs and ap doctor. Result: pass. Evidence: no errors or warnings from doctor, no extracted assets staged. Scope: release and repository hygiene."
  -
    type: "verify"
    at: "2026-12-26T06:34:44.560Z"
    author: "CODER"
    state: "ok"
    note: "Matched adaptive cursors to the approved 32px white artwork and verified release notes and version 0.4.5."
  -
    type: "status"
    at: "2026-12-26T06:34:44.657Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Matched adaptive cursors to the approved 32px white artwork and verified release notes and version 0.4.5.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-26T06:34:44.657Z"
doc_updated_by: "CODER"
description: "Author larger white move and entry pointers, check synthetic rendering and present local comparisons for user review before any commit."
sections:
  Summary: |-
    Match adaptive pointer size and contrast to the game HUD

    Author larger white move and entry pointers, check synthetic rendering and present local comparisons for user review before any commit.
  Scope: |-
    - In scope: Author larger white move and entry pointers, check synthetic rendering and present local comparisons for user review before any commit.
    - Out of scope: unrelated refactors not required for "Match adaptive pointer size and contrast to the game HUD".
  Plan: "Redraw both contextual icons as 32px white pointers with dark contours. Verify projected tiles, show local comparisons and wait for approval before any git commit."
  Verify Steps: |-
    1. Run offline synthetic cursor and pointer tests. Verify 32px frame, hotspot, palette and tile coverage.
    2. Compare local original cursors with authored art at 1x and enlarged on light and dark backgrounds. Keep comparisons ignored and require user approval before committing.
    3. Check git diff --check and status for asset exclusion.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-26T06:34:29.255Z — VERIFY — ok

    By: CODER

    Note: Command: cargo test --offline --locked --lib --bins --features graphical. Result: pass. Evidence: 818 passed, 104 ignored. Scope: cursor, pointer and workspace. Command: target/cursor-review-17BE7B/check and local comparison. Result: pass. Evidence: 2048 pixels match approved artwork at 1x and 5x with a centered hotspot. Scope: both packed and mirrored sprites. Command: git diff --cached --check, node .agentplane/policy/check-routing.mjs and ap doctor. Result: pass. Evidence: no errors or warnings from doctor, no extracted assets staged. Scope: release and repository hygiene.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-26T06:34:24.830Z, excerpt_hash=sha256:a196dd49b64c3c910b91ea5c627be88630b0fcd668a187d2a2e53ffe9fca4fcb

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612260630-17BE7B/blueprint/resolved-snapshot.json
    - old_digest: 956e3987a32ed38511bfef27a28ba04b6e07e869a07f0f96d006d0afcfdd32a3
    - current_digest: 956e3987a32ed38511bfef27a28ba04b6e07e869a07f0f96d006d0afcfdd32a3
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612260630-17BE7B

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612260630-17BE7B
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-26T06:34:44.560Z — VERIFY — ok

    By: CODER

    Note: Matched adaptive cursors to the approved 32px white artwork and verified release notes and version 0.4.5.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-26T06:34:29.315Z, excerpt_hash=sha256:a196dd49b64c3c910b91ea5c627be88630b0fcd668a187d2a2e53ffe9fca4fcb

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612260630-17BE7B/blueprint/resolved-snapshot.json
    - old_digest: 956e3987a32ed38511bfef27a28ba04b6e07e869a07f0f96d006d0afcfdd32a3
    - current_digest: 956e3987a32ed38511bfef27a28ba04b6e07e869a07f0f96d006d0afcfdd32a3
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612260630-17BE7B

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612260630-17BE7B --result verified-202612260630-17BE7B --commit 8121340d03028b548a164037b497a0653ffb2890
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
  Findings: "User approved local comparison images before commits and requested tagging the final close commit and pushing main and v0.4.5. No active incidents. Release plan: version=0.4.5, tag=v0.4.5, scope=sidebar shortcuts and adaptive cursors. Command: ap release plan --patch. Result: unavailable outside framework checkout. Evidence: E_USAGE framework-only command. Scope: use project Cargo and Git release contract as for v0.4.4. Command: cargo metadata --offline --locked --no-deps --format-version 1, cargo tree --offline --locked -p openburseg --depth 0 and test -s docs/releases/v0.4.5.md. Result: pass. Evidence: both report 0.4.5, notes present, tag available. Scope: desktop version and release notes. Local visual comparisons are ignored in target."
id_source: "generated"
---
## Summary

Match adaptive pointer size and contrast to the game HUD

Author larger white move and entry pointers, check synthetic rendering and present local comparisons for user review before any commit.

## Scope

- In scope: Author larger white move and entry pointers, check synthetic rendering and present local comparisons for user review before any commit.
- Out of scope: unrelated refactors not required for "Match adaptive pointer size and contrast to the game HUD".

## Plan

Redraw both contextual icons as 32px white pointers with dark contours. Verify projected tiles, show local comparisons and wait for approval before any git commit.

## Verify Steps

1. Run offline synthetic cursor and pointer tests. Verify 32px frame, hotspot, palette and tile coverage.
2. Compare local original cursors with authored art at 1x and enlarged on light and dark backgrounds. Keep comparisons ignored and require user approval before committing.
3. Check git diff --check and status for asset exclusion.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-26T06:34:29.255Z — VERIFY — ok

By: CODER

Note: Command: cargo test --offline --locked --lib --bins --features graphical. Result: pass. Evidence: 818 passed, 104 ignored. Scope: cursor, pointer and workspace. Command: target/cursor-review-17BE7B/check and local comparison. Result: pass. Evidence: 2048 pixels match approved artwork at 1x and 5x with a centered hotspot. Scope: both packed and mirrored sprites. Command: git diff --cached --check, node .agentplane/policy/check-routing.mjs and ap doctor. Result: pass. Evidence: no errors or warnings from doctor, no extracted assets staged. Scope: release and repository hygiene.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-26T06:34:24.830Z, excerpt_hash=sha256:a196dd49b64c3c910b91ea5c627be88630b0fcd668a187d2a2e53ffe9fca4fcb

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612260630-17BE7B/blueprint/resolved-snapshot.json
- old_digest: 956e3987a32ed38511bfef27a28ba04b6e07e869a07f0f96d006d0afcfdd32a3
- current_digest: 956e3987a32ed38511bfef27a28ba04b6e07e869a07f0f96d006d0afcfdd32a3
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612260630-17BE7B

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612260630-17BE7B
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-26T06:34:44.560Z — VERIFY — ok

By: CODER

Note: Matched adaptive cursors to the approved 32px white artwork and verified release notes and version 0.4.5.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-26T06:34:29.315Z, excerpt_hash=sha256:a196dd49b64c3c910b91ea5c627be88630b0fcd668a187d2a2e53ffe9fca4fcb

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612260630-17BE7B/blueprint/resolved-snapshot.json
- old_digest: 956e3987a32ed38511bfef27a28ba04b6e07e869a07f0f96d006d0afcfdd32a3
- current_digest: 956e3987a32ed38511bfef27a28ba04b6e07e869a07f0f96d006d0afcfdd32a3
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612260630-17BE7B

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612260630-17BE7B --result verified-202612260630-17BE7B --commit 8121340d03028b548a164037b497a0653ffb2890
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

User approved local comparison images before commits and requested tagging the final close commit and pushing main and v0.4.5. No active incidents. Release plan: version=0.4.5, tag=v0.4.5, scope=sidebar shortcuts and adaptive cursors. Command: ap release plan --patch. Result: unavailable outside framework checkout. Evidence: E_USAGE framework-only command. Scope: use project Cargo and Git release contract as for v0.4.4. Command: cargo metadata --offline --locked --no-deps --format-version 1, cargo tree --offline --locked -p openburseg --depth 0 and test -s docs/releases/v0.4.5.md. Result: pass. Evidence: both report 0.4.5, notes present, tag available. Scope: desktop version and release notes. Local visual comparisons are ignored in target.
