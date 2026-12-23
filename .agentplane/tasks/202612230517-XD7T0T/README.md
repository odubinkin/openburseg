---
id: "202612230517-XD7T0T"
title: "Load the optional hosted asset pack in the browser"
result_summary: "Load the optional hosted asset pack and preserve local fallback"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 11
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
  state: "ok"
  updated_at: "2026-12-23T05:20:45.656Z"
  updated_by: "CODER"
  note: "Verified optional asset volume startup, exact Nginx endpoint, automatic Chromium loading and fallback, and unchanged standalone local-only smoke behavior."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-23T05:20:50.858Z"
  updated_by: "EVALUATOR"
  note: "Automatic hosted pack loading and standalone local selection passed browser verification."
  evaluated_sha: "560eb9674c927a384d793d2a31e908f563cd25f4"
  blueprint_digest: "5878b30ef1293df8ee1e9cef07919661102f9c3a2a7f5b2f7c8c5c90fe983ccc"
  evidence_refs:
    - ".agentplane/tasks/202612230517-XD7T0T/README.md"
    - ".agentplane/tasks/202612230517-XD7T0T/quality/20261223-052050858-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612230517-XD7T0T/quality/20261223-052050858-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612230517-XD7T0T/quality/20261223-052050858-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612230517-XD7T0T/blueprint/resolved-snapshot.json"
    - "Compose integration on an isolated project, Chromium startup matrix, standalone smoke, git diff check, doctor, and routing check."
  findings:
    - "The deployment starts on an empty volume and exposes only assets.pack. Missing, malformed, and oversized responses fall back to local selection."
commit:
  hash: "560eb9674c927a384d793d2a31e908f563cd25f4"
  message: "✨ XD7T0T code: load the optional hosted asset pack"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: the Compose site starts without assets and automatically loads a valid public pack, with local selection available on fallback."
events:
  -
    type: "status"
    at: "2026-12-23T05:18:10.604Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-23T05:20:45.656Z"
    author: "CODER"
    state: "ok"
    note: "Verified optional asset volume startup, exact Nginx endpoint, automatic Chromium loading and fallback, and unchanged standalone local-only smoke behavior."
  -
    type: "status"
    at: "2026-12-23T05:20:58.729Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: the Compose site starts without assets and automatically loads a valid public pack, with local selection available on fallback."
doc_version: 3
doc_updated_at: "2026-12-23T05:20:58.730Z"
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
    ### 2026-12-23T05:20:45.656Z — VERIFY — ok

    By: CODER

    Note: Verified optional asset volume startup, exact Nginx endpoint, automatic Chromium loading and fallback, and unchanged standalone local-only smoke behavior.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T05:20:45.348Z, excerpt_hash=sha256:85b1e6d463055599db4dcbde6c1cd691fdef9373abae8847d68d943f8359b3e2

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230517-XD7T0T/blueprint/resolved-snapshot.json
    - old_digest: 5878b30ef1293df8ee1e9cef07919661102f9c3a2a7f5b2f7c8c5c90fe983ccc
    - current_digest: 5878b30ef1293df8ee1e9cef07919661102f9c3a2a7f5b2f7c8c5c90fe983ccc
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612230517-XD7T0T

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612230517-XD7T0T
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the Compose, browser, and documentation changes. Leave the named volume and its pack intact."
  Findings: |-
    Command: FRONTEND_TRAEFIK_DOMAIN=openburseg.test docker compose -f docker-compose.web.yml config -q. Result: pass. Evidence: Compose resolved, only Nginx mounts the assets volume, and the mount is read-only. Scope: deployment configuration.

    Command: docker compose -p openburseg-web-check-xd7t0t -f docker-compose.web.yml -f - up --build -d. Result: pass. Evidence: a fresh empty volume did not block startup; missing pack and other volume files returned 404; the public valid pack returned HTTP 200 with application/octet-stream. Chromium fell back to the picker for missing, malformed, and oversized packs, accepted a local pack on fallback, and started automatically with a valid server pack. Scope: isolated Compose and browser integration.

    Commands: python3 tools/build_web.py --output with a temporary directory; node tools/smoke_web.cjs with the standalone distribution and an oversized fixture. Result: pass. Evidence: standalone requested no pack, the favicon decoded, and cancel, oversized local file, and malformed local retry passed. Scope: standalone browser contract.

    Commands: git diff --check; node --check web/pack-picker.js; ap doctor; node .agentplane/policy/check-routing.mjs. Result: pass. Scope: diff, JS syntax, and task routing.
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
### 2026-12-23T05:20:45.656Z — VERIFY — ok

By: CODER

Note: Verified optional asset volume startup, exact Nginx endpoint, automatic Chromium loading and fallback, and unchanged standalone local-only smoke behavior.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T05:20:45.348Z, excerpt_hash=sha256:85b1e6d463055599db4dcbde6c1cd691fdef9373abae8847d68d943f8359b3e2

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230517-XD7T0T/blueprint/resolved-snapshot.json
- old_digest: 5878b30ef1293df8ee1e9cef07919661102f9c3a2a7f5b2f7c8c5c90fe983ccc
- current_digest: 5878b30ef1293df8ee1e9cef07919661102f9c3a2a7f5b2f7c8c5c90fe983ccc
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612230517-XD7T0T

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612230517-XD7T0T
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the Compose, browser, and documentation changes. Leave the named volume and its pack intact.

## Findings

Command: FRONTEND_TRAEFIK_DOMAIN=openburseg.test docker compose -f docker-compose.web.yml config -q. Result: pass. Evidence: Compose resolved, only Nginx mounts the assets volume, and the mount is read-only. Scope: deployment configuration.

Command: docker compose -p openburseg-web-check-xd7t0t -f docker-compose.web.yml -f - up --build -d. Result: pass. Evidence: a fresh empty volume did not block startup; missing pack and other volume files returned 404; the public valid pack returned HTTP 200 with application/octet-stream. Chromium fell back to the picker for missing, malformed, and oversized packs, accepted a local pack on fallback, and started automatically with a valid server pack. Scope: isolated Compose and browser integration.

Commands: python3 tools/build_web.py --output with a temporary directory; node tools/smoke_web.cjs with the standalone distribution and an oversized fixture. Result: pass. Evidence: standalone requested no pack, the favicon decoded, and cancel, oversized local file, and malformed local retry passed. Scope: standalone browser contract.

Commands: git diff --check; node --check web/pack-picker.js; ap doctor; node .agentplane/policy/check-routing.mjs. Result: pass. Scope: diff, JS syntax, and task routing.
