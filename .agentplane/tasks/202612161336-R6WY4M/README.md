---
id: "202612161336-R6WY4M"
title: "Audition three Enhanced mixes in place of Classic"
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
  updated_at: "2026-12-16T13:36:46.730Z"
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
    body: "Start: Retire Classic and implement the three listening profiles."
events:
  -
    type: "status"
    at: "2026-12-16T13:36:47.119Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Retire Classic and implement the three listening profiles."
doc_version: 3
doc_updated_at: "2026-12-16T13:36:47.119Z"
doc_updated_by: "CODER"
description: "Retire Classic, preserve a reference, and tune two smoother Enhanced profiles with live audition in the settings menu."
sections:
  Summary: "Replace Classic with three Enhanced listening profiles."
  Scope: "Audio mix, options selection, tests and local ignored audition renders from installed assets. No release."
  Plan: "Keep Enhanced as Clear, make Balanced the default, add Warm and crossfade without interrupting audio. Check representative music, voices and settings."
  Verify Steps: "Run cargo test --offline -p openburseg --features graphical and git diff --check. Compare local renders for levels and clipping."
  Verification: "Pending."
  Rollback Plan: "Revert the implementation commit."
  Findings: "Subjective preference will be determined by listening."
id_source: "generated"
---
## Summary

Replace Classic with three Enhanced listening profiles.

## Scope

Audio mix, options selection, tests and local ignored audition renders from installed assets. No release.

## Plan

Keep Enhanced as Clear, make Balanced the default, add Warm and crossfade without interrupting audio. Check representative music, voices and settings.

## Verify Steps

Run cargo test --offline -p openburseg --features graphical and git diff --check. Compare local renders for levels and clipping.

## Verification

Pending.

## Rollback Plan

Revert the implementation commit.

## Findings

Subjective preference will be determined by listening.
