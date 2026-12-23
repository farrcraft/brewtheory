# AI Agent Workflow

How AI coding agents (Claude Code and similar) take part in the BrewTheory SDLC.
The goal is to make agent output **predictable, reviewable, and traceable**.

## Roles

| Role | Who | Responsibilities |
|---|---|---|
| **Owner** | Human | Vision and priorities; accepts specs and ADRs; approves plans; merges PRs |
| **Analyst** | Agent | Researches (legacy code, standards, libraries); drafts specs and ADRs; critiques drafts |
| **Planner** | Agent | Turns an accepted spec into an implementation plan with sized tasks |
| **Implementer** | Agent | Executes one plan task per session, producing a PR |
| **Reviewer** | Agent + Human | An agent reviews the PR against the spec's ACs and ADRs first; then a human reviews |

One agent session plays **one role on one artifact**. Don't mix "design" and "build"
in the same session. That separation is what keeps the work reviewable.

## Session protocol

Every agent session starts by loading context **in this order**, and loads only what
it needs:

1. `CLAUDE.md` (repo root): project conventions and commands
2. `docs/process/` (skim): the rules
3. The **target artifact** (the spec, plan, or task being worked)
4. Artifacts it links to: parent spec, relevant ADRs, glossary terms
5. Code that the plan names

And ends by:

1. Running `just check` (and `just e2e` if the UI changed) when it changed code or docs. Green means
   `just check` passes.
2. Updating the artifact it worked on (status, checklist, changelog)
3. Recording any **new decision** as an ADR in the PR. Don't bury decisions in code or PR text.
4. Recording **open questions** in the artifact, not just in chat; and deferred ideas in its **Later** section and the
   [backlog](../roadmap/backlog.md)
5. Summarizing what was done, what was verified, and what is left

## Prompts by stage (starting points)

- **Spec draft:** "Draft SPEC-NNNN for *X* using `docs/templates/spec.md`. Pull relevant
  legacy behavior from `docs/inventory/`. Keep it about WHAT, not HOW. Number every
  acceptance criterion and make each one testable. List open questions."
- **Spec critique:** "Review SPEC-NNNN as a skeptical QA lead. Find ambiguous or
  untestable ACs, missing edge cases, conflicts with other specs or ADRs, and scope creep."
- **ADR draft:** "Propose ADR-NNNN for *decision*. Research at least 3 options. Score
  them against the stated drivers. Recommend one and state the consequences honestly."
- **Plan draft:** "Write PLAN-NNNN for SPEC-NNNN. Read the spec, its ADRs, and the
  relevant code. Produce phased tasks, each sized for one session or PR, each mapped to
  ACs with a verification method."
- **Implement:** "Implement PLAN-NNNN task Tn. Satisfy the DoR. Write tests for the
  targeted ACs first. Stay in scope; record deviations in the plan changelog."
- **Review:** "Review this PR against PLAN-NNNN/Tn and the targeted ACs. Check for
  correctness, scope creep, and ADR violations."

## Parallelism

- Independent plan tasks (marked `parallel: true`, with no shared files) can run in
  parallel agent sessions or worktrees.
- Research fans out well (one agent per option or source). Implementation on shared
  code doesn't.

## Guardrails

- Agents don't set a spec to `accepted` or a plan to `approved`. Only humans do. A new ADR is written as `accepted`,
  because the owner's merge is what accepts it. Agents never merge.
- Agents don't edit `docs/legacy/` or `reference/`.
- If an implementation needs to deviate from an accepted spec or ADR, **stop and
  surface it** rather than quietly diverging.
- Prefer deterministic checks (tests, linters, schema validation) over agent judgment
  for verification wherever possible. `just check` runs them all; a task isn't done until it is green.
- Agents may push their own task branches. They never push to `main` and never force-push. The owner merges.

## Automation

In place (PLAN-0001):
- The docs lint (`just docs-lint`, part of `just check` and CI): front matter schema, valid statuses, resolvable links,
  index tables in sync, closed plans and milestones in `completed/`, and every required spec and milestone section
  present and not empty
- A PR template that requires plan, task, and AC references (`.github/pull_request_template.md`)

Candidates:
- Slash commands or skills for each prompt above (`/spec-draft`, `/plan`, `/implement-task`)
- A dashboard generated from front matter (milestone → spec → plan → task status)
