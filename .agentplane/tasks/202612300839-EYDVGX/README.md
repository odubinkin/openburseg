---
id: "202612300839-EYDVGX"
title: "Verify dev CI and publish OpenBurseg v0.5.0"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-30T08:39:44.800Z"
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
    body: "Start: Repair Source quality and verify dev before merging the version bump and publishing v0.5.0."
events:
  -
    type: "status"
    at: "2026-12-30T08:39:45.332Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Repair Source quality and verify dev before merging the version bump and publishing v0.5.0."
doc_version: 3
doc_updated_at: "2026-12-30T08:39:45.332Z"
doc_updated_by: "CODER"
description: "Check dev GitHub Actions, repair failures, merge dev into main with Cargo version bump and release notes, publish annotated tag and verify desktop release."
sections:
  Summary: "Restore dev CI and ship OpenBurseg 0.5.0."
  Scope: "CI failures, Cargo package and lockfile, release notes, main merge and annotated tag."
  Plan: "Release plan: version=0.5.0, tag=v0.5.0, scope=repair dev CI, verify, merge dev into main with Cargo bump and notes, publish and monitor Desktop release."
  Verify Steps: "Run cargo run --locked --target-dir target/source-check -p openburseg-source-check and check Source quality on dev. Verify cargo metadata --locked --no-deps --format-version 1, release notes and merge parents. Check GitHub Actions on the release."
  Verification: "Pending CI."
  Rollback Plan: "Revert the merge with mainline parent one if approved. Never overwrite a published tag."
  Findings: "Source quality 52713234171 reported 55 violations. The incident registry has no active entries."
id_source: "generated"
---
## Summary

Restore dev CI and ship OpenBurseg 0.5.0.

## Scope

CI failures, Cargo package and lockfile, release notes, main merge and annotated tag.

## Plan

Release plan: version=0.5.0, tag=v0.5.0, scope=repair dev CI, verify, merge dev into main with Cargo bump and notes, publish and monitor Desktop release.

## Verify Steps

Run cargo run --locked --target-dir target/source-check -p openburseg-source-check and check Source quality on dev. Verify cargo metadata --locked --no-deps --format-version 1, release notes and merge parents. Check GitHub Actions on the release.

## Verification

Pending CI.

## Rollback Plan

Revert the merge with mainline parent one if approved. Never overwrite a published tag.

## Findings

Source quality 52713234171 reported 55 violations. The incident registry has no active entries.
