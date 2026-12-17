---
id: "202612171330-YBKA87"
title: "Restore Source quality CI"
status: "DOING"
priority: "high"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "CARGO_NET_OFFLINE=true python3 tools/test_coverage.py public --browser"
  - "RUSTDOCFLAGS=\"-D rustdoc::broken_intra_doc_links\" cargo doc --offline --locked --workspace --all-features --no-deps --document-private-items"
  - "cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check"
  - "git diff --check"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T13:30:43.618Z"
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
    at: "2026-12-17T13:30:48.514Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-17T13:30:48.514Z"
doc_updated_by: "CODER"
description: "Complete missing Rustdoc reported by the Source quality workflow and verify the public checks."
sections:
  Summary: |-
    Restore Source quality CI

    Complete missing Rustdoc reported by the Source quality workflow and verify the public checks.
  Scope: |-
    - In scope: Complete missing Rustdoc reported by the Source quality workflow and verify the public checks.
    - Out of scope: unrelated refactors not required for "Restore Source quality CI".
  Plan: "Match the failing GitHub source-check step against the current checkout, document the flagged Rust APIs and internal helpers, run the public CI checks with cached dependencies, and record the results and commit."
  Verify Steps: |-
    1. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check`. Expect zero source layout and Rustdoc violations.
    2. Run `CARGO_NET_OFFLINE=true python3 tools/test_coverage.py public --browser`. Expect all public native and browser checks to pass and both coverage summaries to be present.
    3. Run `RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --offline --locked --workspace --all-features --no-deps --document-private-items`. Expect successful workspace documentation generation with strict links.
    4. Run `git diff --check` and inspect the source diff. Expect only Rustdoc additions without whitespace errors.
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

Restore Source quality CI

Complete missing Rustdoc reported by the Source quality workflow and verify the public checks.

## Scope

- In scope: Complete missing Rustdoc reported by the Source quality workflow and verify the public checks.
- Out of scope: unrelated refactors not required for "Restore Source quality CI".

## Plan

Match the failing GitHub source-check step against the current checkout, document the flagged Rust APIs and internal helpers, run the public CI checks with cached dependencies, and record the results and commit.

## Verify Steps

1. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check`. Expect zero source layout and Rustdoc violations.
2. Run `CARGO_NET_OFFLINE=true python3 tools/test_coverage.py public --browser`. Expect all public native and browser checks to pass and both coverage summaries to be present.
3. Run `RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --offline --locked --workspace --all-features --no-deps --document-private-items`. Expect successful workspace documentation generation with strict links.
4. Run `git diff --check` and inspect the source diff. Expect only Rustdoc additions without whitespace errors.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
