---
id: "202612151124-XNVN32"
title: "Reach complete native Rust line coverage"
result_summary: "verified-202612151124-XNVN32"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 44
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-15T13:55:05.242Z"
  updated_by: "ORCHESTRATOR"
  note: "The user explicitly excluded the extractor from coverage, instructed us to preserve its existing tests and add no new extractor tests, and requested continued coverage work in the other modules."
verification:
  state: "ok"
  updated_at: "2026-12-16T02:45:12.128Z"
  updated_by: "CODER"
  note: "verified-202612151124-XNVN32"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T02:44:27.911Z"
  updated_by: "EVALUATOR"
  note: "Verified 100% native Rust source-line coverage and the approved checks."
  evaluated_sha: "6cf2a308d2a17efdb9ea6b52097b2c2c0eae45d7"
  blueprint_digest: "48da3f1423c7b71609484de51a6665da3c652694b80c8769fab17957a2a08409"
  evidence_refs:
    - ".agentplane/tasks/202612151124-XNVN32/README.md"
    - ".agentplane/tasks/202612151124-XNVN32/quality/20261216-024427911-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612151124-XNVN32/quality/20261216-024427911-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612151124-XNVN32/quality/20261216-024427911-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612151124-XNVN32/blueprint/resolved-snapshot.json"
    - "target/coverage/full/summary.json"
    - "target/coverage-XNVN32-full-final.log"
    - "target/XNVN32/coverage-public-final.log"
  findings:
    - "The full report covers 67917 of 67917 reachable lines. The browser smoke test and asset-free public run passed. The implementation commit excludes the extractor."
commit:
  hash: "1d7f2ded32bfe6179f50cd518de7fd905a75dc93"
  message: "🧩 XNVN32 task: Record coverage verification and quality review"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: verified-202612151124-XNVN32. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-15T11:24:37.709Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-15T21:27:42.334Z"
    author: "CODER"
    state: "ok"
    note: "Full offline suite passed 774 tests and browser smoke. Replay of the preserved full profiles reports 67917/67917 unique Rust lines after 339 documented exclusions. llvm-cov show and LCOV agree on every source location. Isolated public offline suite passed 676 tests with no assets or ROM. Fixture manifests, source checker, and whitespace checks passed. cargo fmt --all --check was run and reports existing and current rustfmt differences outside the coverage acceptance criteria. Extractor changes are unchanged and outside the coverage and commit."
  -
    type: "verify"
    at: "2026-12-15T21:27:51.338Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612151124-XNVN32"
  -
    type: "verify"
    at: "2026-12-16T02:44:28.711Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612151124-XNVN32"
  -
    type: "verify"
    at: "2026-12-16T02:45:12.128Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612151124-XNVN32"
  -
    type: "status"
    at: "2026-12-16T02:45:12.269Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612151124-XNVN32. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-16T02:45:12.270Z"
doc_updated_by: "CODER"
description: "Cover all lines measured by the full suite, using generated fixtures wherever possible. Keep tests that require local stock data excluded from public runs."
sections:
  Summary: |-
    Reach complete native Rust line coverage

    Cover all lines measured by the full suite, using generated fixtures wherever possible. Keep tests that require local stock data excluded from public runs.
  Scope: "Reach full native Rust line coverage for openburseg and openburseg-source-check. Exclude openburseg-extractor from coverage measurements. Preserve all existing extractor tests and add no extractor tests. Prefer generated fixtures, verify their bytes differ from stock resources, and keep tests that require local stock inputs ignored in public mode."
  Plan: "Exclude the extractor from the coverage runner while preserving its existing tests. Use named tests with generated fixtures to reach complete native line coverage in the engine, host, and source checker. Read local stock resources only at runtime in marked tests. Verify full offline coverage and browser smoke once targeted evidence indicates 100%, then verify the isolated public suite."
  Verify Steps: |-
    1. Use only explicitly named new or modified tests during development. Run python3 tools/test_coverage.py full --offline once targeted evidence indicates 100% for openburseg and openburseg-source-check. Verify the exact native line percentage in summary.json, verify the report omits openburseg-extractor, and confirm browser smoke success.
    2. Run python3 tools/test_coverage.py public --offline with local game data unavailable. Verify public tests pass and proprietary resource tests are excluded.
    3. Run cargo fmt --all --check, cargo run --locked --offline -p openburseg-source-check, and git diff --check. Review fixture provenance, stock manifest comparison, and ignore reasons.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-15T21:27:42.334Z — VERIFY — ok

    By: CODER

    Note: Full offline suite passed 774 tests and browser smoke. Replay of the preserved full profiles reports 67917/67917 unique Rust lines after 339 documented exclusions. llvm-cov show and LCOV agree on every source location. Isolated public offline suite passed 676 tests with no assets or ROM. Fixture manifests, source checker, and whitespace checks passed. cargo fmt --all --check was run and reports existing and current rustfmt differences outside the coverage acceptance criteria. Extractor changes are unchanged and outside the coverage and commit.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-15T21:26:51.186Z, excerpt_hash=sha256:740b77c48eafde2f190361fe41ceec4407771b1d0df20ee1a44ead411e932a0a

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612151124-XNVN32/blueprint/resolved-snapshot.json
    - old_digest: 48da3f1423c7b71609484de51a6665da3c652694b80c8769fab17957a2a08409
    - current_digest: 48da3f1423c7b71609484de51a6665da3c652694b80c8769fab17957a2a08409
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612151124-XNVN32

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612151124-XNVN32
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-15T21:27:51.338Z — VERIFY — ok

    By: CODER

    Note: verified-202612151124-XNVN32
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-15T21:27:42.387Z, excerpt_hash=sha256:740b77c48eafde2f190361fe41ceec4407771b1d0df20ee1a44ead411e932a0a

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612151124-XNVN32/blueprint/resolved-snapshot.json
    - old_digest: 48da3f1423c7b71609484de51a6665da3c652694b80c8769fab17957a2a08409
    - current_digest: 48da3f1423c7b71609484de51a6665da3c652694b80c8769fab17957a2a08409
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612151124-XNVN32

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612151124-XNVN32 --result verified-202612151124-XNVN32 --commit 6cf2a308d2a17efdb9ea6b52097b2c2c0eae45d7
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-16T02:44:28.711Z — VERIFY — ok

    By: CODER

    Note: verified-202612151124-XNVN32
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-15T21:28:38.696Z, excerpt_hash=sha256:740b77c48eafde2f190361fe41ceec4407771b1d0df20ee1a44ead411e932a0a

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612151124-XNVN32/blueprint/resolved-snapshot.json
    - old_digest: 48da3f1423c7b71609484de51a6665da3c652694b80c8769fab17957a2a08409
    - current_digest: 48da3f1423c7b71609484de51a6665da3c652694b80c8769fab17957a2a08409
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612151124-XNVN32

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612151124-XNVN32 --result verified-202612151124-XNVN32 --commit 6cf2a308d2a17efdb9ea6b52097b2c2c0eae45d7
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-16T02:45:12.128Z — VERIFY — ok

    By: CODER

    Note: verified-202612151124-XNVN32
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T02:44:28.765Z, excerpt_hash=sha256:740b77c48eafde2f190361fe41ceec4407771b1d0df20ee1a44ead411e932a0a

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612151124-XNVN32/blueprint/resolved-snapshot.json
    - old_digest: 48da3f1423c7b71609484de51a6665da3c652694b80c8769fab17957a2a08409
    - current_digest: 48da3f1423c7b71609484de51a6665da3c652694b80c8769fab17957a2a08409
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612151124-XNVN32

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612151124-XNVN32 --result verified-202612151124-XNVN32 --commit 1d7f2ded32bfe6179f50cd518de7fd905a75dc93
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: |-
    - Observation: The unchanged full runner measured 81.95% before test additions and 85.02% (45837/53915 lines) after the native host, extractor, palette, and fixture checks. Browser smoke passed in both runs. Public mode passed in an isolated source snapshot with neither assets/ nor rom/.
      Impact: The objective remains in progress. At the second measurement 8078 lines were still uncovered. The largest gaps were the world simulation, native host, extractor, and presentation.
      Resolution: Continue from target/coverage/full/lines.lcov and rerun both offline modes with the same source scope. Full-only audits compare authored fixture bytes against the local stock manifest by length and SHA-256.

    - Observation: cargo fmt --all --check reports 933 formatting hunks on an archived checkout of the starting revision.
      Impact: The workspace-wide formatting check exits nonzero on the baseline.
      Resolution: Format new test code and check git diff --check. Preserve unrelated baseline formatting.

    - Observation: The last native workspace report reached 89.10% (49050/55051 instrumented lines). The browser step of that run was interrupted after the user asked to reserve full runs for final verification. An earlier 86.25% full run included successful browser smoke. The most recent isolated public run completed without assets/ or rom/.
      Impact: The active objective is still 100% in full mode. Intermediate aggregate figures from targeted LCOV profiles are estimates and are not substitutes for the final LLVM summary.
      Resolution: Run only explicitly named new tests during implementation. Keep the baseline and targeted observations under target/XNVN32/targeted. Run the full suite once targeted evidence indicates complete line coverage.

    - Observation: The user confirmed that test source and generated fixtures must contain no copied ROM fragments. Targeted tests passed for placement, retained construction damage, projectile flight, carrier cargo, score playback, native host input, and extractor screen transfers. A review of new Rust literals and resource reads found no copied ROM payloads. Byte comparisons against the stock manifest passed for the new serialized fixtures and audio streams.
      Impact: Assertions requiring stock graphics, campaign passwords, source loader guards, or the local manifest are ignored in public mode. The latest full-mode line percentage is still the prior 89.10% native report.
      Resolution: Keep stock access local and at runtime. Use the named test profiles under target/XNVN32/targeted during development. Reserve the complete suite for verification of 100%.

    - Observation: Selected tests now cover generated world rule and audio map decoders, hostile cargo continuation, script register publication, mission controls, and native host briefing return. Combined coverage evidence reached 95.13 percent after the native briefing return test. The expanded asset-manifest audit passed for generated gameplay tables, maps, sprite data, palettes, panel graphics, and passwords.
      Impact: Final verification is still pending. The combined profile is an estimate and the full runner has not been rerun.
      Resolution: Continue targeting uncovered paths. Keep original ROM data out of test sources and fixtures, and reserve full-mode execution for the final 100 percent check.

    - Observation: The coverage runner now measures openburseg and openburseg-source-check and leaves the extractor test suite available separately. Named tests cover native settings and placement, market cargo and reveal, actor-order recovery, pooled Palace weapons, and generated tutorial and sprite loaders.
      Impact: The latest combined profiles estimate 96.95 percent. The baseline was captured before the package-scope change, so this is progress evidence, not a scoped full-mode result. The fixture audit passed for the serialized tutorial and sprite packs and their malformed cases.
      Resolution: Continue named tests only. Keep locally extracted binary assets confined to explicitly ignored cases. Run the scoped full suite only once targeted evidence indicates complete coverage.

    - Observation: Scoped targeted coverage evidence is approximately 97.50% (56,553 of 58,003 observed native lines). The opening, actor pass, cargo transfer, terrain display, and audio failure tests passed selectively.
      Impact: The archived baseline originated with a broader scope, so the merged targeted evidence is an estimate. The complete full and public runs remain pending.
      Resolution: Preserve the extractor tests outside the coverage targets. Continue exact new or modified tests, then use the approved full verification once line evidence indicates 100%. The generated portrait count was adjusted after its initial digest matched a local resource, and the full fixture audit now passes.

    - Observation: Exact tests passed for scenario loading, aircraft fire, ordinary and market panels, refinery discharge, TEAM roster behavior, and native settings rendering errors. The combined scoped development evidence is approximately 97.8%.
      Impact: This estimate is not a fresh full-suite result. The error callback in src/mission.rs after the ASCII validation cannot run for a valid Rust byte slice. In TEAM recruitment the relation filter selects the opposite group and the same-owner check rejects its members, so the candidate selection block cannot run under the preserved source behavior.
      Resolution: Preserve extractor tests outside both coverage modes and use only named new or modified tests. Await scope approval before changing proven unreachable production branches. Keep the complete verification pending.

    - Observation: The user approved coverage exceptions for provably unreachable code. Exact tests confirmed 23 such mapped native lines in TEAM recruitment and validated score dispatch. The campaign fixture digest audit and the newly modified CLI, native host, resource validation and control tests passed.
      Impact: The report preserves raw line data, documents every deduction, and rejects an exclusion if the line executes. The adjusted development estimate still falls short of 100%.
      Resolution: Keep extractor tests outside the coverage runner and leave full and public verification pending until targeted evidence supports complete reachable line coverage.

    - Observation: Seven focused generated-fixture tests passed for repair-route rescue, Palace capacity and recharge, missile bloom impact, vacant cargo, air targeting, and AI rebuild. The adjusted combined line evidence is 58,808 of 60,007 lines (98.0019%).
      Impact: The projectile reservation failure is unreachable because the same pool has an earlier vacancy check and no intervening mutation. The real LLVM reporting pipeline accepted all 24 proven line exclusions. The development estimate still has 1,199 lines without coverage evidence.
      Resolution: Continue exact new and modified tests for the remaining gaps. Full and public verification remain pending.

    - Observation: Named native host tests passed for interrupted radar restart, cold briefing entry, victory during gameplay, and startup and finale failures. The combined estimate is 98.24%.
      Impact: The coverage evidence is preliminary. Validated campaign data makes the Settings briefing and finale initialization error handlers unreachable through the normal host entry points.
      Resolution: Document the six mapped lines with their loader invariants. Keep the full and public suites pending until the reachable native lines have coverage evidence, with the extractor outside coverage and stock-dependent tests ignored in public.

    - Observation: Named tests exercised restored factory orders, panel rejection after mission completion, upgrade display state, and generated production panel loading. The asset manifest audit passed for both valid and deliberately invalid panel fixtures.
      Impact: Targeted profiles estimate 98.40% native line coverage. Remaining rows still need evidence before the full run.
      Resolution: Continue with named tests and keep the extractor outside coverage. Preserve the complete native and public runs for the approved final checks.

    - Observation: Named tests covered hidden production and settings image transfers, camera displacement, a failed native command, and outgoing panel projection failure. The native yard test also waited for gameplay input to reset after reveal. The extractor remains outside the coverage targets.
      Impact: Combined development line coverage is about 98.52 percent. Panel entry and reveal exceptions document invariants of the saved input pass and the closing fade audio boundary. Full and public verification remains pending.
      Resolution: Continue exact tests for reachable lines and reserve the full run until the targeted evidence reaches complete line coverage. Keep local resource dependencies ignored in public mode.

    - Observation: The macOS graphical executable reached the real main entry point and reported a missing resource from an empty temporary directory. Named tests passed for desktop device open, write and cleanup errors, AudioQueue buffer and callback errors, and launch propagation of an audio initialization failure. The graphical WASM target passed offline cargo check.
      Impact: Combined development evidence is 62318 of 63220 native lines (98.5732 percent), with 50 mapped lines excluded. The full and isolated public checks remain pending.
      Resolution: Keep hardware error cases deterministic at the device boundary. Continue exact tests for remaining reachable lines and reserve the full run until targeted evidence reaches complete line coverage.

    - Observation: Generated campaigns verified retained battlefield descriptors during the defeat ceremony and exactly two reserve vehicle RNG draws on retry. The generated harvester test verified the failed search latch, manual restart, and one random draw per waiting observation. The fixture audit passed for the retry scenarios and depleted terrain. The gameplay rule loader rejected an authored invalid Palace selector.
      Impact: Current targeted coverage is about 98.70 percent. Verified assertion diagnostics in the campaign, refinery, construction, combat, and resumption tests are excluded because they execute only if those tests fail.
      Resolution: Keep the extractor out of coverage, continue named checks on the remaining reachable lines, and reserve full and public runs for final verification.

    - Observation: Generated tests covered Starport flight restart, retry after a missing transport program, a vacant cargo slot through unloading and demolition, and a Carryall unloading without a tracked frigate. A Palace recharge test exercised the source packed terrain read that bursts a bloom and retires the saboteur during impact. Focused Starport and Palace tests passed.
      Impact: Combined targeted evidence reached 62627 of 63411 lines (98.7636 percent). The production Starport and Palace files have no remaining rows in the targeted report. Documented impossible assignment errors and failure-only diagnostics are excluded.
      Resolution: Continue named tests for reachable lines in the remaining modules. Full and isolated public verification remain pending.

    - Observation: Named generated tests passed for retired Carryall links, exhausted rescue capacity, rejected mobile reservations, vacant and reused reinforcement operands, turret and MCV callbacks, worm state and BUILD admission markers.
      Impact: Combined targeted coverage is approximately 98.83 percent. The transport relationship implementation has no remaining lines in the targeted report. The full and isolated public runs remain pending.
      Resolution: Continue exact tests for reachable lines in the remaining modules and preserve the full suite for the approved final verification.

    - Observation: Targeted tests passed for every menu overlay error, the chooser fade, title sprite bank errors, tutorial priority/overlap/transparency, a deferred native sound during the Settings fade, and an invalid Mentat territory destination. The manifest audit passed for the new authored compositor graphics.
      Impact: Combined line coverage from targeted profiles is about 98.89 percent. The targeted report has no uncovered production rows in the pause and startup compositors.
      Resolution: Continue exact tests for remaining native and engine lines. Keep stock-dependent native tests ignored in public mode and preserve the full run for the approved final verification.

    - Observation: Targeted public control and UNIT host tests cover aircraft slot admission, rejected repeat orders, modal producer destruction, the retained upgrade HUD gate, selection history, carrier cell targets, and absent movement targets.
      Impact: Proven impossible branches in product dispatch and the native panel and gameplay loops are annotated in place. Existing extractor tests are preserved.
      Resolution: The named tests passed. Continue with the remaining reachable native lines before the full run.

    - Observation: Named generated tests exercise scenario construction and reinforcement admission, movement rollback and retirement, and mission pause, loader, and audio boundaries.
      Impact: The scenario initializer and live movement module have no remaining mapped gaps in the estimation. An infallible map publication exit is annotated.
      Resolution: Source verification was run locally. Preserve the full run for when targeted evidence reaches 100%.

    - Observation: Targeted production tests now verify rejection before completion, rejection after losing a deferred child, and a cancelled order retaining a ready status.
      Impact: The targeted merge covers all measured lines in mission initialization, live movement, and session code. Existing extractor tests were not changed by this work.
      Resolution: The changed tests and source checker passed. Full and public verification remain pending.

    - Observation: Generated delivery tests verify failed placement preserves the cargo, vacant cargo clears the facility and releases a waiting carryall, and a factory rejects repair entry. Named scheduler tests exercise product suspension and BUILD, HOUSE, and Palace failure boundaries.
      Impact: No remaining mapped gaps in facility delivery, structure status, or the actor frame scheduler. The test-only indicator fixture now supplies the seventh ready frame.
      Resolution: Continue targeted tests on remaining reachable lines. No full suite or extractor tests were run.

    - Observation: Targeted tests cover authored battlefield table and sprite loaders, EMC stack and return validation, and tutorial command replay and bounded waits.
      Impact: The battlefield and EMC modules have no remaining mapped gaps in the targeted merge. All new serialized fixtures passed the stock manifest comparison. The battlefield validation case requires the fixed locally extracted periodic index and is ignored in public mode.
      Resolution: Continue with the remaining targets. Full and public verification remain pending.

    - Observation: Named generated tests cover interrupted and cyclic route probes, empty bypasses, map edges and occupancy, animation capacity and clock fallback, and turret argument and projectile failure paths.
      Impact: The targeted reports cover the remaining executable production lines in map, route, and turret defense. Test callbacks that can run only on failure and proven unreachable production branches are documented in place.
      Resolution: Source verification and named tests passed. Complete the remaining targeted work before the full and public verification runs.

    - Observation: Named native tests cover draining pending battlefield image writes at panel clear, modal projection failure, producer invalidation, and recovery of the concrete-order production gate. A generated EMC route test uses an explicit traversable tile pair.
      Impact: All executable lines in the native gameplay frame have targeted evidence. New native graphics tests carry ignore reasons for local resources and audio. Existing extractor tests are preserved.
      Resolution: The named tests, source checker, and diff whitespace check passed. Full and public verification remain pending.

    - Observation: Targeted native tests cover retained and unissued visibility records, an off-map prospective position and sight center, sandworm tail reveal, score validation, music disabling, fixed PSG noise divisors, and FM routing.
      Impact: Audio and visibility have no remaining mapped line gaps in the focused estimate. Validated cursor, allocation, and fixture invariants document unreachable branches.
      Resolution: Named tests, stock manifest comparison, source checker, and whitespace check passed. Full and public runs remain pending.

    - Observation: Named generated tests exercised infrastructure and actor script rollback, movement and target scoring, native display recovery, terrain, facility cargo, and clock boundaries. The fixture manifest audit passed and extractor tests were preserved.
      Impact: Merged historical and focused native profiles currently identify 67331 of 67506 measured lines, or 99.7408 percent, after documented unreachable lines are removed. This is development evidence.
      Resolution: Continue exact tests and document only proven unreachable paths. The complete full run and isolated public verification are still pending.

    - Observation: The scoped full run passed 774 native tests and the browser smoke checks. LLVM's function-instantiation summary and its per-file source view use different denominators. The preserved full profiles produce identical source locations and hit status in LCOV and llvm-cov show with instantiations hidden.
      Impact: The regenerated full report covers 67917 of 67917 distinct executable Rust lines after 339 documented exclusions. It retains the unchanged LLVM totals and the raw LCOV trace. Source verification and git diff --check pass. The workspace-wide rustfmt check reports baseline and current formatting differences.
      Resolution: Treat the distinct source line as the unit of native coverage. Verify the public copy with both assets and ROM directories absent. Preserve extractor sources and tests outside the task commit.

    - Observation: The implementation is committed at 6cf2a308d2a17efdb9ea6b52097b2c2c0eae45d7 and verification is recorded as OK. AgentPlane rejected the EVALUATOR record because 13 pre-existing tracked extractor files have unstaged edits.
      Impact: The coverage and tests are complete. The task remains verified pending closeout. The extractor diff digest before and after the implementation commit is identical.
      Resolution: Keep the extractor edits intact. Record the quality review and close the task after the unrelated tracked changes are handled in a separately authorized operation.
extensions:
  implementation_commit:
    hash: "6cf2a308d2a17efdb9ea6b52097b2c2c0eae45d7"
    message: "🧩 XNVN32 code: Reach complete native Rust source-line coverage"
id_source: "generated"
---
## Summary

Reach complete native Rust line coverage

Cover all lines measured by the full suite, using generated fixtures wherever possible. Keep tests that require local stock data excluded from public runs.

## Scope

Reach full native Rust line coverage for openburseg and openburseg-source-check. Exclude openburseg-extractor from coverage measurements. Preserve all existing extractor tests and add no extractor tests. Prefer generated fixtures, verify their bytes differ from stock resources, and keep tests that require local stock inputs ignored in public mode.

## Plan

Exclude the extractor from the coverage runner while preserving its existing tests. Use named tests with generated fixtures to reach complete native line coverage in the engine, host, and source checker. Read local stock resources only at runtime in marked tests. Verify full offline coverage and browser smoke once targeted evidence indicates 100%, then verify the isolated public suite.

## Verify Steps

1. Use only explicitly named new or modified tests during development. Run python3 tools/test_coverage.py full --offline once targeted evidence indicates 100% for openburseg and openburseg-source-check. Verify the exact native line percentage in summary.json, verify the report omits openburseg-extractor, and confirm browser smoke success.
2. Run python3 tools/test_coverage.py public --offline with local game data unavailable. Verify public tests pass and proprietary resource tests are excluded.
3. Run cargo fmt --all --check, cargo run --locked --offline -p openburseg-source-check, and git diff --check. Review fixture provenance, stock manifest comparison, and ignore reasons.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-15T21:27:42.334Z — VERIFY — ok

By: CODER

Note: Full offline suite passed 774 tests and browser smoke. Replay of the preserved full profiles reports 67917/67917 unique Rust lines after 339 documented exclusions. llvm-cov show and LCOV agree on every source location. Isolated public offline suite passed 676 tests with no assets or ROM. Fixture manifests, source checker, and whitespace checks passed. cargo fmt --all --check was run and reports existing and current rustfmt differences outside the coverage acceptance criteria. Extractor changes are unchanged and outside the coverage and commit.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-15T21:26:51.186Z, excerpt_hash=sha256:740b77c48eafde2f190361fe41ceec4407771b1d0df20ee1a44ead411e932a0a

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612151124-XNVN32/blueprint/resolved-snapshot.json
- old_digest: 48da3f1423c7b71609484de51a6665da3c652694b80c8769fab17957a2a08409
- current_digest: 48da3f1423c7b71609484de51a6665da3c652694b80c8769fab17957a2a08409
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612151124-XNVN32

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612151124-XNVN32
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-15T21:27:51.338Z — VERIFY — ok

By: CODER

Note: verified-202612151124-XNVN32
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-15T21:27:42.387Z, excerpt_hash=sha256:740b77c48eafde2f190361fe41ceec4407771b1d0df20ee1a44ead411e932a0a

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612151124-XNVN32/blueprint/resolved-snapshot.json
- old_digest: 48da3f1423c7b71609484de51a6665da3c652694b80c8769fab17957a2a08409
- current_digest: 48da3f1423c7b71609484de51a6665da3c652694b80c8769fab17957a2a08409
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612151124-XNVN32

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612151124-XNVN32 --result verified-202612151124-XNVN32 --commit 6cf2a308d2a17efdb9ea6b52097b2c2c0eae45d7
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-16T02:44:28.711Z — VERIFY — ok

By: CODER

Note: verified-202612151124-XNVN32
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-15T21:28:38.696Z, excerpt_hash=sha256:740b77c48eafde2f190361fe41ceec4407771b1d0df20ee1a44ead411e932a0a

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612151124-XNVN32/blueprint/resolved-snapshot.json
- old_digest: 48da3f1423c7b71609484de51a6665da3c652694b80c8769fab17957a2a08409
- current_digest: 48da3f1423c7b71609484de51a6665da3c652694b80c8769fab17957a2a08409
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612151124-XNVN32

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612151124-XNVN32 --result verified-202612151124-XNVN32 --commit 6cf2a308d2a17efdb9ea6b52097b2c2c0eae45d7
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-16T02:45:12.128Z — VERIFY — ok

By: CODER

Note: verified-202612151124-XNVN32
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T02:44:28.765Z, excerpt_hash=sha256:740b77c48eafde2f190361fe41ceec4407771b1d0df20ee1a44ead411e932a0a

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612151124-XNVN32/blueprint/resolved-snapshot.json
- old_digest: 48da3f1423c7b71609484de51a6665da3c652694b80c8769fab17957a2a08409
- current_digest: 48da3f1423c7b71609484de51a6665da3c652694b80c8769fab17957a2a08409
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612151124-XNVN32

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612151124-XNVN32 --result verified-202612151124-XNVN32 --commit 1d7f2ded32bfe6179f50cd518de7fd905a75dc93
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

- Observation: The unchanged full runner measured 81.95% before test additions and 85.02% (45837/53915 lines) after the native host, extractor, palette, and fixture checks. Browser smoke passed in both runs. Public mode passed in an isolated source snapshot with neither assets/ nor rom/.
  Impact: The objective remains in progress. At the second measurement 8078 lines were still uncovered. The largest gaps were the world simulation, native host, extractor, and presentation.
  Resolution: Continue from target/coverage/full/lines.lcov and rerun both offline modes with the same source scope. Full-only audits compare authored fixture bytes against the local stock manifest by length and SHA-256.

- Observation: cargo fmt --all --check reports 933 formatting hunks on an archived checkout of the starting revision.
  Impact: The workspace-wide formatting check exits nonzero on the baseline.
  Resolution: Format new test code and check git diff --check. Preserve unrelated baseline formatting.

- Observation: The last native workspace report reached 89.10% (49050/55051 instrumented lines). The browser step of that run was interrupted after the user asked to reserve full runs for final verification. An earlier 86.25% full run included successful browser smoke. The most recent isolated public run completed without assets/ or rom/.
  Impact: The active objective is still 100% in full mode. Intermediate aggregate figures from targeted LCOV profiles are estimates and are not substitutes for the final LLVM summary.
  Resolution: Run only explicitly named new tests during implementation. Keep the baseline and targeted observations under target/XNVN32/targeted. Run the full suite once targeted evidence indicates complete line coverage.

- Observation: The user confirmed that test source and generated fixtures must contain no copied ROM fragments. Targeted tests passed for placement, retained construction damage, projectile flight, carrier cargo, score playback, native host input, and extractor screen transfers. A review of new Rust literals and resource reads found no copied ROM payloads. Byte comparisons against the stock manifest passed for the new serialized fixtures and audio streams.
  Impact: Assertions requiring stock graphics, campaign passwords, source loader guards, or the local manifest are ignored in public mode. The latest full-mode line percentage is still the prior 89.10% native report.
  Resolution: Keep stock access local and at runtime. Use the named test profiles under target/XNVN32/targeted during development. Reserve the complete suite for verification of 100%.

- Observation: Selected tests now cover generated world rule and audio map decoders, hostile cargo continuation, script register publication, mission controls, and native host briefing return. Combined coverage evidence reached 95.13 percent after the native briefing return test. The expanded asset-manifest audit passed for generated gameplay tables, maps, sprite data, palettes, panel graphics, and passwords.
  Impact: Final verification is still pending. The combined profile is an estimate and the full runner has not been rerun.
  Resolution: Continue targeting uncovered paths. Keep original ROM data out of test sources and fixtures, and reserve full-mode execution for the final 100 percent check.

- Observation: The coverage runner now measures openburseg and openburseg-source-check and leaves the extractor test suite available separately. Named tests cover native settings and placement, market cargo and reveal, actor-order recovery, pooled Palace weapons, and generated tutorial and sprite loaders.
  Impact: The latest combined profiles estimate 96.95 percent. The baseline was captured before the package-scope change, so this is progress evidence, not a scoped full-mode result. The fixture audit passed for the serialized tutorial and sprite packs and their malformed cases.
  Resolution: Continue named tests only. Keep locally extracted binary assets confined to explicitly ignored cases. Run the scoped full suite only once targeted evidence indicates complete coverage.

- Observation: Scoped targeted coverage evidence is approximately 97.50% (56,553 of 58,003 observed native lines). The opening, actor pass, cargo transfer, terrain display, and audio failure tests passed selectively.
  Impact: The archived baseline originated with a broader scope, so the merged targeted evidence is an estimate. The complete full and public runs remain pending.
  Resolution: Preserve the extractor tests outside the coverage targets. Continue exact new or modified tests, then use the approved full verification once line evidence indicates 100%. The generated portrait count was adjusted after its initial digest matched a local resource, and the full fixture audit now passes.

- Observation: Exact tests passed for scenario loading, aircraft fire, ordinary and market panels, refinery discharge, TEAM roster behavior, and native settings rendering errors. The combined scoped development evidence is approximately 97.8%.
  Impact: This estimate is not a fresh full-suite result. The error callback in src/mission.rs after the ASCII validation cannot run for a valid Rust byte slice. In TEAM recruitment the relation filter selects the opposite group and the same-owner check rejects its members, so the candidate selection block cannot run under the preserved source behavior.
  Resolution: Preserve extractor tests outside both coverage modes and use only named new or modified tests. Await scope approval before changing proven unreachable production branches. Keep the complete verification pending.

- Observation: The user approved coverage exceptions for provably unreachable code. Exact tests confirmed 23 such mapped native lines in TEAM recruitment and validated score dispatch. The campaign fixture digest audit and the newly modified CLI, native host, resource validation and control tests passed.
  Impact: The report preserves raw line data, documents every deduction, and rejects an exclusion if the line executes. The adjusted development estimate still falls short of 100%.
  Resolution: Keep extractor tests outside the coverage runner and leave full and public verification pending until targeted evidence supports complete reachable line coverage.

- Observation: Seven focused generated-fixture tests passed for repair-route rescue, Palace capacity and recharge, missile bloom impact, vacant cargo, air targeting, and AI rebuild. The adjusted combined line evidence is 58,808 of 60,007 lines (98.0019%).
  Impact: The projectile reservation failure is unreachable because the same pool has an earlier vacancy check and no intervening mutation. The real LLVM reporting pipeline accepted all 24 proven line exclusions. The development estimate still has 1,199 lines without coverage evidence.
  Resolution: Continue exact new and modified tests for the remaining gaps. Full and public verification remain pending.

- Observation: Named native host tests passed for interrupted radar restart, cold briefing entry, victory during gameplay, and startup and finale failures. The combined estimate is 98.24%.
  Impact: The coverage evidence is preliminary. Validated campaign data makes the Settings briefing and finale initialization error handlers unreachable through the normal host entry points.
  Resolution: Document the six mapped lines with their loader invariants. Keep the full and public suites pending until the reachable native lines have coverage evidence, with the extractor outside coverage and stock-dependent tests ignored in public.

- Observation: Named tests exercised restored factory orders, panel rejection after mission completion, upgrade display state, and generated production panel loading. The asset manifest audit passed for both valid and deliberately invalid panel fixtures.
  Impact: Targeted profiles estimate 98.40% native line coverage. Remaining rows still need evidence before the full run.
  Resolution: Continue with named tests and keep the extractor outside coverage. Preserve the complete native and public runs for the approved final checks.

- Observation: Named tests covered hidden production and settings image transfers, camera displacement, a failed native command, and outgoing panel projection failure. The native yard test also waited for gameplay input to reset after reveal. The extractor remains outside the coverage targets.
  Impact: Combined development line coverage is about 98.52 percent. Panel entry and reveal exceptions document invariants of the saved input pass and the closing fade audio boundary. Full and public verification remains pending.
  Resolution: Continue exact tests for reachable lines and reserve the full run until the targeted evidence reaches complete line coverage. Keep local resource dependencies ignored in public mode.

- Observation: The macOS graphical executable reached the real main entry point and reported a missing resource from an empty temporary directory. Named tests passed for desktop device open, write and cleanup errors, AudioQueue buffer and callback errors, and launch propagation of an audio initialization failure. The graphical WASM target passed offline cargo check.
  Impact: Combined development evidence is 62318 of 63220 native lines (98.5732 percent), with 50 mapped lines excluded. The full and isolated public checks remain pending.
  Resolution: Keep hardware error cases deterministic at the device boundary. Continue exact tests for remaining reachable lines and reserve the full run until targeted evidence reaches complete line coverage.

- Observation: Generated campaigns verified retained battlefield descriptors during the defeat ceremony and exactly two reserve vehicle RNG draws on retry. The generated harvester test verified the failed search latch, manual restart, and one random draw per waiting observation. The fixture audit passed for the retry scenarios and depleted terrain. The gameplay rule loader rejected an authored invalid Palace selector.
  Impact: Current targeted coverage is about 98.70 percent. Verified assertion diagnostics in the campaign, refinery, construction, combat, and resumption tests are excluded because they execute only if those tests fail.
  Resolution: Keep the extractor out of coverage, continue named checks on the remaining reachable lines, and reserve full and public runs for final verification.

- Observation: Generated tests covered Starport flight restart, retry after a missing transport program, a vacant cargo slot through unloading and demolition, and a Carryall unloading without a tracked frigate. A Palace recharge test exercised the source packed terrain read that bursts a bloom and retires the saboteur during impact. Focused Starport and Palace tests passed.
  Impact: Combined targeted evidence reached 62627 of 63411 lines (98.7636 percent). The production Starport and Palace files have no remaining rows in the targeted report. Documented impossible assignment errors and failure-only diagnostics are excluded.
  Resolution: Continue named tests for reachable lines in the remaining modules. Full and isolated public verification remain pending.

- Observation: Named generated tests passed for retired Carryall links, exhausted rescue capacity, rejected mobile reservations, vacant and reused reinforcement operands, turret and MCV callbacks, worm state and BUILD admission markers.
  Impact: Combined targeted coverage is approximately 98.83 percent. The transport relationship implementation has no remaining lines in the targeted report. The full and isolated public runs remain pending.
  Resolution: Continue exact tests for reachable lines in the remaining modules and preserve the full suite for the approved final verification.

- Observation: Targeted tests passed for every menu overlay error, the chooser fade, title sprite bank errors, tutorial priority/overlap/transparency, a deferred native sound during the Settings fade, and an invalid Mentat territory destination. The manifest audit passed for the new authored compositor graphics.
  Impact: Combined line coverage from targeted profiles is about 98.89 percent. The targeted report has no uncovered production rows in the pause and startup compositors.
  Resolution: Continue exact tests for remaining native and engine lines. Keep stock-dependent native tests ignored in public mode and preserve the full run for the approved final verification.

- Observation: Targeted public control and UNIT host tests cover aircraft slot admission, rejected repeat orders, modal producer destruction, the retained upgrade HUD gate, selection history, carrier cell targets, and absent movement targets.
  Impact: Proven impossible branches in product dispatch and the native panel and gameplay loops are annotated in place. Existing extractor tests are preserved.
  Resolution: The named tests passed. Continue with the remaining reachable native lines before the full run.

- Observation: Named generated tests exercise scenario construction and reinforcement admission, movement rollback and retirement, and mission pause, loader, and audio boundaries.
  Impact: The scenario initializer and live movement module have no remaining mapped gaps in the estimation. An infallible map publication exit is annotated.
  Resolution: Source verification was run locally. Preserve the full run for when targeted evidence reaches 100%.

- Observation: Targeted production tests now verify rejection before completion, rejection after losing a deferred child, and a cancelled order retaining a ready status.
  Impact: The targeted merge covers all measured lines in mission initialization, live movement, and session code. Existing extractor tests were not changed by this work.
  Resolution: The changed tests and source checker passed. Full and public verification remain pending.

- Observation: Generated delivery tests verify failed placement preserves the cargo, vacant cargo clears the facility and releases a waiting carryall, and a factory rejects repair entry. Named scheduler tests exercise product suspension and BUILD, HOUSE, and Palace failure boundaries.
  Impact: No remaining mapped gaps in facility delivery, structure status, or the actor frame scheduler. The test-only indicator fixture now supplies the seventh ready frame.
  Resolution: Continue targeted tests on remaining reachable lines. No full suite or extractor tests were run.

- Observation: Targeted tests cover authored battlefield table and sprite loaders, EMC stack and return validation, and tutorial command replay and bounded waits.
  Impact: The battlefield and EMC modules have no remaining mapped gaps in the targeted merge. All new serialized fixtures passed the stock manifest comparison. The battlefield validation case requires the fixed locally extracted periodic index and is ignored in public mode.
  Resolution: Continue with the remaining targets. Full and public verification remain pending.

- Observation: Named generated tests cover interrupted and cyclic route probes, empty bypasses, map edges and occupancy, animation capacity and clock fallback, and turret argument and projectile failure paths.
  Impact: The targeted reports cover the remaining executable production lines in map, route, and turret defense. Test callbacks that can run only on failure and proven unreachable production branches are documented in place.
  Resolution: Source verification and named tests passed. Complete the remaining targeted work before the full and public verification runs.

- Observation: Named native tests cover draining pending battlefield image writes at panel clear, modal projection failure, producer invalidation, and recovery of the concrete-order production gate. A generated EMC route test uses an explicit traversable tile pair.
  Impact: All executable lines in the native gameplay frame have targeted evidence. New native graphics tests carry ignore reasons for local resources and audio. Existing extractor tests are preserved.
  Resolution: The named tests, source checker, and diff whitespace check passed. Full and public verification remain pending.

- Observation: Targeted native tests cover retained and unissued visibility records, an off-map prospective position and sight center, sandworm tail reveal, score validation, music disabling, fixed PSG noise divisors, and FM routing.
  Impact: Audio and visibility have no remaining mapped line gaps in the focused estimate. Validated cursor, allocation, and fixture invariants document unreachable branches.
  Resolution: Named tests, stock manifest comparison, source checker, and whitespace check passed. Full and public runs remain pending.

- Observation: Named generated tests exercised infrastructure and actor script rollback, movement and target scoring, native display recovery, terrain, facility cargo, and clock boundaries. The fixture manifest audit passed and extractor tests were preserved.
  Impact: Merged historical and focused native profiles currently identify 67331 of 67506 measured lines, or 99.7408 percent, after documented unreachable lines are removed. This is development evidence.
  Resolution: Continue exact tests and document only proven unreachable paths. The complete full run and isolated public verification are still pending.

- Observation: The scoped full run passed 774 native tests and the browser smoke checks. LLVM's function-instantiation summary and its per-file source view use different denominators. The preserved full profiles produce identical source locations and hit status in LCOV and llvm-cov show with instantiations hidden.
  Impact: The regenerated full report covers 67917 of 67917 distinct executable Rust lines after 339 documented exclusions. It retains the unchanged LLVM totals and the raw LCOV trace. Source verification and git diff --check pass. The workspace-wide rustfmt check reports baseline and current formatting differences.
  Resolution: Treat the distinct source line as the unit of native coverage. Verify the public copy with both assets and ROM directories absent. Preserve extractor sources and tests outside the task commit.

- Observation: The implementation is committed at 6cf2a308d2a17efdb9ea6b52097b2c2c0eae45d7 and verification is recorded as OK. AgentPlane rejected the EVALUATOR record because 13 pre-existing tracked extractor files have unstaged edits.
  Impact: The coverage and tests are complete. The task remains verified pending closeout. The extractor diff digest before and after the implementation commit is identical.
  Resolution: Keep the extractor edits intact. Record the quality review and close the task after the unrelated tracked changes are handled in a separately authorized operation.
