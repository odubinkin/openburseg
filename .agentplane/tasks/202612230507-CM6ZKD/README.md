---
id: "202612230507-CM6ZKD"
title: "Create the web assets volume automatically"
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
  - "Resolve the Compose configuration with the default and overridden asset-volume names."
  - "Run git diff --check and confirm clean final git status."
  - "Run the documented bootstrap against a disposable Compose project without a precreated assets volume. Verify the volume is created, the build waits on an empty volume, and the deployment starts after the pack fixture is copied."
plan_approval:
  state: "approved"
  updated_at: "2026-12-23T05:07:31.080Z"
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
    at: "2026-12-23T05:07:35.738Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-23T05:07:35.738Z"
doc_updated_by: "CODER"
description: "Make Docker Compose provision the named volume on first deployment and document how to populate it and start the web stack."
sections:
  Summary: |-
    Create the web assets volume automatically

    Make Docker Compose provision the named volume on first deployment and document how to populate it and start the web stack.
  Scope: "Update docker-compose.web.yml and README.md only. Make Compose create the configured assets volume, retain its existing default name and override, and document initialization, asset upload, deployment, and volume retention."
  Plan: "Remove the external declaration for the assets volume, document first deployment, and check the workflow with an isolated project on the local Docker engine."
  Verify Steps: |-
    1. Resolve the Compose config and check both default and overridden volume names.
    2. Run the README bootstrap against an isolated Compose project with no assets volume. Check automatic creation and the empty-volume gate. Upload a non-empty fixture with the README command, start Nginx, and verify HTTP 200 for WASM and 404 for assets.pack.
    3. Run git diff --check and inspect final git status.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the two scope files and leave any populated Docker volumes in place."
  Findings: ""
id_source: "generated"
---
## Summary

Create the web assets volume automatically

Make Docker Compose provision the named volume on first deployment and document how to populate it and start the web stack.

## Scope

Update docker-compose.web.yml and README.md only. Make Compose create the configured assets volume, retain its existing default name and override, and document initialization, asset upload, deployment, and volume retention.

## Plan

Remove the external declaration for the assets volume, document first deployment, and check the workflow with an isolated project on the local Docker engine.

## Verify Steps

1. Resolve the Compose config and check both default and overridden volume names.
2. Run the README bootstrap against an isolated Compose project with no assets volume. Check automatic creation and the empty-volume gate. Upload a non-empty fixture with the README command, start Nginx, and verify HTTP 200 for WASM and 404 for assets.pack.
3. Run git diff --check and inspect final git status.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the two scope files and leave any populated Docker volumes in place.

## Findings
