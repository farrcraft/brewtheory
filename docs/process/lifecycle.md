# Artifact Lifecycles

How each artifact type is created, reviewed, accepted, and retired.

---

## Roadmap & milestones

- The roadmap ([`docs/roadmap/README.md`](../roadmap/README.md)) is an ordered list of
  milestones. Each milestone gets a file `docs/roadmap/M<n>-kebab-title.md`.
- A milestone states its **goal** (one sentence a user would care about), its
  **exit criteria**, and the **specs** it needs. It doesn't describe implementation.
- Only one or two milestones are `active` at a time. Later milestones can stay rough
  until they get close.
- **Done** means every exit criterion is met and every linked spec is `implemented`.
  A `done` milestone moves to `docs/roadmap/completed/`; its row stays in the roadmap index, linking to the new path.

## Specs (the WHAT)

A spec describes behavior visible to users or to other systems. It doesn't describe
internal design.

1. **Draft:** a human or agent writes it from [the template](../templates/spec.md).
   Required: problem, goals and non-goals, user stories or scenarios, numbered
   acceptance criteria (`AC-n`), and open questions.
2. **Review:** a human reads it. Agents may be asked to critique it for gaps,
   ambiguity, untestable criteria, and conflicts with other specs or ADRs.
   Open questions must be resolved or explicitly deferred.
3. **Accepted:** a human sets the status. Changing scope after acceptance requires a
   status note and a human re-acceptance; small clarifications are fine.
4. **Implemented:** set when the acceptance criteria have passing verification.
5. **Superseded / rejected:** keep the file and link to its replacement.

**Sizing:** a spec should be implementable in roughly 1–3 plans. If it isn't, split it.
Cross-cutting concerns (units, calculations, sync, and so on) get their own specs that
others depend on.

## ADRs (the WHY)

Use the lightweight Nygard/MADR style. Write an ADR when a decision:
- is hard or expensive to reverse (language, framework, storage, data format, sync model)
- constrains future work (conventions, boundaries, dependency policy), or
- was contentious or non-obvious enough that someone will later ask "why?"

1. **Proposed:** context, decision drivers, options considered (at least two),
   decision, and consequences. Agents may draft these, including research on the options.
2. **Accepted:** a human accepts it. After that, ADRs are **immutable**: to change
   course, write a new ADR that supersedes the old one, and update the old one's status
   and link only.

## Implementation plans (the HOW)

A plan turns one accepted spec, or a slice of one, into executable work.
**Infrastructure plans** that have no product spec implement accepted ADRs instead. They set `spec: null` and define their
own numbered **plan criteria** (`PC-n`), which play the role of acceptance criteria.

1. **Draft:** usually agent-written after reading the spec, related ADRs, and the
   current code. It contains the design approach, affected components, a
   **phased task list**, a test strategy mapped to acceptance criteria, risks, and
   rollback.
2. **Approved:** a human approves the approach before coding starts. New
   architectural decisions found while drafting become ADRs (proposed) first.
3. **In progress:** tasks are checked off in the plan as PRs merge. Deviations are
   recorded in the plan's *Changelog* section, not silently absorbed.
4. **Done / abandoned:** close it with a short retro note: what differed from the plan,
   and any follow-ups. Then move it to `docs/plans/completed/` (abandoned plans too), keep its row in the plans
   index linking to the new path, and fix the relative links in and to the file.

**Task sizing:** each task should be completable and verifiable in **one agent
session**, ending in one reviewable PR (aim for under ~400 changed lines of
non-generated code). Every task lists the acceptance criteria it advances and how it
will be verified.

## Definition of Ready (before an agent starts a task)

- [ ] The parent spec is `accepted` and the parent plan is `approved`
- [ ] Relevant ADRs are `accepted` (no open `proposed` ADR blocks the task)
- [ ] The task names its target ACs and its verification method
- [ ] Dependencies (earlier tasks) are merged

## Definition of Done (before a PR merges)

- [ ] Tests for the targeted ACs exist
- [ ] `just check` is green locally (format, lint, type-check, tests, bindings, dependencies, docs lint), plus `just e2e`
      if the UI changed
- [ ] The required CI checks (`ci` and `build`) pass on the PR
- [ ] The plan task is checked off; the spec and ADRs are updated if behavior or decisions changed
- [ ] The PR description links the plan task and ACs (`PLAN-0004/T3`, `SPEC-0002/AC-1`)
- [ ] A human has reviewed the PR
