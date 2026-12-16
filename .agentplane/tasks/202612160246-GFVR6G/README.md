---
id: "202612160246-GFVR6G"
title: "Preserve the extractor regression tests"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 4
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "cargo test --locked --offline -p openburseg-extractor --no-run, followed by only the added tests by exact name, including local-only cases when local inputs are present"
  - "git diff --check -- extractor"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T02:46:25.788Z"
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
    body: "Start: Preserve the extractor regression tests. Guided shortcut created the task, approved the plan, and entered execution."
events:
  -
    type: "status"
    at: "2026-12-16T02:46:25.792Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Preserve the extractor regression tests. Guided shortcut created the task, approved the plan, and entered execution."
doc_version: 3
doc_updated_at: "2026-12-16T02:46:25.792Z"
doc_updated_by: "CODER"
description: "Save the existing changes in the 13 modified extractor files in a separate task and commit. Preserve the patch exactly and keep local-resource-dependent tests marked ignored by default."
sections:
  Summary: |-
    Preserve the extractor regression tests

    Save the existing changes in the 13 modified extractor files in a separate task and commit. Preserve the patch exactly and keep local-resource-dependent tests marked ignored by default.
  Scope: |-
    - In scope: Save the existing changes in the 13 modified extractor files in a separate task and commit. Preserve the patch exactly and keep local-resource-dependent tests marked ignored by default.
    - Out of scope: unrelated refactors not required for "Preserve the extractor regression tests".
  Plan: "Check the existing extractor patch for whitespace errors. Compile the extractor test targets offline and run only the test cases added by the patch by exact name. Commit the unchanged patch under this task and record the verification."
  Verify Steps: |-
    PLANNER fallback scaffold. Replace with task-specific acceptance checks when PLANNER context is available.

    1. Run `git diff --check -- extractor`. Expected: it succeeds and confirms the requested outcome for this task.
    2. Run `cargo test --locked --offline -p openburseg-extractor --no-run, followed by only the added tests by exact name, including local-only cases when local inputs are present`. Expected: it succeeds and confirms the requested outcome for this task.
    3. Review the changed artifact or behavior for the `code` task. Expected: the requested outcome is visible and matches the approved scope.
    4. Compare the final result against the task summary and touched scope. Expected: remaining follow-up is either resolved or explicit in ## Findings.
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

Preserve the extractor regression tests

Save the existing changes in the 13 modified extractor files in a separate task and commit. Preserve the patch exactly and keep local-resource-dependent tests marked ignored by default.

## Scope

- In scope: Save the existing changes in the 13 modified extractor files in a separate task and commit. Preserve the patch exactly and keep local-resource-dependent tests marked ignored by default.
- Out of scope: unrelated refactors not required for "Preserve the extractor regression tests".

## Plan

Check the existing extractor patch for whitespace errors. Compile the extractor test targets offline and run only the test cases added by the patch by exact name. Commit the unchanged patch under this task and record the verification.

## Verify Steps

PLANNER fallback scaffold. Replace with task-specific acceptance checks when PLANNER context is available.

1. Run `git diff --check -- extractor`. Expected: it succeeds and confirms the requested outcome for this task.
2. Run `cargo test --locked --offline -p openburseg-extractor --no-run, followed by only the added tests by exact name, including local-only cases when local inputs are present`. Expected: it succeeds and confirms the requested outcome for this task.
3. Review the changed artifact or behavior for the `code` task. Expected: the requested outcome is visible and matches the approved scope.
4. Compare the final result against the task summary and touched scope. Expected: remaining follow-up is either resolved or explicit in ## Findings.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
