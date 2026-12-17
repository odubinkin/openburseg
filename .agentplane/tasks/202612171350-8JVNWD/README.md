---
id: "202612171350-8JVNWD"
title: "Integrate controls and set OpenBurseg 0.3.0"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 6
origin:
  system: "manual"
depends_on:
  - "202612171347-V0D340"
tags:
  - "code"
verify:
  - "CARGO_NET_OFFLINE=true python3 tools/test_coverage.py public --browser"
  - "RUSTDOCFLAGS=\"-D rustdoc::broken_intra_doc_links\" cargo doc --offline --locked --workspace --all-features --no-deps --document-private-items"
  - "cargo metadata --offline --locked --no-deps --format-version 1"
  - "cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check"
  - "git merge-base --is-ancestor controls main && git diff --check"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T13:50:55.656Z"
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
    at: "2026-12-17T13:52:21.297Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-17T13:52:21.297Z"
doc_updated_by: "CODER"
description: "Advance local main to the verified controls branch with the OpenBurseg package version set to 0.3.0."
sections:
  Summary: |-
    Integrate the controls work into local main at OpenBurseg 0.3.0.

    Version notes
    - Modern mouse controls support click selection, drag selection, group orders and right-click cancellation. The handedness setting swaps the mouse buttons. Classic controls remain available.
    - The live HUD displays the group size and selection markers, indicates radar coverage, and shows the command cursor while units are selected.
    - Source quality checks pass with the Rustdoc added to the display, audit and controls code.
  Scope: |-
    - In scope: Advance local main to the verified controls branch with the OpenBurseg package version set to 0.3.0.
    - Out of scope: unrelated refactors not required for "Integrate controls and set OpenBurseg 0.3.0".
  Plan: "Local version plan for OpenBurseg 0.3.0, with no tag or publication. Wait for the Modern mouse task, update the two Cargo version declarations, run the local Source quality workflow and check the integrated change notes. Fast-forward local main only once the version and checks pass."
  Verify Steps: |-
    1. Run `cargo metadata --offline --locked --no-deps --format-version 1`. Check that the openburseg package is 0.3.0 and the lockfile resolves with the same version.
    2. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check`. Expect zero violations.
    3. Run `CARGO_NET_OFFLINE=true python3 tools/test_coverage.py public --browser`. Expect public tests and Chromium smoke checks to pass and both coverage summaries to exist.
    4. Run `RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --offline --locked --workspace --all-features --no-deps --document-private-items`. Expect successful generation with strict intra-doc links.
    5. Run `git merge-base --is-ancestor controls main && git diff --check`. Confirm the verified controls changes are in local main, the package version is 0.3.0, and the working tree is clean at closure.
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

Integrate the controls work into local main at OpenBurseg 0.3.0.

Version notes
- Modern mouse controls support click selection, drag selection, group orders and right-click cancellation. The handedness setting swaps the mouse buttons. Classic controls remain available.
- The live HUD displays the group size and selection markers, indicates radar coverage, and shows the command cursor while units are selected.
- Source quality checks pass with the Rustdoc added to the display, audit and controls code.

## Scope

- In scope: Advance local main to the verified controls branch with the OpenBurseg package version set to 0.3.0.
- Out of scope: unrelated refactors not required for "Integrate controls and set OpenBurseg 0.3.0".

## Plan

Local version plan for OpenBurseg 0.3.0, with no tag or publication. Wait for the Modern mouse task, update the two Cargo version declarations, run the local Source quality workflow and check the integrated change notes. Fast-forward local main only once the version and checks pass.

## Verify Steps

1. Run `cargo metadata --offline --locked --no-deps --format-version 1`. Check that the openburseg package is 0.3.0 and the lockfile resolves with the same version.
2. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check`. Expect zero violations.
3. Run `CARGO_NET_OFFLINE=true python3 tools/test_coverage.py public --browser`. Expect public tests and Chromium smoke checks to pass and both coverage summaries to exist.
4. Run `RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --offline --locked --workspace --all-features --no-deps --document-private-items`. Expect successful generation with strict intra-doc links.
5. Run `git merge-base --is-ancestor controls main && git diff --check`. Confirm the verified controls changes are in local main, the package version is 0.3.0, and the working tree is clean at closure.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
