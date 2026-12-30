---
id: "202612300833-8B5N6W"
title: "Sharpen desktop ROM prompt text"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 12
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-30T08:33:45.167Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-30T08:36:12.581Z"
  updated_by: "CODER"
  note: "Confirmed selected Retina output byte for byte. Native build, 156 graphical tests and formatting checks passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-30T08:36:13.354Z"
  updated_by: "EVALUATOR"
  note: "Only desktop prompt typography changed and matches the selected Retina preview."
  evaluated_sha: "9a2727db2e4b6d9dbceef8a5aee95f6864bf7f73"
  blueprint_digest: "05529b614713a548fa307c7c24c366b8cd31c27fe9511d3837382c28a0a31dfb"
  evidence_refs:
    - ".agentplane/tasks/202612300833-8B5N6W/README.md"
    - ".agentplane/tasks/202612300833-8B5N6W/quality/20261230-083613354-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612300833-8B5N6W/quality/20261230-083613354-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612300833-8B5N6W/quality/20261230-083613354-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612300833-8B5N6W/blueprint/resolved-snapshot.json"
    - "target/rom-preview/sharp-2x.png"
    - "target/sharp-tests.log"
  findings:
    - "Both sample densities fit the complete digest. Retina output reproduced exactly. No new dependencies."
commit: null
comments:
  -
    author: "CODER"
    body: "Start: Compare and improve native prompt typography without replacing the font."
events:
  -
    type: "status"
    at: "2026-12-30T08:33:45.548Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Compare and improve native prompt typography without replacing the font."
  -
    type: "verify"
    at: "2026-12-30T08:36:12.581Z"
    author: "CODER"
    state: "ok"
    note: "Confirmed selected Retina output byte for byte. Native build, 156 graphical tests and formatting checks passed."
doc_version: 3
doc_updated_at: "2026-12-30T08:36:12.655Z"
doc_updated_by: "CODER"
description: "Improve built-in font readability in the native ROM prompt using pixel-aligned text without new dependencies."
sections:
  Summary: "Sharpen native ROM dialog text at normal and high DPI."
  Scope: "Native ROM prompt typography only. Keep existing font and dependencies."
  Plan: "Compare raster sizes for the built-in font, align native prompt text to physical pixels and verify the result."
  Verify Steps: "Compare local before and after renders at normal and high DPI. Check error text and hashes. Run graphical host tests, rustfmt on the edited file and git diff --check."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-30T08:36:12.581Z — VERIFY — ok

    By: CODER

    Note: Confirmed selected Retina output byte for byte. Native build, 156 graphical tests and formatting checks passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T08:36:12.217Z, excerpt_hash=sha256:4afbdebf048f8bab7583e4b7044be05847520357f1735f8c009394128927fdb1

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300833-8B5N6W/blueprint/resolved-snapshot.json
    - old_digest: 05529b614713a548fa307c7c24c366b8cd31c27fe9511d3837382c28a0a31dfb
    - current_digest: 05529b614713a548fa307c7c24c366b8cd31c27fe9511d3837382c28a0a31dfb
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300833-8B5N6W

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612300833-8B5N6W
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the typography commit."
  Findings: |-
    Command: bash target/rom-preview/render-sharp.sh && RETINA=1 target/rom-preview/sharp-shot
    Result: pass. Evidence: compared 960x672 and 1920x1344 native renders with earlier captures. Both hashes and error text fit. Scope: desktop ROM prompt.
    Command: cmp target/rom-preview/selected-retina.png target/rom-preview/sharp-2x.png
    Result: pass. Evidence: repeated Retina render identical to the selected preview. Scope: first launch using high DPI.
    Command: cargo test --offline --locked --features graphical --bin openburseg
    Result: pass. Evidence: 156 passed, one device-specific test ignored by default. Scope: graphical host.
    Command: rustfmt --check --edition 2021 src/bin/host/native_launch.rs && git diff --check
    Result: pass. Evidence: no diagnostics. Scope: modified source.
id_source: "generated"
---
## Summary

Sharpen native ROM dialog text at normal and high DPI.

## Scope

Native ROM prompt typography only. Keep existing font and dependencies.

## Plan

Compare raster sizes for the built-in font, align native prompt text to physical pixels and verify the result.

## Verify Steps

Compare local before and after renders at normal and high DPI. Check error text and hashes. Run graphical host tests, rustfmt on the edited file and git diff --check.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-30T08:36:12.581Z — VERIFY — ok

By: CODER

Note: Confirmed selected Retina output byte for byte. Native build, 156 graphical tests and formatting checks passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T08:36:12.217Z, excerpt_hash=sha256:4afbdebf048f8bab7583e4b7044be05847520357f1735f8c009394128927fdb1

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300833-8B5N6W/blueprint/resolved-snapshot.json
- old_digest: 05529b614713a548fa307c7c24c366b8cd31c27fe9511d3837382c28a0a31dfb
- current_digest: 05529b614713a548fa307c7c24c366b8cd31c27fe9511d3837382c28a0a31dfb
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300833-8B5N6W

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612300833-8B5N6W
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the typography commit.

## Findings

Command: bash target/rom-preview/render-sharp.sh && RETINA=1 target/rom-preview/sharp-shot
Result: pass. Evidence: compared 960x672 and 1920x1344 native renders with earlier captures. Both hashes and error text fit. Scope: desktop ROM prompt.
Command: cmp target/rom-preview/selected-retina.png target/rom-preview/sharp-2x.png
Result: pass. Evidence: repeated Retina render identical to the selected preview. Scope: first launch using high DPI.
Command: cargo test --offline --locked --features graphical --bin openburseg
Result: pass. Evidence: 156 passed, one device-specific test ignored by default. Scope: graphical host.
Command: rustfmt --check --edition 2021 src/bin/host/native_launch.rs && git diff --check
Result: pass. Evidence: no diagnostics. Scope: modified source.
