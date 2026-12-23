---
id: "202612230517-XD7T0T"
title: "Load the optional hosted asset pack in the browser"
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
  - "Check Compose configuration and run an isolated deployment starting with an empty assets volume."
  - "Exercise browser startup with missing, malformed, oversized, and valid server packs and verify the existing local-file workflow."
  - "Run git diff --check and inspect the final working tree."
plan_approval:
  state: "approved"
  updated_at: "2026-12-23T05:18:03.732Z"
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
    at: "2026-12-23T05:18:10.604Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-23T05:18:10.604Z"
doc_updated_by: "CODER"
description: "Start the Compose web stack without assets, serve the optional public pack from its volume, and use local selection whenever a hosted pack cannot be loaded."
sections:
  Summary: |-
    Load the optional hosted asset pack in the browser

    Start the Compose web stack without assets, serve the optional public pack from its volume, and use local selection whenever a hosted pack cannot be loaded.
  Scope: "Update docker-compose.web.yml, web/index.html, web/pack-picker.js, README.md, and the browser smoke coverage as needed. Make the named volume optional for building. Serve only the named pack from its read-only Nginx mount. Enable same-origin automatic loading for the Docker distribution and preserve local-only behavior for standalone builds."
  Plan: |-
    1. Move the assets volume from the builder to Nginx and publish its optional pack through an exact URL.
    2. Enable bounded automatic loading in Docker with local selection as fallback.
    3. Document deployment and exercise Compose and browser startup in both modes.
  Verify Steps: |-
    1. Verify Compose configuration and deploy an isolated stack started with a new empty asset volume. Verify HTTP 404 for a missing pack, then HTTP 200 for assets.pack and 404 for other files in that volume.
    2. Exercise real browser startup for missing, malformed, oversized, and valid hosted packs. Verify the existing standalone local-file flow with the browser smoke test.
    3. Run git diff --check and inspect final git status.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the Compose, browser, and documentation changes. Leave the named volume and its pack intact."
  Findings: ""
id_source: "generated"
---
## Summary

Load the optional hosted asset pack in the browser

Start the Compose web stack without assets, serve the optional public pack from its volume, and use local selection whenever a hosted pack cannot be loaded.

## Scope

Update docker-compose.web.yml, web/index.html, web/pack-picker.js, README.md, and the browser smoke coverage as needed. Make the named volume optional for building. Serve only the named pack from its read-only Nginx mount. Enable same-origin automatic loading for the Docker distribution and preserve local-only behavior for standalone builds.

## Plan

1. Move the assets volume from the builder to Nginx and publish its optional pack through an exact URL.
2. Enable bounded automatic loading in Docker with local selection as fallback.
3. Document deployment and exercise Compose and browser startup in both modes.

## Verify Steps

1. Verify Compose configuration and deploy an isolated stack started with a new empty asset volume. Verify HTTP 404 for a missing pack, then HTTP 200 for assets.pack and 404 for other files in that volume.
2. Exercise real browser startup for missing, malformed, oversized, and valid hosted packs. Verify the existing standalone local-file flow with the browser smoke test.
3. Run git diff --check and inspect final git status.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the Compose, browser, and documentation changes. Leave the named volume and its pack intact.

## Findings
