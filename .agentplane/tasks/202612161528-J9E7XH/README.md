---
id: "202612161528-J9E7XH"
title: "Restore the settings backdrop and prioritize save and load"
result_summary: "Settings presentation, navigation, and password input verified"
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
  updated_at: "2026-12-16T15:28:56.600Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T15:49:56.213Z"
  updated_by: "CODER"
  note: "735 default tests and two opt-in password routes passed. Optimized browser smoke, visual inspection, and source and provenance checks passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T15:49:56.679Z"
  updated_by: "EVALUATOR"
  note: "Verified settings artwork, navigation, and direct password input"
  evaluated_sha: "8f274a123cb0106f08cbd2ac45e7f7c29088776e"
  blueprint_digest: "65e09b250b33bb0b7b81de62cdccb981901d56837bd43748e410555a1d66fa7f"
  evidence_refs:
    - ".agentplane/tasks/202612161528-J9E7XH/README.md"
    - ".agentplane/tasks/202612161528-J9E7XH/quality/20261216-154956679-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612161528-J9E7XH/quality/20261216-154956679-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612161528-J9E7XH/quality/20261216-154956679-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612161528-J9E7XH/blueprint/resolved-snapshot.json"
    - "8f274a123cb0106f08cbd2ac45e7f7c29088776e"
    - "cargo test --offline --locked -p openburseg --features graphical"
    - "tools/smoke_web.cjs"
  findings:
    - "Desktop tests and Chromium confirm menu behavior and entry through both password routes. No storage paths or game data were changed."
commit:
  hash: "8f274a123cb0106f08cbd2ac45e7f7c29088776e"
  message: "✨ J9E7XH code: accept typed passwords and animate the Back cursor"
comments:
  -
    author: "CODER"
    body: "Start: Restore the settings backdrop and move saving and loading to the first rows."
  -
    author: "CODER"
    body: "Verified: Restored settings artwork and breadcrumbs, prioritized save and load actions, and verified the animated Back arrow and direct password input on desktop and Chromium."
events:
  -
    type: "status"
    at: "2026-12-16T15:28:57.003Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Restore the settings backdrop and move saving and loading to the first rows."
  -
    type: "verify"
    at: "2026-12-16T15:49:56.213Z"
    author: "CODER"
    state: "ok"
    note: "735 default tests and two opt-in password routes passed. Optimized browser smoke, visual inspection, and source and provenance checks passed."
  -
    type: "status"
    at: "2026-12-16T15:49:57.211Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Restored settings artwork and breadcrumbs, prioritized save and load actions, and verified the animated Back arrow and direct password input on desktop and Chromium."
doc_version: 3
doc_updated_at: "2026-12-16T15:49:57.212Z"
doc_updated_by: "CODER"
description: "Use the existing settings background across its pages and move Save and Load to the top; preserve storage behavior."
sections:
  Summary: "Restore the original settings backdrop and prioritize saving and loading."
  Scope: "Restore the settings backdrop, prioritize Save and Load, and select the second row by default. Add breadcrumbs, remove the old exit hints, center Back beneath the password field, and use the password cursor pulse for its arrow. Preserve Escape and allow direct letter input, Backspace editing, and physical Enter submission. Keep all storage paths and backends unchanged."
  Plan: "Draw active menu text over the shipped backdrop and recover pixels covered by baked labels. Place Back first on every settings page and open each page on its first actionable row. Prioritize Save and Load, preserve Escape, remove old exit hints and display settings breadcrumbs. Update keyboard and mouse verification."
  Verify Steps: |-
    1. Run `cargo test --offline --locked -p openburseg --features graphical` and check keyboard navigation, pointer selection, and background restoration.
    2. Run the Rust source checker and public provenance audit. Review the rendered settings layout using the existing local asset pack.
  Verification: |-
    Passed: cargo test --offline --locked -p openburseg --features graphical (735 tests, 100 ignored by default). Both opt-in desktop password routes passed. The optimized browser distribution passed the Chromium smoke test, including typed password input, Backspace, Enter, Escape, and settings audio. Verified the restored backdrop, breadcrumb headers, first-row Back actions, and centered pulsing Back arrow on the password screen. The source checker, public provenance audit and git diff --check passed. Storage paths and backends were unchanged.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T15:49:56.213Z — VERIFY — ok

    By: CODER

    Note: 735 default tests and two opt-in password routes passed. Optimized browser smoke, visual inspection, and source and provenance checks passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T15:49:55.948Z, excerpt_hash=sha256:9327f6ee142a86f1828b5a548ee7f713a9b47e18143fad57e0b604c06edaaae3

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161528-J9E7XH/blueprint/resolved-snapshot.json
    - old_digest: 65e09b250b33bb0b7b81de62cdccb981901d56837bd43748e410555a1d66fa7f
    - current_digest: 65e09b250b33bb0b7b81de62cdccb981901d56837bd43748e410555a1d66fa7f
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161528-J9E7XH

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612161528-J9E7XH
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the scoped commit."
  Findings: "No storage changes requested."
id_source: "generated"
---
## Summary

Restore the original settings backdrop and prioritize saving and loading.

## Scope

Restore the settings backdrop, prioritize Save and Load, and select the second row by default. Add breadcrumbs, remove the old exit hints, center Back beneath the password field, and use the password cursor pulse for its arrow. Preserve Escape and allow direct letter input, Backspace editing, and physical Enter submission. Keep all storage paths and backends unchanged.

## Plan

Draw active menu text over the shipped backdrop and recover pixels covered by baked labels. Place Back first on every settings page and open each page on its first actionable row. Prioritize Save and Load, preserve Escape, remove old exit hints and display settings breadcrumbs. Update keyboard and mouse verification.

## Verify Steps

1. Run `cargo test --offline --locked -p openburseg --features graphical` and check keyboard navigation, pointer selection, and background restoration.
2. Run the Rust source checker and public provenance audit. Review the rendered settings layout using the existing local asset pack.

## Verification

Passed: cargo test --offline --locked -p openburseg --features graphical (735 tests, 100 ignored by default). Both opt-in desktop password routes passed. The optimized browser distribution passed the Chromium smoke test, including typed password input, Backspace, Enter, Escape, and settings audio. Verified the restored backdrop, breadcrumb headers, first-row Back actions, and centered pulsing Back arrow on the password screen. The source checker, public provenance audit and git diff --check passed. Storage paths and backends were unchanged.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T15:49:56.213Z — VERIFY — ok

By: CODER

Note: 735 default tests and two opt-in password routes passed. Optimized browser smoke, visual inspection, and source and provenance checks passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T15:49:55.948Z, excerpt_hash=sha256:9327f6ee142a86f1828b5a548ee7f713a9b47e18143fad57e0b604c06edaaae3

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161528-J9E7XH/blueprint/resolved-snapshot.json
- old_digest: 65e09b250b33bb0b7b81de62cdccb981901d56837bd43748e410555a1d66fa7f
- current_digest: 65e09b250b33bb0b7b81de62cdccb981901d56837bd43748e410555a1d66fa7f
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161528-J9E7XH

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612161528-J9E7XH
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the scoped commit.

## Findings

No storage changes requested.
