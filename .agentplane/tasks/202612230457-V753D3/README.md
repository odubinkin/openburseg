---
id: "202612230457-V753D3"
title: "Add a Docker Compose deployment for the web build"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 8
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "FRONTEND_TRAEFIK_DOMAIN=openburseg.test docker compose -f docker-compose.web.yml config"
  - "Run an isolated Compose stack with an empty asset volume, add a non-empty fixture, then verify that Nginx serves the WASM with application/wasm and returns 404 for assets.pack."
  - "git diff --check"
plan_approval:
  state: "approved"
  updated_at: "2026-12-23T04:57:33.831Z"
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
    at: "2026-12-23T04:57:37.649Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-23T04:57:37.649Z"
doc_updated_by: "CODER"
description: "Build the data-free WASM distribution after a read-only named volume contains assets.pack, then serve the result behind Traefik."
sections:
  Summary: "Build and serve a data-free OpenBurseg WebAssembly distribution with Docker Compose."
  Scope: "Add docker-compose.web.yml and its builder Dockerfile. Gate the offline application build on a non-empty assets.pack in a read-only named volume. Serve only the generated distribution using Nginx and the Traefik labels from the reference deployment. Verification uses a disposable local stack and approved image and dependency downloads."
  Plan: |-
    1. Add the toolchain image and one-shot, volume-gated build service.
    2. Publish the data-free distribution to a shared output volume and serve it through Nginx with Traefik routing.
    3. Check Compose configuration and exercise the wait, successful build, and asset exclusion in Docker.
  Verify Steps: |-
    1. Run FRONTEND_TRAEFIK_DOMAIN=openburseg.test docker compose -f docker-compose.web.yml config and inspect the resolved router, network, and volume mounts.
    2. Bring up an isolated stack with an empty asset volume. Check that the builder is waiting and Nginx is stopped. Add a non-empty fixture, then verify successful build, HTTP 200 for the index and WASM, application/wasm MIME type, and HTTP 404 for assets.pack. Remove the disposable test resources.
    3. Run git diff --check and inspect the final git status.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the Compose configuration and builder Dockerfile. Stop the Compose project if deployed and preserve the user-supplied asset volume."
  Findings: ""
id_source: "generated"
---
## Summary

Build and serve a data-free OpenBurseg WebAssembly distribution with Docker Compose.

## Scope

Add docker-compose.web.yml and its builder Dockerfile. Gate the offline application build on a non-empty assets.pack in a read-only named volume. Serve only the generated distribution using Nginx and the Traefik labels from the reference deployment. Verification uses a disposable local stack and approved image and dependency downloads.

## Plan

1. Add the toolchain image and one-shot, volume-gated build service.
2. Publish the data-free distribution to a shared output volume and serve it through Nginx with Traefik routing.
3. Check Compose configuration and exercise the wait, successful build, and asset exclusion in Docker.

## Verify Steps

1. Run FRONTEND_TRAEFIK_DOMAIN=openburseg.test docker compose -f docker-compose.web.yml config and inspect the resolved router, network, and volume mounts.
2. Bring up an isolated stack with an empty asset volume. Check that the builder is waiting and Nginx is stopped. Add a non-empty fixture, then verify successful build, HTTP 200 for the index and WASM, application/wasm MIME type, and HTTP 404 for assets.pack. Remove the disposable test resources.
3. Run git diff --check and inspect the final git status.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the Compose configuration and builder Dockerfile. Stop the Compose project if deployed and preserve the user-supplied asset volume.

## Findings
