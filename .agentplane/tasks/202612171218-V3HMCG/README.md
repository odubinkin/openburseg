---
id: "202612171218-V3HMCG"
title: "Merge graphics refactoring and set OpenBurseg 0.2.9"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "Run graphical tests, macOS and WASM builds, and public provenance offline"
  - "Verify merge ancestry and package version"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T12:18:54.343Z"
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
    at: "2026-12-17T12:18:58.656Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-17T12:18:58.656Z"
doc_updated_by: "CODER"
description: "Integrate graphics-refactoring into the local main branch, set the OpenBurseg application version to 0.2.9 in the manifest and lockfile, and verify the merged result offline."
sections:
  Summary: "Merge graphics-refactoring into the local main branch and set the OpenBurseg application version to 0.2.9 in the merge commit."
  Scope: "Integrate the existing graphics-refactoring history. Change the application version in Cargo.toml and Cargo.lock. Record local verification evidence for the combined tree."
  Plan: "Local integration plan for version 0.2.9. Keep the existing feature commits as merge ancestry, record the version bump in the merge commit, and verify version consistency, tests, builds and provenance. Publication scope is local main."
  Verify Steps: |-
    1. Confirm the merge has both expected parents and includes the approved graphics-refactoring tip.
    2. Check the OpenBurseg version using `cargo metadata --offline --locked --no-deps --format-version 1` and the OpenBurseg package in Cargo.lock.
    3. Run `cargo test --offline --locked --all-targets --features graphical,test-support` and build the graphical release binary for macOS and WASM offline.
    4. Run `python3 -B tools/provenance.py public` and check the version diff and final tracked state.
  Verification: ""
  Rollback Plan: "Revert the merge with main as the first-parent baseline if an authorized rollback is required."
id_source: "generated"
---
## Summary

Merge graphics-refactoring into the local main branch and set the OpenBurseg application version to 0.2.9 in the merge commit.

## Scope

Integrate the existing graphics-refactoring history. Change the application version in Cargo.toml and Cargo.lock. Record local verification evidence for the combined tree.

## Plan

Local integration plan for version 0.2.9. Keep the existing feature commits as merge ancestry, record the version bump in the merge commit, and verify version consistency, tests, builds and provenance. Publication scope is local main.

## Verify Steps

1. Confirm the merge has both expected parents and includes the approved graphics-refactoring tip.
2. Check the OpenBurseg version using `cargo metadata --offline --locked --no-deps --format-version 1` and the OpenBurseg package in Cargo.lock.
3. Run `cargo test --offline --locked --all-targets --features graphical,test-support` and build the graphical release binary for macOS and WASM offline.
4. Run `python3 -B tools/provenance.py public` and check the version diff and final tracked state.

## Verification


## Rollback Plan

Revert the merge with main as the first-parent baseline if an authorized rollback is required.
