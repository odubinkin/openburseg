---
id: "202612230526-CA6546"
title: "Version the browser asset pack script"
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
  - "Build the browser distribution and run the standalone browser smoke check, including the content-versioned picker URL."
  - "Validate Compose configuration and inspect the final diff and git status."
  - "Verify in Chromium that the previous script still shows the local picker with current HTML and the current hosted script opens the game."
plan_approval:
  state: "approved"
  updated_at: "2026-12-23T05:26:47.413Z"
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
    at: "2026-12-23T05:26:52.793Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-23T05:26:52.793Z"
doc_updated_by: "CODER"
description: "Prevent a cached local-only picker script from being paired with the hosted-pack HTML and keep the input visible as a safe fallback."
sections:
  Summary: |-
    Version the browser asset pack script

    Prevent a cached local-only picker script from being paired with the hosted-pack HTML and keep the input visible as a safe fallback.
  Scope: "Version the picker script in packaged browser HTML, preserve fallback visibility when an older script runs, configure HTML cache revalidation in Nginx, and extend the browser smoke check. Apply the equivalent URL update to the active deployment as explicitly approved."
  Plan: |-
    1. Derive the picker URL version from its contents.
    2. Keep the local input visible until the current script explicitly hides it for hosted loading.
    3. Revalidate entry HTML, test browser startup and fallback, and verify the targeted live update.
  Verify Steps: |-
    1. Build the web distribution and run the existing browser smoke test, checking the exact content-derived script URL.
    2. Verify that old JavaScript still allows local selection with new HTML, and new JavaScript loads a valid hosted pack. Verify the public site after the authorized live HTML update.
    3. Run Compose config, git diff --check, and inspect final git status.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the code changes. The targeted live index change can be replaced by the next Dokploy deployment."
  Findings: ""
id_source: "generated"
---
## Summary

Version the browser asset pack script

Prevent a cached local-only picker script from being paired with the hosted-pack HTML and keep the input visible as a safe fallback.

## Scope

Version the picker script in packaged browser HTML, preserve fallback visibility when an older script runs, configure HTML cache revalidation in Nginx, and extend the browser smoke check. Apply the equivalent URL update to the active deployment as explicitly approved.

## Plan

1. Derive the picker URL version from its contents.
2. Keep the local input visible until the current script explicitly hides it for hosted loading.
3. Revalidate entry HTML, test browser startup and fallback, and verify the targeted live update.

## Verify Steps

1. Build the web distribution and run the existing browser smoke test, checking the exact content-derived script URL.
2. Verify that old JavaScript still allows local selection with new HTML, and new JavaScript loads a valid hosted pack. Verify the public site after the authorized live HTML update.
3. Run Compose config, git diff --check, and inspect final git status.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the code changes. The targeted live index change can be replaced by the next Dokploy deployment.

## Findings
