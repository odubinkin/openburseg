---
id: "202612211001-7D092A"
title: "Explain why to play OpenBurseg in the README"
status: "DOING"
priority: "med"
owner: "DOCS"
revision: 5
origin:
  system: "manual"
depends_on: []
tags:
  - "docs"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-21T10:01:23.964Z"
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
    author: "DOCS"
    body: "Start: Document the five approved gameplay benefits in the English README."
events:
  -
    type: "status"
    at: "2026-12-21T10:01:25.285Z"
    author: "DOCS"
    from: "TODO"
    to: "DOING"
    note: "Start: Document the five approved gameplay benefits in the English README."
doc_version: 3
doc_updated_at: "2026-12-21T10:01:25.285Z"
doc_updated_by: "DOCS"
description: "Introduce five player benefits in English before the license section of README.md."
sections:
  Summary: |-
    Explain why to play OpenBurseg in the README

    Introduce five player benefits in English before the license section of README.md.
  Scope: |-
    - In scope: Introduce five player benefits in English before the license section of README.md.
    - Out of scope: unrelated refactors not required for "Explain why to play OpenBurseg in the README".
  Plan: "Add five English bullets after the introduction covering in-game saves, widescreen, zoom, sound profiles and group orders. Check claims and run docs checks."
  Verify Steps: |-
    1. Review git diff -- README.md for five English benefits before License and game data. Compare with controls and pause settings.
    2. Run git diff --check, node .agentplane/policy/check-routing.mjs and ap doctor. Expect clean checks and no new link issues.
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

Explain why to play OpenBurseg in the README

Introduce five player benefits in English before the license section of README.md.

## Scope

- In scope: Introduce five player benefits in English before the license section of README.md.
- Out of scope: unrelated refactors not required for "Explain why to play OpenBurseg in the README".

## Plan

Add five English bullets after the introduction covering in-game saves, widescreen, zoom, sound profiles and group orders. Check claims and run docs checks.

## Verify Steps

1. Review git diff -- README.md for five English benefits before License and game data. Compare with controls and pause settings.
2. Run git diff --check, node .agentplane/policy/check-routing.mjs and ap doctor. Expect clean checks and no new link issues.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
