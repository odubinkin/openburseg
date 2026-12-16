---
id: "202612161305-2BWR08"
title: "Enable pointer selection in menus for OpenBurseg 0.2.1"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
task_kind: "code"
mutation_scope: "code"
verify:
  - "cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check"
  - "cargo test --offline --locked --workspace --all-features"
  - "git diff --check"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T13:05:52.909Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "pending"
  updated_at: null
  updated_by: null
  note: null
  attempts: 0
commit: null
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
events:
  -
    type: "status"
    at: "2026-12-16T13:06:00.610Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T13:06:00.610Z"
doc_updated_by: "CODER"
description: "Enable pointer hover on choices already reachable by arrow keys across startup and campaign screens while preserving keyboard behavior. Bump the local application version to 0.2.1 and verify with synthetic data."
sections:
  Summary: |-
    Enable pointer selection in menus for OpenBurseg 0.2.1

    Enable pointer hover on choices already reachable by arrow keys across startup and campaign screens while preserving keyboard behavior. Bump the local application version to 0.2.1 and verify with synthetic data.
  Scope: |-
    - In scope: Enable pointer hover on choices already reachable by arrow keys across startup and campaign screens while preserving keyboard behavior. Bump the local application version to 0.2.1 and verify with synthetic data.
    - Out of scope: unrelated refactors not required for "Enable pointer selection in menus for OpenBurseg 0.2.1".
  Plan: |-
    1. Audit arrow-key menus and reuse the building panel principle of applying pointer movement as a selection event while allowing stationary pointer and keyboard to coexist.
    2. Wire title, startup and in-mission Settings, confirmation, password, house and briefing choices through their normal host input and rendering paths. Preserve the building panels and existing confirmation controls.
    3. Update the application package and lockfile to 0.2.1. No publication is in scope.
    4. Verify locally with authored synthetic fixtures, source checks and public provenance. Record results and close with a local commit.
  Verify Steps: |-
    1. Run `cargo test --offline --locked --workspace --all-features`. Synthetic regressions exercise title, Settings, confirmation, password, house and briefing hover, keyboard coexistence, and pointer bounds.
    2. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check`. Source layout and documentation checks pass.
    3. Run `python3 -B tools/provenance.py public`. Asset provenance checks pass without ROM or extracted resources.
    4. Run `git diff --check` and review the Cargo package version, lockfile, and host input routes.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: ""
id_source: "generated"
---
## Summary

Enable pointer selection in menus for OpenBurseg 0.2.1

Enable pointer hover on choices already reachable by arrow keys across startup and campaign screens while preserving keyboard behavior. Bump the local application version to 0.2.1 and verify with synthetic data.

## Scope

- In scope: Enable pointer hover on choices already reachable by arrow keys across startup and campaign screens while preserving keyboard behavior. Bump the local application version to 0.2.1 and verify with synthetic data.
- Out of scope: unrelated refactors not required for "Enable pointer selection in menus for OpenBurseg 0.2.1".

## Plan

1. Audit arrow-key menus and reuse the building panel principle of applying pointer movement as a selection event while allowing stationary pointer and keyboard to coexist.
2. Wire title, startup and in-mission Settings, confirmation, password, house and briefing choices through their normal host input and rendering paths. Preserve the building panels and existing confirmation controls.
3. Update the application package and lockfile to 0.2.1. No publication is in scope.
4. Verify locally with authored synthetic fixtures, source checks and public provenance. Record results and close with a local commit.

## Verify Steps

1. Run `cargo test --offline --locked --workspace --all-features`. Synthetic regressions exercise title, Settings, confirmation, password, house and briefing hover, keyboard coexistence, and pointer bounds.
2. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check`. Source layout and documentation checks pass.
3. Run `python3 -B tools/provenance.py public`. Asset provenance checks pass without ROM or extracted resources.
4. Run `git diff --check` and review the Cargo package version, lockfile, and host input routes.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
