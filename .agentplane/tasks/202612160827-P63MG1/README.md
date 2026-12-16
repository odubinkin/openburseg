---
id: "202612160827-P63MG1"
title: "Split browser distribution from local resource packs"
status: "DOING"
priority: "high"
owner: "CODER"
revision: 6
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
  - "refactoring-02"
verify:
  - "cargo run --locked -p openburseg-source-check"
  - "cargo test --locked --workspace"
  - "cargo test --locked -p openburseg --features graphical --bin openburseg"
  - "cargo test --locked -p openburseg-extractor -- --include-ignored"
  - "python3 tools/test_coverage.py full --offline"
  - "python3 tools/test_coverage.py public --offline"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T08:27:42.206Z"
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
    at: "2026-12-16T08:27:46.673Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T08:40:19.470Z"
doc_updated_by: "CODER"
description: "Implement the web packaging boundary in P0 of docs/specs/refactoring-02.md, including a data-free fresh allowlisted build, a separate validated local pack command, bounded explicit browser selection with retry, public and local browser coverage, documentation and a clean-checkout build gate."
sections:
  Summary: |-
    Split browser distribution from local resource packs

    Implement the web packaging boundary in P0 of docs/specs/refactoring-02.md, including a data-free fresh allowlisted build, a separate validated local pack command, bounded explicit browser selection with retry, public and local browser coverage, documentation and a clean-checkout build gate.
  Scope: |-
    - In scope: Implement the web packaging boundary in P0 of docs/specs/refactoring-02.md, including a data-free fresh allowlisted build, a separate validated local pack command, bounded explicit browser selection with retry, public and local browser coverage, documentation and a clean-checkout build gate.
    - Out of scope: unrelated refactors not required for "Split browser distribution from local resource packs".
  Plan: "Split local manifest verification and archive encoding from the public browser builder. Keep guarded artifact reads and a clean allowlisted output. Replace URL fetching with an explicit bounded local-file chooser and a retryable startup. Update the smoke driver, coverage, CI, package docs, and distribution notes as one change. Prove data-free builds and local success without serving a pack."
  Verify Steps: |-
    1. Run cargo run --locked -p openburseg-source-check, cargo test --locked --workspace, and cargo test --locked -p openburseg --features graphical --bin openburseg. The source contract, Rust workspace, and graphical host must pass.
    2. Run python3 tools/test_coverage.py public --offline. Inventory the data-free browser build, verify repeat builds in fresh output, refuse a nonempty stale-pack destination intact, and drive the chooser through cancel, oversized, malformed and retry with no pack request. Verify clean native/web build and public suite in a repository copy without assets or ROM, including test-binary inventory.
    3. Run cargo test --locked -p openburseg-extractor -- --include-ignored and python3 tools/test_coverage.py full --offline with local inputs. Verify successful chooser retry, audio opening once after successful load, and the existing local browser gameplay checks.
    4. Run git diff --check and review staged paths for resource exclusion before recording results.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: "The first Coverage public build exposed Cargo auto-discovery of a helper at src/bin/web_pack.rs. Moving that helper to src/bin/web_pack/mod.rs corrected the target inventory; all final Rust and browser runs passed. The earlier target/web was removed on user request. All subsequent browser runs used fresh paths; the local gameplay test kept screenshots in memory only. The hosted-runner cache policy was exercised locally by setting the runner environment marker. Hosted CI itself was not run."
id_source: "generated"
---
## Summary

Split browser distribution from local resource packs

Implement the web packaging boundary in P0 of docs/specs/refactoring-02.md, including a data-free fresh allowlisted build, a separate validated local pack command, bounded explicit browser selection with retry, public and local browser coverage, documentation and a clean-checkout build gate.

## Scope

- In scope: Implement the web packaging boundary in P0 of docs/specs/refactoring-02.md, including a data-free fresh allowlisted build, a separate validated local pack command, bounded explicit browser selection with retry, public and local browser coverage, documentation and a clean-checkout build gate.
- Out of scope: unrelated refactors not required for "Split browser distribution from local resource packs".

## Plan

Split local manifest verification and archive encoding from the public browser builder. Keep guarded artifact reads and a clean allowlisted output. Replace URL fetching with an explicit bounded local-file chooser and a retryable startup. Update the smoke driver, coverage, CI, package docs, and distribution notes as one change. Prove data-free builds and local success without serving a pack.

## Verify Steps

1. Run cargo run --locked -p openburseg-source-check, cargo test --locked --workspace, and cargo test --locked -p openburseg --features graphical --bin openburseg. The source contract, Rust workspace, and graphical host must pass.
2. Run python3 tools/test_coverage.py public --offline. Inventory the data-free browser build, verify repeat builds in fresh output, refuse a nonempty stale-pack destination intact, and drive the chooser through cancel, oversized, malformed and retry with no pack request. Verify clean native/web build and public suite in a repository copy without assets or ROM, including test-binary inventory.
3. Run cargo test --locked -p openburseg-extractor -- --include-ignored and python3 tools/test_coverage.py full --offline with local inputs. Verify successful chooser retry, audio opening once after successful load, and the existing local browser gameplay checks.
4. Run git diff --check and review staged paths for resource exclusion before recording results.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

The first Coverage public build exposed Cargo auto-discovery of a helper at src/bin/web_pack.rs. Moving that helper to src/bin/web_pack/mod.rs corrected the target inventory; all final Rust and browser runs passed. The earlier target/web was removed on user request. All subsequent browser runs used fresh paths; the local gameplay test kept screenshots in memory only. The hosted-runner cache policy was exercised locally by setting the runner environment marker. Hosted CI itself was not run.
