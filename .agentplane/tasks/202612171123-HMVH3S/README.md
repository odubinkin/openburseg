---
id: "202612171123-HMVH3S"
title: "Apply Extended graphics effects live in the pause Graphics page"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 6
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "Native and browser render audit with synthetic pause Graphics previews"
  - "cargo test --all-targets"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T11:23:23.320Z"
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
    at: "2026-12-17T11:23:30.970Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-17T11:23:30.970Z"
doc_updated_by: "CODER"
description: "Render the current pause Graphics page with the selected Extended Pixel Filter and Display Effect immediately while preserving ordinary authored screen output and ROM-free tests."
sections:
  Summary: "Show the selected Extended Pixel Filter and Display Effect while the user changes them on the pause Graphics page."
  Scope: "Route the authored Graphics raster through the existing GPU stages. Keep Classic Effect on other authored pages and preserve ordinary gameplay settings, cursor ordering, and fallback. Use synthetic data for verification."
  Plan: "Introduce a shared authored-screen output path with a live preview specific to Extended Graphics. Remove the deferred-application hint and update user-facing documentation. Evaluate the normal menu input and output paths with synthetic frame readbacks on desktop and browser."
  Verify Steps: |-
    1. Run `CARGO_NET_OFFLINE=true cargo test --all-targets`.
    2. Run the native and Chromium render audits. Verify retained Graphics pixels respond to both settings, mode changes, and leaving and re-entering the page.
    3. Build the release host, run `python3 -B tools/provenance.py public`, and review the task diff.
  Verification: ""
  Rollback Plan: "Revert the isolated implementation commit to restore the previous authored-screen routing. The change requires no settings migration or saved data changes."
id_source: "generated"
---
## Summary

Show the selected Extended Pixel Filter and Display Effect while the user changes them on the pause Graphics page.

## Scope

Route the authored Graphics raster through the existing GPU stages. Keep Classic Effect on other authored pages and preserve ordinary gameplay settings, cursor ordering, and fallback. Use synthetic data for verification.

## Plan

Introduce a shared authored-screen output path with a live preview specific to Extended Graphics. Remove the deferred-application hint and update user-facing documentation. Evaluate the normal menu input and output paths with synthetic frame readbacks on desktop and browser.

## Verify Steps

1. Run `CARGO_NET_OFFLINE=true cargo test --all-targets`.
2. Run the native and Chromium render audits. Verify retained Graphics pixels respond to both settings, mode changes, and leaving and re-entering the page.
3. Build the release host, run `python3 -B tools/provenance.py public`, and review the task diff.

## Verification


## Rollback Plan

Revert the isolated implementation commit to restore the previous authored-screen routing. The change requires no settings migration or saved data changes.
