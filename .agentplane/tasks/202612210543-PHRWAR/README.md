---
id: "202612210543-PHRWAR"
title: "Fix Rust source documentation CI violations"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check` and require zero source-check violations."
  - "Run `git diff --check` and inspect the patch to confirm both Rust files change only in documentation comments."
plan_approval:
  state: "approved"
  updated_at: "2026-12-21T05:43:36.289Z"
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
    at: "2026-12-21T05:43:42.316Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-21T05:43:42.316Z"
doc_updated_by: "CODER"
description: "Document WaveOut pause and restart parameters and results and the own-base attack preference result."
sections:
  Summary: "Resolve the five Rust documentation violations reported by the source-quality CI job."
  Scope: "Update documentation comments for waveOutPause and waveOutRestart in src/bin/audio_output/desktop/windows.rs and attack_own_base in src/bin/host/settings.rs."
  Plan: "Add the five missing documentation entries in the two reported Rust files. Verify with the offline CI source checker and git diff --check."
  Verify Steps: |-
    1. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check` and require zero violations.
    2. Run `git diff --check` and inspect the patch to confirm both Rust files change only in documentation comments.
  Verification: "Pending implementation."
  Rollback Plan: "Revert the task's documentation comment changes."
  Findings: "The source checker reports two missing parameter descriptions and three missing return descriptions."
id_source: "generated"
---
## Summary

Resolve the five Rust documentation violations reported by the source-quality CI job.

## Scope

Update documentation comments for waveOutPause and waveOutRestart in src/bin/audio_output/desktop/windows.rs and attack_own_base in src/bin/host/settings.rs.

## Plan

Add the five missing documentation entries in the two reported Rust files. Verify with the offline CI source checker and git diff --check.

## Verify Steps

1. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check` and require zero violations.
2. Run `git diff --check` and inspect the patch to confirm both Rust files change only in documentation comments.

## Verification

Pending implementation.

## Rollback Plan

Revert the task's documentation comment changes.

## Findings

The source checker reports two missing parameter descriptions and three missing return descriptions.
