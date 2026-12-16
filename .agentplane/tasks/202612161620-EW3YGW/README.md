---
id: "202612161620-EW3YGW"
title: "Autosave the start of the next campaign mission after victory"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
blueprint_request: "code.direct"
verify:
  - "cargo run --offline --locked -p openburseg-source-check"
  - "cargo test --offline --locked -p openburseg --features graphical --bin openburseg"
  - "git diff --check"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T16:23:17.751Z"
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
    body: "Start: Record the next mission after a campaign victory and restore its briefing through normal load flows."
events:
  -
    type: "status"
    at: "2026-12-16T16:24:44.083Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Record the next mission after a campaign victory and restore its briefing through normal load flows."
doc_version: 3
doc_updated_at: "2026-12-16T16:24:44.083Z"
doc_updated_by: "CODER"
description: "Save the next campaign mission at its starting state after each victory that advances to another mission, and verify that the normal load flow restores that state."
sections:
  Summary: "Create a next-mission checkpoint on campaign victory and load it through Continue or Load Game."
  Scope: "Campaign result handoff, save encoding and inspection, host restoration, targeted tests, and player instructions. The version bump follows this task."
  Plan: "On victory, persist a checkpoint that opens the next mission briefing for the same house through the existing load and continue screens. Preserve paused saves and avoid autosaves after losses or final campaign victories."
  Verify Steps: |-
    1. Run `cargo test --offline --locked -p openburseg --features graphical --bin openburseg` and `cargo test --offline --locked -p openburseg --lib save::tests`. Cover the result transition, one saved checkpoint, next-mission load, defeat, final victory, and paused-save compatibility.
    2. Run `cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown` to check the browser host.
    3. Run `cargo run --offline --locked -p openburseg-source-check` and `git diff --check`.
  Verification: "Pending."
  Rollback Plan: "Revert the autosave commit."
  Findings: "Pending."
id_source: "generated"
---
## Summary

Create a next-mission checkpoint on campaign victory and load it through Continue or Load Game.

## Scope

Campaign result handoff, save encoding and inspection, host restoration, targeted tests, and player instructions. The version bump follows this task.

## Plan

On victory, persist a checkpoint that opens the next mission briefing for the same house through the existing load and continue screens. Preserve paused saves and avoid autosaves after losses or final campaign victories.

## Verify Steps

1. Run `cargo test --offline --locked -p openburseg --features graphical --bin openburseg` and `cargo test --offline --locked -p openburseg --lib save::tests`. Cover the result transition, one saved checkpoint, next-mission load, defeat, final victory, and paused-save compatibility.
2. Run `cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown` to check the browser host.
3. Run `cargo run --offline --locked -p openburseg-source-check` and `git diff --check`.

## Verification

Pending.

## Rollback Plan

Revert the autosave commit.

## Findings

Pending.
