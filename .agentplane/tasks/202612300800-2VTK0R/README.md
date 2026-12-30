---
id: "202612300800-2VTK0R"
title: "Guide first launch and extract local ROMs in browser"
result_summary: "verified-202612300800-2VTK0R"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 16
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-30T08:00:47.701Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-30T08:10:51.022Z"
  updated_by: "CODER"
  note: "verified-202612300800-2VTK0R"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-30T08:10:42.419Z"
  updated_by: "EVALUATOR"
  note: "Release instructions and both first-run paths match approved scope. Reviewed the screenshots, launch checks and hosted fallback."
  evaluated_sha: "e356d7fae8583624207fb7d6f9fbe6044c5c0735"
  blueprint_digest: "5662d1a2d0bc6f8786eb3fadb088ee918734db2b2065bc5d66c5b3daff1c7909"
  evidence_refs:
    - ".agentplane/tasks/202612300800-2VTK0R/README.md"
    - ".agentplane/tasks/202612300800-2VTK0R/quality/20261230-081042419-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612300800-2VTK0R/quality/20261230-081042419-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612300800-2VTK0R/quality/20261230-081042419-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612300800-2VTK0R/blueprint/resolved-snapshot.json"
    - "target/rom-check-final.log"
    - "target/rom-browser.log"
    - "target/rom-launch.log"
    - "target/rom-done.log"
    - "target/rom-js.log"
  findings:
    - "Chromium accepted the correct ROM after rejection and validated both hosted pack outcomes. Native extraction and relaunch passed. Workspace-only checks reported unrelated paths."
commit:
  hash: "e356d7fae8583624207fb7d6f9fbe6044c5c0735"
  message: "🎮 2VTK0R code: guide ROM selection and extract browser resources locally"
comments:
  -
    author: "CODER"
    body: "Start: Implement approved desktop and browser onboarding and release instructions."
  -
    author: "CODER"
    body: "Verified: verified-202612300800-2VTK0R. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-30T08:00:49.610Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement approved desktop and browser onboarding and release instructions."
  -
    type: "verify"
    at: "2026-12-30T08:10:24.876Z"
    author: "CODER"
    state: "ok"
    note: "Scoped checks passed. Native 156 passed, JS 17 passed, WASM built, real ROM extracted and hosted fallback validated. Workspace formatting and Rustdoc failures are outside the diff."
  -
    type: "verify"
    at: "2026-12-30T08:10:30.096Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612300800-2VTK0R"
  -
    type: "verify"
    at: "2026-12-30T08:10:42.955Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612300800-2VTK0R"
  -
    type: "verify"
    at: "2026-12-30T08:10:51.022Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612300800-2VTK0R"
  -
    type: "status"
    at: "2026-12-30T08:10:51.124Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612300800-2VTK0R. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-30T08:10:51.125Z"
doc_updated_by: "CODER"
description: "Show ROM instructions and errors on desktop and web, preserve hosted packs and document unsigned releases first."
sections:
  Summary: "Guide users through supplying a supported ROM on desktop and web."
  Scope: "Desktop startup, local browser extraction, picker tests and user README."
  Plan: "Guide desktop first run and rejected ROMs, extract local ROMs in WASM after hosted pack fallback, document releases and verify both paths."
  Verify Steps: "Run cargo fmt --all -- --check, cargo test --locked --features graphical --bin openburseg, node --test web/*.test.cjs and a graphical wasm32 build. Check local ROM digests, release filenames and startup paths."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-30T08:10:24.876Z — VERIFY — ok

    By: CODER

    Note: Scoped checks passed. Native 156 passed, JS 17 passed, WASM built, real ROM extracted and hosted fallback validated. Workspace formatting and Rustdoc failures are outside the diff.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T08:10:24.322Z, excerpt_hash=sha256:e6edeb910cc1c7b9ef9c907b24c0a9e3f18a94c89b52a6754d66a74081b44d33

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300800-2VTK0R/blueprint/resolved-snapshot.json
    - old_digest: 5662d1a2d0bc6f8786eb3fadb088ee918734db2b2065bc5d66c5b3daff1c7909
    - current_digest: 5662d1a2d0bc6f8786eb3fadb088ee918734db2b2065bc5d66c5b3daff1c7909
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300800-2VTK0R

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612300800-2VTK0R
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-30T08:10:30.096Z — VERIFY — ok

    By: CODER

    Note: verified-202612300800-2VTK0R
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T08:10:24.962Z, excerpt_hash=sha256:e6edeb910cc1c7b9ef9c907b24c0a9e3f18a94c89b52a6754d66a74081b44d33

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300800-2VTK0R/blueprint/resolved-snapshot.json
    - old_digest: 5662d1a2d0bc6f8786eb3fadb088ee918734db2b2065bc5d66c5b3daff1c7909
    - current_digest: 5662d1a2d0bc6f8786eb3fadb088ee918734db2b2065bc5d66c5b3daff1c7909
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300800-2VTK0R

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612300800-2VTK0R --result verified-202612300800-2VTK0R --commit e356d7fae8583624207fb7d6f9fbe6044c5c0735
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-30T08:10:42.955Z — VERIFY — ok

    By: CODER

    Note: verified-202612300800-2VTK0R
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T08:10:30.203Z, excerpt_hash=sha256:e6edeb910cc1c7b9ef9c907b24c0a9e3f18a94c89b52a6754d66a74081b44d33

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300800-2VTK0R/blueprint/resolved-snapshot.json
    - old_digest: 5662d1a2d0bc6f8786eb3fadb088ee918734db2b2065bc5d66c5b3daff1c7909
    - current_digest: 5662d1a2d0bc6f8786eb3fadb088ee918734db2b2065bc5d66c5b3daff1c7909
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300800-2VTK0R

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612300800-2VTK0R --result verified-202612300800-2VTK0R --commit e356d7fae8583624207fb7d6f9fbe6044c5c0735
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-30T08:10:51.022Z — VERIFY — ok

    By: CODER

    Note: verified-202612300800-2VTK0R
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T08:10:43.012Z, excerpt_hash=sha256:e6edeb910cc1c7b9ef9c907b24c0a9e3f18a94c89b52a6754d66a74081b44d33

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300800-2VTK0R/blueprint/resolved-snapshot.json
    - old_digest: 5662d1a2d0bc6f8786eb3fadb088ee918734db2b2065bc5d66c5b3daff1c7909
    - current_digest: 5662d1a2d0bc6f8786eb3fadb088ee918734db2b2065bc5d66c5b3daff1c7909
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300800-2VTK0R

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612300800-2VTK0R --result verified-202612300800-2VTK0R --commit 713698dd722d9179fbc1af5ae867d99c39ef8d8f
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the implementation commit to restore pack selection."
  Findings: |-
    Command: cargo test --locked --offline --features graphical --bin openburseg
    Result: pass. Evidence: 156 passed, one device test ignored by default. Scope: macOS graphical host.
    Command: node --test web/*.test.cjs
    Result: pass. Evidence: 17 passed. Scope: JS including ROM transfer and hosted pack selection.
    Command: python3 tools/build_web.py --output target/rom-preview/dist-final
    Result: pass. Evidence: optimized WASM packaged. Scope: browser build.
    Command: PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs target/rom-preview/dist target/rom-preview/oversize.bin rom/*.md
    Result: pass. Evidence: rejected bad files, valid retry, battlefield, audio and settings. Scope: Chromium. Final build also passed ROM, valid and invalid hosted pack checks in local Playwright harness.
    Command: shasum -a 256 rom/* && shasum rom/*
    Result: pass. Evidence: both digests matched the instructions. Scope: local European ROM. Isolated macOS launcher harness extracted 1612 resources and reloaded them. Screens captured with native renderer and Chromium. Windows and Linux package names reviewed against release.yml, no runtime testing on these platforms.
    Command: cargo fmt --all -- --check
    Result: fail. Evidence: existing formatting in cursor.rs, cursor/art.rs, combat.rs and starport.rs only. Scope: workspace. Changed files passed rustfmt and git diff --check.
    Command: target/source-check/debug/openburseg-source-check
    Result: fail. Evidence: unrelated Rustdoc findings only. Scope: project-wide. No changed file reported.
    Commit hook required the code scope. Corrected subject and committed successfully.
id_source: "generated"
---
## Summary

Guide users through supplying a supported ROM on desktop and web.

## Scope

Desktop startup, local browser extraction, picker tests and user README.

## Plan

Guide desktop first run and rejected ROMs, extract local ROMs in WASM after hosted pack fallback, document releases and verify both paths.

## Verify Steps

Run cargo fmt --all -- --check, cargo test --locked --features graphical --bin openburseg, node --test web/*.test.cjs and a graphical wasm32 build. Check local ROM digests, release filenames and startup paths.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-30T08:10:24.876Z — VERIFY — ok

By: CODER

Note: Scoped checks passed. Native 156 passed, JS 17 passed, WASM built, real ROM extracted and hosted fallback validated. Workspace formatting and Rustdoc failures are outside the diff.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T08:10:24.322Z, excerpt_hash=sha256:e6edeb910cc1c7b9ef9c907b24c0a9e3f18a94c89b52a6754d66a74081b44d33

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300800-2VTK0R/blueprint/resolved-snapshot.json
- old_digest: 5662d1a2d0bc6f8786eb3fadb088ee918734db2b2065bc5d66c5b3daff1c7909
- current_digest: 5662d1a2d0bc6f8786eb3fadb088ee918734db2b2065bc5d66c5b3daff1c7909
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300800-2VTK0R

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612300800-2VTK0R
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-30T08:10:30.096Z — VERIFY — ok

By: CODER

Note: verified-202612300800-2VTK0R
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T08:10:24.962Z, excerpt_hash=sha256:e6edeb910cc1c7b9ef9c907b24c0a9e3f18a94c89b52a6754d66a74081b44d33

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300800-2VTK0R/blueprint/resolved-snapshot.json
- old_digest: 5662d1a2d0bc6f8786eb3fadb088ee918734db2b2065bc5d66c5b3daff1c7909
- current_digest: 5662d1a2d0bc6f8786eb3fadb088ee918734db2b2065bc5d66c5b3daff1c7909
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300800-2VTK0R

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612300800-2VTK0R --result verified-202612300800-2VTK0R --commit e356d7fae8583624207fb7d6f9fbe6044c5c0735
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-30T08:10:42.955Z — VERIFY — ok

By: CODER

Note: verified-202612300800-2VTK0R
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T08:10:30.203Z, excerpt_hash=sha256:e6edeb910cc1c7b9ef9c907b24c0a9e3f18a94c89b52a6754d66a74081b44d33

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300800-2VTK0R/blueprint/resolved-snapshot.json
- old_digest: 5662d1a2d0bc6f8786eb3fadb088ee918734db2b2065bc5d66c5b3daff1c7909
- current_digest: 5662d1a2d0bc6f8786eb3fadb088ee918734db2b2065bc5d66c5b3daff1c7909
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300800-2VTK0R

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612300800-2VTK0R --result verified-202612300800-2VTK0R --commit e356d7fae8583624207fb7d6f9fbe6044c5c0735
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-30T08:10:51.022Z — VERIFY — ok

By: CODER

Note: verified-202612300800-2VTK0R
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T08:10:43.012Z, excerpt_hash=sha256:e6edeb910cc1c7b9ef9c907b24c0a9e3f18a94c89b52a6754d66a74081b44d33

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300800-2VTK0R/blueprint/resolved-snapshot.json
- old_digest: 5662d1a2d0bc6f8786eb3fadb088ee918734db2b2065bc5d66c5b3daff1c7909
- current_digest: 5662d1a2d0bc6f8786eb3fadb088ee918734db2b2065bc5d66c5b3daff1c7909
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300800-2VTK0R

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612300800-2VTK0R --result verified-202612300800-2VTK0R --commit 713698dd722d9179fbc1af5ae867d99c39ef8d8f
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the implementation commit to restore pack selection.

## Findings

Command: cargo test --locked --offline --features graphical --bin openburseg
Result: pass. Evidence: 156 passed, one device test ignored by default. Scope: macOS graphical host.
Command: node --test web/*.test.cjs
Result: pass. Evidence: 17 passed. Scope: JS including ROM transfer and hosted pack selection.
Command: python3 tools/build_web.py --output target/rom-preview/dist-final
Result: pass. Evidence: optimized WASM packaged. Scope: browser build.
Command: PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs target/rom-preview/dist target/rom-preview/oversize.bin rom/*.md
Result: pass. Evidence: rejected bad files, valid retry, battlefield, audio and settings. Scope: Chromium. Final build also passed ROM, valid and invalid hosted pack checks in local Playwright harness.
Command: shasum -a 256 rom/* && shasum rom/*
Result: pass. Evidence: both digests matched the instructions. Scope: local European ROM. Isolated macOS launcher harness extracted 1612 resources and reloaded them. Screens captured with native renderer and Chromium. Windows and Linux package names reviewed against release.yml, no runtime testing on these platforms.
Command: cargo fmt --all -- --check
Result: fail. Evidence: existing formatting in cursor.rs, cursor/art.rs, combat.rs and starport.rs only. Scope: workspace. Changed files passed rustfmt and git diff --check.
Command: target/source-check/debug/openburseg-source-check
Result: fail. Evidence: unrelated Rustdoc findings only. Scope: project-wide. No changed file reported.
Commit hook required the code scope. Corrected subject and committed successfully.
