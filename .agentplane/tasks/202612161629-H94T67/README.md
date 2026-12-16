---
id: "202612161629-H94T67"
title: "Set local OpenBurseg application version to 0.2.5"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on:
  - "202612161613-C2N46T"
  - "202612161620-EW3YGW"
tags:
  - "code"
blueprint_request: "code.direct"
verify:
  - "cargo metadata --offline --locked --no-deps --format-version 1"
  - "cargo test --offline --locked --features graphical"
  - "git diff --check"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T16:29:24.810Z"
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
    body: "Start: Set the OpenBurseg application version to 0.2.5 after the completed campaign autosave and desktop startup work."
events:
  -
    type: "status"
    at: "2026-12-16T16:33:26.406Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Set the OpenBurseg application version to 0.2.5 after the completed campaign autosave and desktop startup work."
doc_version: 3
doc_updated_at: "2026-12-16T16:33:26.406Z"
doc_updated_by: "CODER"
description: "Update the local game manifest and lockfile after the desktop ROM and campaign autosave changes. Build desktop packages for local use without publication or a tag."
sections:
  Summary: "Set the local application version to 0.2.5 after the desktop ROM and autosave tasks."
  Scope: "The game manifest and lockfile, local macOS and Windows desktop packages, and release evidence. No release tag or publication."
  Plan: "Release plan: version=0.2.5, tag=none, scope=local application version and desktop package verification after both feature tasks."
  Verify Steps: |-
    1. Check `cargo metadata --offline --locked --no-deps --format-version 1` for game version 0.2.5 and verify Cargo.lock matches.
    2. Run `cargo test --offline --locked --features graphical` and `cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown`.
    3. Build the macOS and Windows packages offline with the repository packaging tool. Validate the macOS bundle version and signature and the Windows extractor icon resources.
    4. Run `cargo run --offline --locked -p openburseg-source-check` and `git diff --check`.
  Verification: "Pending."
  Rollback Plan: "Revert the scoped version commit."
  Findings: |-
    Local 0.2.5 release notes
    - Extract resources next to mission saves and open the game from a dropped ROM.
    - Automatically resume a campaign from the next mission briefing after victory.
    - The standalone Windows extractor has an icon derived from the game and keeps its console open after successful extraction.

    No active agentplane incidents. No release tag or publication.
id_source: "generated"
---
## Summary

Set the local application version to 0.2.5 after the desktop ROM and autosave tasks.

## Scope

The game manifest and lockfile, local macOS and Windows desktop packages, and release evidence. No release tag or publication.

## Plan

Release plan: version=0.2.5, tag=none, scope=local application version and desktop package verification after both feature tasks.

## Verify Steps

1. Check `cargo metadata --offline --locked --no-deps --format-version 1` for game version 0.2.5 and verify Cargo.lock matches.
2. Run `cargo test --offline --locked --features graphical` and `cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown`.
3. Build the macOS and Windows packages offline with the repository packaging tool. Validate the macOS bundle version and signature and the Windows extractor icon resources.
4. Run `cargo run --offline --locked -p openburseg-source-check` and `git diff --check`.

## Verification

Pending.

## Rollback Plan

Revert the scoped version commit.

## Findings

Local 0.2.5 release notes
- Extract resources next to mission saves and open the game from a dropped ROM.
- Automatically resume a campaign from the next mission briefing after victory.
- The standalone Windows extractor has an icon derived from the game and keeps its console open after successful extraction.

No active agentplane incidents. No release tag or publication.
