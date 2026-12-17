---
id: "202612171123-HMVH3S"
title: "Apply Extended graphics effects live in the pause Graphics page"
result_summary: "verified-202612171123-HMVH3S"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 11
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "Native and browser render audit with synthetic pause Graphics previews"
  - "cargo test --all-targets"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T11:23:23.320Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T11:36:07.761Z"
  updated_by: "CODER"
  note: "verified-202612171123-HMVH3S"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T11:35:58.735Z"
  updated_by: "EVALUATOR"
  note: "The pause Graphics page previews both Extended settings on the current frame using the battlefield drawable mask."
  evaluated_sha: "c767a36171fb93b586cf6909a5b2c03c475f4169"
  blueprint_digest: "0879bd6d888709df641a7d8aeba56901ff3d27fd3cd45531dead92e5934f2c73"
  evidence_refs:
    - ".agentplane/tasks/202612171123-HMVH3S/README.md"
    - ".agentplane/tasks/202612171123-HMVH3S/quality/20261217-113558735-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612171123-HMVH3S/quality/20261217-113558735-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612171123-HMVH3S/quality/20261217-113558735-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612171123-HMVH3S/blueprint/resolved-snapshot.json"
    - "c767a36171fb93b586cf6909a5b2c03c475f4169"
    - "Completed macOS and Chromium frame audits, release builds, and provenance check"
  findings:
    - "The production route uses the post-input menu state and the retained screen preview stays scoped to Extended Graphics. The synthetic audits confirm both selectors, Off, Classic isolation, and menu re-entry."
commit:
  hash: "6847e038a5dffc49418e99ba71fb3845a0b48a8b"
  message: "🧩 HMVH3S task: record live Graphics verification"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: verified-202612171123-HMVH3S. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-17T11:23:30.970Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-17T11:35:50.834Z"
    author: "CODER"
    state: "ok"
    note: "Default and graphical all-target tests, macOS and Chromium frame audits, production builds, and provenance passed."
  -
    type: "verify"
    at: "2026-12-17T11:36:07.761Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612171123-HMVH3S"
  -
    type: "status"
    at: "2026-12-17T11:36:07.961Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612171123-HMVH3S. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-17T11:36:07.961Z"
doc_updated_by: "CODER"
description: "Render the current pause Graphics page with the selected Extended Pixel Filter and Display Effect immediately while preserving ordinary authored screen output and ROM-free tests."
sections:
  Summary: "Show the selected Extended Pixel Filter and Display Effect while the user changes them on the pause Graphics page."
  Scope: "Route the authored Graphics raster through the existing GPU stages. Keep Classic Effect on other authored pages and preserve ordinary gameplay settings, cursor ordering, and fallback. Use synthetic data for verification."
  Plan: "Introduce a shared authored-screen output path with a live preview specific to Extended Graphics. Remove the deferred-application hint and update user-facing documentation. Evaluate the normal menu input and output paths with synthetic frame readbacks on desktop and browser."
  Verify Steps: |-
    1. Run `CARGO_NET_OFFLINE=true cargo test --all-targets`.
    2. Run the native and Chromium render audits. Verify retained Graphics pixels respond to both settings, mode changes, and leaving and re-entering the page.
    3. Build the release host, run `python3 -B tools/provenance.py public`, and review the task diff.
  Verification: |-
    - Command `CARGO_NET_OFFLINE=true cargo test --locked --all-targets` and the same command with `--features graphical,test-support`. Result pass. Evidence 794 passing tests in the graphical run. Scope repository unit and integration targets.
    - Command `CARGO_NET_OFFLINE=true cargo build --locked --release --features graphical,test-support --example render_audit` then `target/cargo/release/examples/render_audit`. Result pass. Evidence 282 composed pictures, live pause preview for four pixel filters and two display effects, and audit completion. Scope macOS GPU rendering and retained preview routing.
    - Command `CARGO_NET_OFFLINE=true cargo build --locked --release --features graphical,test-support --example render_audit --target wasm32-unknown-unknown` then `node tools/render_audit.cjs target/audit-loader/mq_js_bundle.js`. Result pass. Evidence Chromium 160 and the same composition and preview checks. Scope WebGL rendering and retained menu output.
    - Command `CARGO_NET_OFFLINE=true cargo build --locked --release --features graphical --bin openburseg` on the host and with `--target wasm32-unknown-unknown`. Result pass. Evidence both production executables rebuilt. Scope desktop and browser entry points.
    - Command `python3 -B tools/provenance.py public` and `git diff --check ecdffaccb48d c767a36171fb`. Result pass. Evidence 401 source paths and a clean whitespace check. Scope ROM-free sources, fixtures, and implementation diff.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T11:35:50.834Z — VERIFY — ok

    By: CODER

    Note: Default and graphical all-target tests, macOS and Chromium frame audits, production builds, and provenance passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T11:35:50.363Z, excerpt_hash=sha256:68c1b566a5490c479ba4de39f9871b3db08761f620785e6ae8817740977fe64d

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171123-HMVH3S/blueprint/resolved-snapshot.json
    - old_digest: 0879bd6d888709df641a7d8aeba56901ff3d27fd3cd45531dead92e5934f2c73
    - current_digest: 0879bd6d888709df641a7d8aeba56901ff3d27fd3cd45531dead92e5934f2c73
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612171123-HMVH3S

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612171123-HMVH3S
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-17T11:36:07.761Z — VERIFY — ok

    By: CODER

    Note: verified-202612171123-HMVH3S
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T11:35:50.912Z, excerpt_hash=sha256:68c1b566a5490c479ba4de39f9871b3db08761f620785e6ae8817740977fe64d

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171123-HMVH3S/blueprint/resolved-snapshot.json
    - old_digest: 0879bd6d888709df641a7d8aeba56901ff3d27fd3cd45531dead92e5934f2c73
    - current_digest: 0879bd6d888709df641a7d8aeba56901ff3d27fd3cd45531dead92e5934f2c73
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612171123-HMVH3S

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612171123-HMVH3S --result verified-202612171123-HMVH3S --commit 6847e038a5dffc49418e99ba71fb3845a0b48a8b
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the isolated implementation commit to restore the previous authored-screen routing. The change requires no settings migration or saved data changes."
  Findings: |-
    - Observation: A separate preview compositor could reserve another drawable-sized surface and clear the battlefield compositor warning.
      Impact: High-resolution previews could contend with play for the backing budget.
      Resolution: Graphics and the battlefield use the same drawable mask and preserve one allocation across transitions.
extensions:
  implementation_commit:
    hash: "c767a36171fb93b586cf6909a5b2c03c475f4169"
    message: "✨ HMVH3S code: preview Extended effects live in pause Graphics"
id_source: "generated"
---
## Summary

Show the selected Extended Pixel Filter and Display Effect while the user changes them on the pause Graphics page.

## Scope

Route the authored Graphics raster through the existing GPU stages. Keep Classic Effect on other authored pages and preserve ordinary gameplay settings, cursor ordering, and fallback. Use synthetic data for verification.

## Plan

Introduce a shared authored-screen output path with a live preview specific to Extended Graphics. Remove the deferred-application hint and update user-facing documentation. Evaluate the normal menu input and output paths with synthetic frame readbacks on desktop and browser.

## Verify Steps

1. Run `CARGO_NET_OFFLINE=true cargo test --all-targets`.
2. Run the native and Chromium render audits. Verify retained Graphics pixels respond to both settings, mode changes, and leaving and re-entering the page.
3. Build the release host, run `python3 -B tools/provenance.py public`, and review the task diff.

## Verification

- Command `CARGO_NET_OFFLINE=true cargo test --locked --all-targets` and the same command with `--features graphical,test-support`. Result pass. Evidence 794 passing tests in the graphical run. Scope repository unit and integration targets.
- Command `CARGO_NET_OFFLINE=true cargo build --locked --release --features graphical,test-support --example render_audit` then `target/cargo/release/examples/render_audit`. Result pass. Evidence 282 composed pictures, live pause preview for four pixel filters and two display effects, and audit completion. Scope macOS GPU rendering and retained preview routing.
- Command `CARGO_NET_OFFLINE=true cargo build --locked --release --features graphical,test-support --example render_audit --target wasm32-unknown-unknown` then `node tools/render_audit.cjs target/audit-loader/mq_js_bundle.js`. Result pass. Evidence Chromium 160 and the same composition and preview checks. Scope WebGL rendering and retained menu output.
- Command `CARGO_NET_OFFLINE=true cargo build --locked --release --features graphical --bin openburseg` on the host and with `--target wasm32-unknown-unknown`. Result pass. Evidence both production executables rebuilt. Scope desktop and browser entry points.
- Command `python3 -B tools/provenance.py public` and `git diff --check ecdffaccb48d c767a36171fb`. Result pass. Evidence 401 source paths and a clean whitespace check. Scope ROM-free sources, fixtures, and implementation diff.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T11:35:50.834Z — VERIFY — ok

By: CODER

Note: Default and graphical all-target tests, macOS and Chromium frame audits, production builds, and provenance passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T11:35:50.363Z, excerpt_hash=sha256:68c1b566a5490c479ba4de39f9871b3db08761f620785e6ae8817740977fe64d

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171123-HMVH3S/blueprint/resolved-snapshot.json
- old_digest: 0879bd6d888709df641a7d8aeba56901ff3d27fd3cd45531dead92e5934f2c73
- current_digest: 0879bd6d888709df641a7d8aeba56901ff3d27fd3cd45531dead92e5934f2c73
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612171123-HMVH3S

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612171123-HMVH3S
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-17T11:36:07.761Z — VERIFY — ok

By: CODER

Note: verified-202612171123-HMVH3S
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T11:35:50.912Z, excerpt_hash=sha256:68c1b566a5490c479ba4de39f9871b3db08761f620785e6ae8817740977fe64d

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171123-HMVH3S/blueprint/resolved-snapshot.json
- old_digest: 0879bd6d888709df641a7d8aeba56901ff3d27fd3cd45531dead92e5934f2c73
- current_digest: 0879bd6d888709df641a7d8aeba56901ff3d27fd3cd45531dead92e5934f2c73
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612171123-HMVH3S

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612171123-HMVH3S --result verified-202612171123-HMVH3S --commit 6847e038a5dffc49418e99ba71fb3845a0b48a8b
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the isolated implementation commit to restore the previous authored-screen routing. The change requires no settings migration or saved data changes.

## Findings

- Observation: A separate preview compositor could reserve another drawable-sized surface and clear the battlefield compositor warning.
  Impact: High-resolution previews could contend with play for the backing budget.
  Resolution: Graphics and the battlefield use the same drawable mask and preserve one allocation across transitions.
