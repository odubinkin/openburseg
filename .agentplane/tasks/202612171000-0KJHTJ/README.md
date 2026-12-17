---
id: "202612171000-0KJHTJ"
title: "Refactoring 05.5 — Split Extended pixel and display effects"
result_summary: "Independent Extended pixel and drawable effects with migrated preferences"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 7
origin:
  system: "manual"
depends_on:
  - "202612171000-RYJBFE"
tags:
  - "code"
verify:
  - "cargo run --locked --release --features graphical,test-support --example render_audit"
  - "cargo test --locked --features graphical,test-support"
  - "cargo test --locked --features graphical,test-support --example render_audit"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T10:24:51.681Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T10:39:12.950Z"
  updated_by: "CODER"
  note: "Full graphical tests and release audit passed on Apple M1. All 280 composed pictures and 18 drawable mask tests passed; 204 of 512 multiplicative samples differed from the integer result. Settings tests covered legacy, mixed and session-only values."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T10:39:13.802Z"
  updated_by: "EVALUATOR"
  note: "Reviewed separate selections, legacy migration, rounding, mask placement and graceful optional fallback."
  evaluated_sha: "ab8abfa2766a6edceacd6f8d11c3f619cc7c3fe1"
  blueprint_digest: "352f45ea3940d7548c70d67f8243cf0aefcfbee29cc6255a3d319c952f6af79d"
  evidence_refs:
    - ".agentplane/tasks/202612171000-0KJHTJ/README.md"
    - ".agentplane/tasks/202612171000-0KJHTJ/quality/20261217-103913802-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612171000-0KJHTJ/quality/20261217-103913802-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612171000-0KJHTJ/quality/20261217-103913802-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612171000-0KJHTJ/blueprint/resolved-snapshot.json"
    - "examples/render_audit/composition/display.rs"
    - "src/bin/host/settings.rs"
    - "docs/render-audit.md"
  findings:
    - "Whole-picture masks are drawable-aligned through pan, zoom, UI relocation and DPI changes. Aim and radar geometry remain separate and the existing fixed-screen Effect retains its selection."
commit:
  hash: "ab8abfa2766a6edceacd6f8d11c3f619cc7c3fe1"
  message: "✨ 0KJHTJ code: decouple Extended pixel filtering and display effects"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: each Extended filter and display pairing passed final composition and settings migration checks."
events:
  -
    type: "status"
    at: "2026-12-17T10:24:52.413Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-17T10:39:12.950Z"
    author: "CODER"
    state: "ok"
    note: "Full graphical tests and release audit passed on Apple M1. All 280 composed pictures and 18 drawable mask tests passed; 204 of 512 multiplicative samples differed from the integer result. Settings tests covered legacy, mixed and session-only values."
  -
    type: "status"
    at: "2026-12-17T10:39:17.103Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: each Extended filter and display pairing passed final composition and settings migration checks."
doc_version: 3
doc_updated_at: "2026-12-17T10:39:17.103Z"
doc_updated_by: "CODER"
description: "Apply a stationary whole-picture mask before the cursor. Add independent Extended options and desktop migration, preserve the single fixed-screen effect and browser session values, and document controls."
sections:
  Summary: "Apply a stationary whole-picture mask before the cursor. Add independent Extended options and desktop migration, preserve the single fixed-screen effect and browser session values, and document controls."
  Scope: "Renderer output, graphics menu and host settings, README controls, effect and suspension audits. Follow docs/specs/refactoring-05.md and use only independently authored synthetic test material."
  Plan: "Apply a stationary whole-picture mask before the cursor. Add independent Extended options and desktop migration, preserve the single fixed-screen effect and browser session values, and document controls."
  Verify Steps: |-
    - `cargo test --locked --features graphical,test-support`
    - `cargo test --locked --features graphical,test-support --example render_audit`
    - `cargo run --locked --release --features graphical,test-support --example render_audit`
  Verification: |-
    Pending execution and recorded evidence.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T10:39:12.950Z — VERIFY — ok

    By: CODER

    Note: Full graphical tests and release audit passed on Apple M1. All 280 composed pictures and 18 drawable mask tests passed; 204 of 512 multiplicative samples differed from the integer result. Settings tests covered legacy, mixed and session-only values.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T10:24:52.413Z, excerpt_hash=sha256:c5e3b28da645a15399d6c5ac3b68a37395ed4ada9148836c878480555fa69286

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171000-0KJHTJ/blueprint/resolved-snapshot.json
    - old_digest: 352f45ea3940d7548c70d67f8243cf0aefcfbee29cc6255a3d319c952f6af79d
    - current_digest: 352f45ea3940d7548c70d67f8243cf0aefcfbee29cc6255a3d319c952f6af79d
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612171000-0KJHTJ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612171000-0KJHTJ
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert this task's implementation commit if its review gate fails. Keep independent prerequisites and their regression coverage."
  Findings: "Pending implementation review."
id_source: "generated"
---
## Summary

Apply a stationary whole-picture mask before the cursor. Add independent Extended options and desktop migration, preserve the single fixed-screen effect and browser session values, and document controls.

## Scope

Renderer output, graphics menu and host settings, README controls, effect and suspension audits. Follow docs/specs/refactoring-05.md and use only independently authored synthetic test material.

## Plan

Apply a stationary whole-picture mask before the cursor. Add independent Extended options and desktop migration, preserve the single fixed-screen effect and browser session values, and document controls.

## Verify Steps

- `cargo test --locked --features graphical,test-support`
- `cargo test --locked --features graphical,test-support --example render_audit`
- `cargo run --locked --release --features graphical,test-support --example render_audit`

## Verification

Pending execution and recorded evidence.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T10:39:12.950Z — VERIFY — ok

By: CODER

Note: Full graphical tests and release audit passed on Apple M1. All 280 composed pictures and 18 drawable mask tests passed; 204 of 512 multiplicative samples differed from the integer result. Settings tests covered legacy, mixed and session-only values.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T10:24:52.413Z, excerpt_hash=sha256:c5e3b28da645a15399d6c5ac3b68a37395ed4ada9148836c878480555fa69286

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171000-0KJHTJ/blueprint/resolved-snapshot.json
- old_digest: 352f45ea3940d7548c70d67f8243cf0aefcfbee29cc6255a3d319c952f6af79d
- current_digest: 352f45ea3940d7548c70d67f8243cf0aefcfbee29cc6255a3d319c952f6af79d
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612171000-0KJHTJ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612171000-0KJHTJ
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert this task's implementation commit if its review gate fails. Keep independent prerequisites and their regression coverage.

## Findings

Pending implementation review.
