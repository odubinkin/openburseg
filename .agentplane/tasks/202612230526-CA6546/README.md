---
id: "202612230526-CA6546"
title: "Version the browser asset pack script"
result_summary: "Fingerprint Docker browser script and WASM filenames"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 19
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
  updated_at: "2026-12-23T05:29:34.887Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-23T05:30:38.248Z"
  updated_by: "CODER"
  note: "Both browser build variants passed. The Docker distribution loads the hosted pack using fingerprinted files, and older picker scripts leave a usable local fallback."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-23T05:30:43.172Z"
  updated_by: "EVALUATOR"
  note: "Desktop and deployment artifacts passed their packaging and Chromium checks."
  evaluated_sha: "448664a29986af3cfb6b34049b650e2945a67347"
  blueprint_digest: "ef1e6492d6c8b56799b2ee3aa7234a9fa7d22494ec6728775b69d3ac75081bb8"
  evidence_refs:
    - ".agentplane/tasks/202612230526-CA6546/README.md"
    - ".agentplane/tasks/202612230526-CA6546/quality/20261223-053043172-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612230526-CA6546/quality/20261223-053043172-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612230526-CA6546/quality/20261223-053043172-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612230526-CA6546/blueprint/resolved-snapshot.json"
    - "Both browser smoke runs, isolated Docker integration, stale-script simulation, Compose config, policy routing, and doctor."
  findings:
    - "Fingerprinted filenames match content, and the older picker can still open local selection with the new HTML."
commit:
  hash: "448664a29986af3cfb6b34049b650e2945a67347"
  message: "🐛 CA6546 code: fingerprint deployed browser scripts and WASM"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: hashed Docker filenames resolve to the same build, the hosted pack starts the browser game, and the previous picker still allows local selection."
events:
  -
    type: "status"
    at: "2026-12-23T05:26:52.793Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-23T05:30:38.248Z"
    author: "CODER"
    state: "ok"
    note: "Both browser build variants passed. The Docker distribution loads the hosted pack using fingerprinted files, and older picker scripts leave a usable local fallback."
  -
    type: "status"
    at: "2026-12-23T05:30:50.638Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: hashed Docker filenames resolve to the same build, the hosted pack starts the browser game, and the previous picker still allows local selection."
doc_version: 3
doc_updated_at: "2026-12-23T05:30:50.639Z"
doc_updated_by: "CODER"
description: "Prevent a cached local-only picker script from being paired with the hosted-pack HTML and keep the input visible as a safe fallback."
sections:
  Summary: |-
    Version the browser asset pack script

    Prevent a cached local-only picker script from being paired with the hosted-pack HTML and keep the input visible as a safe fallback.
  Scope: "Fingerprint the JavaScript and WASM filenames in Docker browser builds. Preserve conventional names in standalone builds and keep local fallback visible with an older picker. Extend browser smoke coverage and leave deployment to the established Git workflow."
  Plan: |-
    1. Derive the deployed picker, audio worklet, loader, and WASM filenames from their contents.
    2. Keep the local input visible until hosted loading starts.
    3. Test package variants and browser startup. Finish with a local Git commit.
  Verify Steps: |-
    1. Build both the standalone and fingerprinted browser distributions. Run the browser smoke check and verify the content-derived filenames and their references.
    2. Using the Compose deployment, verify a valid hosted pack starts the game and an old picker script can still display local selection with the new HTML.
    3. Run Compose config, git diff --check, and inspect final Git status.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-23T05:30:38.248Z — VERIFY — ok

    By: CODER

    Note: Both browser build variants passed. The Docker distribution loads the hosted pack using fingerprinted files, and older picker scripts leave a usable local fallback.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T05:30:37.954Z, excerpt_hash=sha256:c91df62936b136492b66dd4615e49fc8c879b7a08c058221c96f4e1fbb674801

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230526-CA6546/blueprint/resolved-snapshot.json
    - old_digest: ef1e6492d6c8b56799b2ee3aa7234a9fa7d22494ec6728775b69d3ac75081bb8
    - current_digest: ef1e6492d6c8b56799b2ee3aa7234a9fa7d22494ec6728775b69d3ac75081bb8
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612230526-CA6546

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612230526-CA6546
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the packaging, Compose, and browser changes and redeploy through the established Git workflow."
  Findings: |-
    Public diagnosis: the site returned current HTML, but the unversioned picker returned a four-hour Cloudflare cache hit for an older version. A fresh query returned the hosted loader from the origin. Browser inspection confirmed the old script enabled the input without showing its wrapper. The live site was left unchanged at the user’s instruction.

    Commands: python3 tools/build_web.py --output with and without --fingerprint; node tools/smoke_web.cjs for both distributions. Result: pass. Evidence: all four deployed names match their contents, their references resolve, and standalone retains its conventional names and local-only behavior.

    Command: docker compose -p openburseg-web-check-ca6546 -f docker-compose.web.yml -f - up --build -d. Result: pass. Evidence: the stack starts with an empty volume. Chromium starts from a valid hosted pack with the fingerprinted script. An intercepted, pre-hosted picker remained visible and accepted a local pack. Missing, malformed, and oversized hosted packs all fell back to selection. Test resources were removed.

    Commands: git diff --check; node web/saves.test.cjs; FRONTEND_TRAEFIK_DOMAIN=openburseg.test docker compose -f docker-compose.web.yml config -q; ap doctor; node .agentplane/policy/check-routing.mjs. Result: pass.
id_source: "generated"
---
## Summary

Version the browser asset pack script

Prevent a cached local-only picker script from being paired with the hosted-pack HTML and keep the input visible as a safe fallback.

## Scope

Fingerprint the JavaScript and WASM filenames in Docker browser builds. Preserve conventional names in standalone builds and keep local fallback visible with an older picker. Extend browser smoke coverage and leave deployment to the established Git workflow.

## Plan

1. Derive the deployed picker, audio worklet, loader, and WASM filenames from their contents.
2. Keep the local input visible until hosted loading starts.
3. Test package variants and browser startup. Finish with a local Git commit.

## Verify Steps

1. Build both the standalone and fingerprinted browser distributions. Run the browser smoke check and verify the content-derived filenames and their references.
2. Using the Compose deployment, verify a valid hosted pack starts the game and an old picker script can still display local selection with the new HTML.
3. Run Compose config, git diff --check, and inspect final Git status.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-23T05:30:38.248Z — VERIFY — ok

By: CODER

Note: Both browser build variants passed. The Docker distribution loads the hosted pack using fingerprinted files, and older picker scripts leave a usable local fallback.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T05:30:37.954Z, excerpt_hash=sha256:c91df62936b136492b66dd4615e49fc8c879b7a08c058221c96f4e1fbb674801

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230526-CA6546/blueprint/resolved-snapshot.json
- old_digest: ef1e6492d6c8b56799b2ee3aa7234a9fa7d22494ec6728775b69d3ac75081bb8
- current_digest: ef1e6492d6c8b56799b2ee3aa7234a9fa7d22494ec6728775b69d3ac75081bb8
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612230526-CA6546

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612230526-CA6546
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the packaging, Compose, and browser changes and redeploy through the established Git workflow.

## Findings

Public diagnosis: the site returned current HTML, but the unversioned picker returned a four-hour Cloudflare cache hit for an older version. A fresh query returned the hosted loader from the origin. Browser inspection confirmed the old script enabled the input without showing its wrapper. The live site was left unchanged at the user’s instruction.

Commands: python3 tools/build_web.py --output with and without --fingerprint; node tools/smoke_web.cjs for both distributions. Result: pass. Evidence: all four deployed names match their contents, their references resolve, and standalone retains its conventional names and local-only behavior.

Command: docker compose -p openburseg-web-check-ca6546 -f docker-compose.web.yml -f - up --build -d. Result: pass. Evidence: the stack starts with an empty volume. Chromium starts from a valid hosted pack with the fingerprinted script. An intercepted, pre-hosted picker remained visible and accepted a local pack. Missing, malformed, and oversized hosted packs all fell back to selection. Test resources were removed.

Commands: git diff --check; node web/saves.test.cjs; FRONTEND_TRAEFIK_DOMAIN=openburseg.test docker compose -f docker-compose.web.yml config -q; ap doctor; node .agentplane/policy/check-routing.mjs. Result: pass.
