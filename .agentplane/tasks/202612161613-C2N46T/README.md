---
id: "202612161613-C2N46T"
title: "Use shared desktop asset storage and open dropped ROMs in 0.2.5"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 7
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
blueprint_request: "code.direct"
verify:
  - "cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown"
  - "cargo run --offline --locked -p openburseg-source-check"
  - "cargo test --offline --locked --features graphical"
  - "git diff --check"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T16:15:07.952Z"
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
    body: "Start: Implement the approved OpenBurseg 0.2.5 CLI, native asset discovery, ROM drop startup and desktop packages."
events:
  -
    type: "status"
    at: "2026-12-16T16:14:41.259Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement the approved OpenBurseg 0.2.5 CLI, native asset discovery, ROM drop startup and desktop packages."
doc_version: 3
doc_updated_at: "2026-12-16T16:15:07.571Z"
doc_updated_by: "CODER"
description: "Update the standalone extractor CLI and native startup, support dropping a ROM onto the desktop game, package the extractor and macOS document launcher, and set the local game version to 0.2.5."
sections:
  Summary: "Align native assets with mission saves, accept dropped ROM paths in the extractor and game, and set the local game version to 0.2.5."
  Scope: "Shared native storage, game launch arguments, extractor CLI and Windows wait, desktop packaging and Finder document delivery, targeted tests and user instructions, and Cargo version parity. Local commits only, with no release tag or publication."
  Plan: "Implement shared native storage, positional ROM extraction, and desktop drop routing. Package the extractor and Finder launcher. Draw an original extractor icon, embed it in the Windows extractor and include the artwork in desktop packages. Set the local version to 0.2.5 and verify launch, extraction, packaging, and native and WASM compatibility without publishing."
  Verify Steps: |-
    1. Run `cargo test --offline --locked --features graphical` to verify CLI parsing, ROM discovery, the native asset lookup and game startup, and existing regressions.
    2. Run `cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown` to verify the web entry point still compiles.
    3. Build a macOS package with `python3 tools/build_desktop.py --output target/desktop/OpenBurseg-0.2.5.app` and test Finder's open-document dispatch with a local test path. Verify a successful default export and follow-on game load with the available local ROM or existing ignored regression test. Check Windows packaging and the pause where local tooling permits. Record any platform checks that cannot run on this host.
    4. Run `cargo run --offline --locked -p openburseg-source-check` and `git diff --check`. Check Cargo and the package metadata for version parity and keep local ROM data out of Git.
  Verification: "Pending."
  Rollback Plan: "Revert the scoped local commits."
  Findings: "Local version update only. The release target is 0.2.5 with no tag. The active incident registry is empty."
id_source: "generated"
---
## Summary

Align native assets with mission saves, accept dropped ROM paths in the extractor and game, and set the local game version to 0.2.5.

## Scope

Shared native storage, game launch arguments, extractor CLI and Windows wait, desktop packaging and Finder document delivery, targeted tests and user instructions, and Cargo version parity. Local commits only, with no release tag or publication.

## Plan

Implement shared native storage, positional ROM extraction, and desktop drop routing. Package the extractor and Finder launcher. Draw an original extractor icon, embed it in the Windows extractor and include the artwork in desktop packages. Set the local version to 0.2.5 and verify launch, extraction, packaging, and native and WASM compatibility without publishing.

## Verify Steps

1. Run `cargo test --offline --locked --features graphical` to verify CLI parsing, ROM discovery, the native asset lookup and game startup, and existing regressions.
2. Run `cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown` to verify the web entry point still compiles.
3. Build a macOS package with `python3 tools/build_desktop.py --output target/desktop/OpenBurseg-0.2.5.app` and test Finder's open-document dispatch with a local test path. Verify a successful default export and follow-on game load with the available local ROM or existing ignored regression test. Check Windows packaging and the pause where local tooling permits. Record any platform checks that cannot run on this host.
4. Run `cargo run --offline --locked -p openburseg-source-check` and `git diff --check`. Check Cargo and the package metadata for version parity and keep local ROM data out of Git.

## Verification

Pending.

## Rollback Plan

Revert the scoped local commits.

## Findings

Local version update only. The release target is 0.2.5 with no tag. The active incident registry is empty.
