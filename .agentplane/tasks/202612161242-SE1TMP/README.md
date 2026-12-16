---
id: "202612161242-SE1TMP"
title: "Repair public CI coverage and bump OpenBurseg to 0.2.0"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 7
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "RUSTDOCFLAGS=\"-D rustdoc::broken_intra_doc_links\" cargo doc --locked --workspace --all-features --no-deps --document-private-items"
  - "cargo fetch --locked"
  - "cargo metadata --locked --no-deps --format-version 1"
  - "cargo run --locked -p openburseg-source-check"
  - "git diff --check"
  - "python3 tools/test_coverage.py public --browser"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T12:43:21.192Z"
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
    at: "2026-12-16T12:43:31.591Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T12:43:31.591Z"
doc_updated_by: "CODER"
description: "Correct stale source coverage exclusions, validate all public CI checks in local Linux, then bump the application version to 0.2.0 and verify it again."
sections:
  Summary: |-
    Repair public CI coverage and bump OpenBurseg to 0.2.0

    Correct stale source coverage exclusions, validate all public CI checks in local Linux, then bump the application version to 0.2.0 and verify it again.
  Scope: "Correct proven stale coverage exclusions reported by the public suite. Run every executable Source quality workflow check in local Linux. Bump only the openburseg application package and corresponding lockfile entry to 0.2.0 after the checks pass, then repeat them. Store local CI evidence and close the AgentPlane task locally."
  Plan: "Correct stale exclusions using the unchanged coverage validator and local Linux CI. Fix any further conflicts reported by the suite. After the workflow passes at the existing version, bump the openburseg package to 0.2.0 and repeat verification. Record evidence and close locally."
  Verify Steps: |-
    1. In local Linux, run `cargo run --locked -p openburseg-source-check` and `cargo fetch --locked`. Expect successful lint, Rustdoc layout checks, and locked dependency resolution.
    2. Install the workflow-pinned Playwright and Chromium shell. Run `python3 tools/test_coverage.py public --browser`. Expect a passing public suite, two nonempty coverage summaries, and successful data-free browser and WASM checks. LLVM must report no covered source line marked unreachable.
    3. Run `RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --locked --workspace --all-features --no-deps --document-private-items`. Expect a successful workspace documentation build.
    4. After steps 1–3 pass, bump the application version. Repeat steps 1–3 and run `cargo metadata --locked --no-deps --format-version 1`. Expect only the openburseg package version to become 0.2.0.
    5. Run `git diff --check` and confirm the tracked change set matches the approved scope.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the scoped implementation commit to restore the original comments and Cargo package version together."
  Findings: ""
id_source: "generated"
---
## Summary

Repair public CI coverage and bump OpenBurseg to 0.2.0

Correct stale source coverage exclusions, validate all public CI checks in local Linux, then bump the application version to 0.2.0 and verify it again.

## Scope

Correct proven stale coverage exclusions reported by the public suite. Run every executable Source quality workflow check in local Linux. Bump only the openburseg application package and corresponding lockfile entry to 0.2.0 after the checks pass, then repeat them. Store local CI evidence and close the AgentPlane task locally.

## Plan

Correct stale exclusions using the unchanged coverage validator and local Linux CI. Fix any further conflicts reported by the suite. After the workflow passes at the existing version, bump the openburseg package to 0.2.0 and repeat verification. Record evidence and close locally.

## Verify Steps

1. In local Linux, run `cargo run --locked -p openburseg-source-check` and `cargo fetch --locked`. Expect successful lint, Rustdoc layout checks, and locked dependency resolution.
2. Install the workflow-pinned Playwright and Chromium shell. Run `python3 tools/test_coverage.py public --browser`. Expect a passing public suite, two nonempty coverage summaries, and successful data-free browser and WASM checks. LLVM must report no covered source line marked unreachable.
3. Run `RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --locked --workspace --all-features --no-deps --document-private-items`. Expect a successful workspace documentation build.
4. After steps 1–3 pass, bump the application version. Repeat steps 1–3 and run `cargo metadata --locked --no-deps --format-version 1`. Expect only the openburseg package version to become 0.2.0.
5. Run `git diff --check` and confirm the tracked change set matches the approved scope.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the scoped implementation commit to restore the original comments and Cargo package version together.

## Findings
