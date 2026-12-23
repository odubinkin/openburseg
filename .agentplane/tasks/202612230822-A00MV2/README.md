---
id: "202612230822-A00MV2"
title: "Merge main into network"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 4
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-23T08:22:30.786Z"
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
    body: "Start: Merge the locally approved main tip into network and run the recorded offline verification checks."
events:
  -
    type: "status"
    at: "2026-12-23T08:22:31.187Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Merge the locally approved main tip into network and run the recorded offline verification checks."
doc_version: 3
doc_updated_at: "2026-12-23T08:22:31.187Z"
doc_updated_by: "CODER"
description: "Merge the local main branch into network, preserve changes from both branches, and verify the resulting merge locally."
sections:
  Summary: "Merge local main (f707b76) into network (a9be015)."
  Scope: "Merge existing commits and reconcile overlaps while retaining features from both branches. Include only required merge fixes and this task record. Keep the operation local."
  Plan: |-
    1. Prepare the merge in the current network checkout and resolve any conflicts.
    2. Verify Git ancestry, whitespace, Rust workspace tests, the graphical host build, and browser unit tests offline.
    3. Record checks and close the task against the merge commit.
  Verify Steps: |-
    1. Run `git merge-base --is-ancestor main HEAD` and `git merge-base --is-ancestor a9be015 HEAD` to confirm both branch tips are included.
    2. Run `git diff --check a9be015..HEAD` and check for unresolved paths with `git ls-files -u`. Run `git status --short --untracked-files=all` after task closeout.
    3. Run `cargo test --offline --locked --workspace` and `cargo test --offline --locked -p openburseg --features graphical --bin openburseg` to verify workspace and host code.
    4. Run `node --test web/*.test.cjs` for browser audio, fullscreen, and multiplayer behavior.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Use git merge --abort if the merge is still in progress. If rollback is separately authorized after the merge is committed, revert the merge with network as the mainline parent."
  Findings: ""
id_source: "generated"
---
## Summary

Merge local main (f707b76) into network (a9be015).

## Scope

Merge existing commits and reconcile overlaps while retaining features from both branches. Include only required merge fixes and this task record. Keep the operation local.

## Plan

1. Prepare the merge in the current network checkout and resolve any conflicts.
2. Verify Git ancestry, whitespace, Rust workspace tests, the graphical host build, and browser unit tests offline.
3. Record checks and close the task against the merge commit.

## Verify Steps

1. Run `git merge-base --is-ancestor main HEAD` and `git merge-base --is-ancestor a9be015 HEAD` to confirm both branch tips are included.
2. Run `git diff --check a9be015..HEAD` and check for unresolved paths with `git ls-files -u`. Run `git status --short --untracked-files=all` after task closeout.
3. Run `cargo test --offline --locked --workspace` and `cargo test --offline --locked -p openburseg --features graphical --bin openburseg` to verify workspace and host code.
4. Run `node --test web/*.test.cjs` for browser audio, fullscreen, and multiplayer behavior.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Use git merge --abort if the merge is still in progress. If rollback is separately authorized after the merge is committed, revert the merge with network as the mainline parent.

## Findings
