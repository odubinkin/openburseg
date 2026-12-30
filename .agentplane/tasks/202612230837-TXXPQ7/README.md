---
id: "202612230837-TXXPQ7"
title: "Resolve source-check violations on network"
result_summary: "resolve Rustdoc and notice size violations with zero source-check findings"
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
  updated_at: "2026-12-23T08:37:52.433Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-23T08:47:37.117Z"
  updated_by: "CODER"
  note: "Source-check passed with zero violations. Offline workspace, graphical, browser and packaging checks passed. Workspace formatting diagnostics match the baseline."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-23T08:47:27.296Z"
  updated_by: "EVALUATOR"
  note: "Source quality check reaches zero with production behavior preserved."
  evaluated_sha: "3d1cf7f69cc9c043aaa2abdd822e1af332f14c89"
  blueprint_digest: "64bab5f1f0671dc35b0ceacff092160248f8db9e787055fa065d684ddc690d5b"
  evidence_refs:
    - ".agentplane/tasks/202612230837-TXXPQ7/README.md"
    - ".agentplane/tasks/202612230837-TXXPQ7/quality/20261223-084727296-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612230837-TXXPQ7/quality/20261223-084727296-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612230837-TXXPQ7/quality/20261223-084727296-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612230837-TXXPQ7/blueprint/resolved-snapshot.json"
    - "3d1cf7f69cc9"
    - "cargo test --offline --locked --workspace"
    - "node .agentplane/policy/check-routing.mjs"
    - "agentplane doctor"
  findings:
    - "Checked all 30 production Rust diffs. No implementation moved and there are no compatibility wrappers. The one validator exception applies only to the generated workspace lockfile and has a regression test. Both notice parts reconstruct the original exactly and are packaged."
commit:
  hash: "3d1cf7f69cc9c043aaa2abdd822e1af332f14c89"
  message: "✨ TXXPQ7 code: resolve source quality and notice size violations"
comments:
  -
    author: "CODER"
    body: "Start: Resolve documented source quality violations within the approved offline scope."
  -
    author: "CODER"
    body: "Verified: resolve Rustdoc and notice size violations with zero source-check findings. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-23T08:37:52.811Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Resolve documented source quality violations within the approved offline scope."
  -
    type: "verify"
    at: "2026-12-23T08:47:19.941Z"
    author: "CODER"
    state: "ok"
    note: "Source-check now reports zero violations. Offline workspace, graphical and browser tests and both WASM packaging modes passed. Formatting output exactly matches the baseline and no Rust functions moved."
  -
    type: "verify"
    at: "2026-12-23T08:47:37.117Z"
    author: "CODER"
    state: "ok"
    note: "Source-check passed with zero violations. Offline workspace, graphical, browser and packaging checks passed. Workspace formatting diagnostics match the baseline."
  -
    type: "status"
    at: "2026-12-23T08:47:37.212Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: resolve Rustdoc and notice size violations with zero source-check findings. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-23T08:47:37.212Z"
doc_updated_by: "CODER"
description: "Complete Rustdoc coverage, preserve direct call paths when splitting files, split bundled notices losslessly, and validate the generated Cargo lockfile with Cargo rather than the source line cap."
sections:
  Summary: "Remove the existing source-check violations on the network branch."
  Scope: "Document flagged Rust declarations, arguments, and returns. Keep TLS and authentication edits limited to comments. Split any authored files exceeding the line cap after documentation and update callers and tests to use the actual new locations. Split the notices bundle without losing text and ship all pieces. Exempt only the generated root Cargo.lock from the source line budget and keep locked Cargo verification."
  Plan: |-
    1. Apply accurate documentation and check file sizes. Move implementation and tests together when needed and update imports.
    2. Split notices, update references and packaging, and define the narrow lockfile line-budget exception.
    3. Run offline checks, record evidence and close the task locally.
  Verify Steps: |-
    1. Run `cargo run --offline --locked -p openburseg-source-check` with zero violations.
    2. Run `cargo test --offline --locked --workspace` and `cargo test --offline --locked -p openburseg --features graphical --bin openburseg`.
    3. Run `cargo fmt --all -- --check`, `git diff --check`, and verify that displaced functions have no test-only compatibility entry points.
    4. Run `node --test web/*.test.cjs` and package a fresh offline debug WASM distribution. Verify all notices are present and their concatenated contents match the original file.
    5. Run `node .agentplane/policy/check-routing.mjs`, `ap doctor`, and check final Git status.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-23T08:47:19.941Z — VERIFY — ok

    By: CODER

    Note: Source-check now reports zero violations. Offline workspace, graphical and browser tests and both WASM packaging modes passed. Formatting output exactly matches the baseline and no Rust functions moved.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T08:47:19.683Z, excerpt_hash=sha256:cf46533c8509c8383b2506a9c5c04e90d16a7a40de4827fba9c6bed3b9362a2a

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230837-TXXPQ7/blueprint/resolved-snapshot.json
    - old_digest: 64bab5f1f0671dc35b0ceacff092160248f8db9e787055fa065d684ddc690d5b
    - current_digest: 64bab5f1f0671dc35b0ceacff092160248f8db9e787055fa065d684ddc690d5b
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612230837-TXXPQ7

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612230837-TXXPQ7
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-23T08:47:37.117Z — VERIFY — ok

    By: CODER

    Note: Source-check passed with zero violations. Offline workspace, graphical, browser and packaging checks passed. Workspace formatting diagnostics match the baseline.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T08:47:19.992Z, excerpt_hash=sha256:cf46533c8509c8383b2506a9c5c04e90d16a7a40de4827fba9c6bed3b9362a2a

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230837-TXXPQ7/blueprint/resolved-snapshot.json
    - old_digest: 64bab5f1f0671dc35b0ceacff092160248f8db9e787055fa065d684ddc690d5b
    - current_digest: 64bab5f1f0671dc35b0ceacff092160248f8db9e787055fa065d684ddc690d5b
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612230837-TXXPQ7

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612230837-TXXPQ7 --result verified-202612230837-TXXPQ7 --commit f8327222f3ec10ec5a18cda87a943514ffbb8a9d
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the scoped commits if separately authorized, then rerun the source and packaging checks."
  Findings: |-
    - `cargo run --offline --locked -q -p openburseg-source-check` passed with zero violations. It checked 318 production and 99 test-only Rust files.
    - `cargo test --offline --locked --workspace --quiet` passed (791 tests). `cargo test --offline --locked -p openburseg --features graphical --bin openburseg --quiet` passed (68 tests). `node --test web/*.test.cjs` passed (13 tests).
    - `cargo fmt --all -- --check` still exits 1 for the baseline formatting debt. Its baseline and final nonempty, location-independent formatting hunks match exactly (1,913). `git diff --check` and `git diff --cached --check` passed.
    - `python3 -B tools/build_web.py --debug --output <fresh-directory>` passed with and without `--fingerprint`. The standard web inventory validator and desktop notice staging both confirmed the two notice files and all linked local licenses. Concatenating the two notice files reproduces the original byte for byte.
    - `node .agentplane/policy/check-routing.mjs` and `ap doctor` passed.
    - Checked all 30 modified production Rust files against the baseline. The source tokens matched after removing documentation and normalizing the field layout of three documented enum variants. No Rust file required extraction and no function was relocated. The only executable Rust change is the source-check exception for the generated top-level Cargo.lock and its targeted test. The tracked lockfile is unchanged.
id_source: "generated"
---
## Summary

Remove the existing source-check violations on the network branch.

## Scope

Document flagged Rust declarations, arguments, and returns. Keep TLS and authentication edits limited to comments. Split any authored files exceeding the line cap after documentation and update callers and tests to use the actual new locations. Split the notices bundle without losing text and ship all pieces. Exempt only the generated root Cargo.lock from the source line budget and keep locked Cargo verification.

## Plan

1. Apply accurate documentation and check file sizes. Move implementation and tests together when needed and update imports.
2. Split notices, update references and packaging, and define the narrow lockfile line-budget exception.
3. Run offline checks, record evidence and close the task locally.

## Verify Steps

1. Run `cargo run --offline --locked -p openburseg-source-check` with zero violations.
2. Run `cargo test --offline --locked --workspace` and `cargo test --offline --locked -p openburseg --features graphical --bin openburseg`.
3. Run `cargo fmt --all -- --check`, `git diff --check`, and verify that displaced functions have no test-only compatibility entry points.
4. Run `node --test web/*.test.cjs` and package a fresh offline debug WASM distribution. Verify all notices are present and their concatenated contents match the original file.
5. Run `node .agentplane/policy/check-routing.mjs`, `ap doctor`, and check final Git status.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-23T08:47:19.941Z — VERIFY — ok

By: CODER

Note: Source-check now reports zero violations. Offline workspace, graphical and browser tests and both WASM packaging modes passed. Formatting output exactly matches the baseline and no Rust functions moved.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T08:47:19.683Z, excerpt_hash=sha256:cf46533c8509c8383b2506a9c5c04e90d16a7a40de4827fba9c6bed3b9362a2a

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230837-TXXPQ7/blueprint/resolved-snapshot.json
- old_digest: 64bab5f1f0671dc35b0ceacff092160248f8db9e787055fa065d684ddc690d5b
- current_digest: 64bab5f1f0671dc35b0ceacff092160248f8db9e787055fa065d684ddc690d5b
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612230837-TXXPQ7

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612230837-TXXPQ7
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-23T08:47:37.117Z — VERIFY — ok

By: CODER

Note: Source-check passed with zero violations. Offline workspace, graphical, browser and packaging checks passed. Workspace formatting diagnostics match the baseline.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T08:47:19.992Z, excerpt_hash=sha256:cf46533c8509c8383b2506a9c5c04e90d16a7a40de4827fba9c6bed3b9362a2a

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230837-TXXPQ7/blueprint/resolved-snapshot.json
- old_digest: 64bab5f1f0671dc35b0ceacff092160248f8db9e787055fa065d684ddc690d5b
- current_digest: 64bab5f1f0671dc35b0ceacff092160248f8db9e787055fa065d684ddc690d5b
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612230837-TXXPQ7

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612230837-TXXPQ7 --result verified-202612230837-TXXPQ7 --commit f8327222f3ec10ec5a18cda87a943514ffbb8a9d
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the scoped commits if separately authorized, then rerun the source and packaging checks.

## Findings

- `cargo run --offline --locked -q -p openburseg-source-check` passed with zero violations. It checked 318 production and 99 test-only Rust files.
- `cargo test --offline --locked --workspace --quiet` passed (791 tests). `cargo test --offline --locked -p openburseg --features graphical --bin openburseg --quiet` passed (68 tests). `node --test web/*.test.cjs` passed (13 tests).
- `cargo fmt --all -- --check` still exits 1 for the baseline formatting debt. Its baseline and final nonempty, location-independent formatting hunks match exactly (1,913). `git diff --check` and `git diff --cached --check` passed.
- `python3 -B tools/build_web.py --debug --output <fresh-directory>` passed with and without `--fingerprint`. The standard web inventory validator and desktop notice staging both confirmed the two notice files and all linked local licenses. Concatenating the two notice files reproduces the original byte for byte.
- `node .agentplane/policy/check-routing.mjs` and `ap doctor` passed.
- Checked all 30 modified production Rust files against the baseline. The source tokens matched after removing documentation and normalizing the field layout of three documented enum variants. No Rust file required extraction and no function was relocated. The only executable Rust change is the source-check exception for the generated top-level Cargo.lock and its targeted test. The tracked lockfile is unchanged.
