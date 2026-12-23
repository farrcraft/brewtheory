## What and why

<!-- One or two sentences. Imperative title, e.g. "Add mash efficiency calculation". -->

## Traceability

- **Plan task:** <!-- e.g. PLAN-0004/T3 -->
- **Criteria advanced:** <!-- e.g. SPEC-0002/AC-1, AC-2 (or PLAN-0001/PC-n for infrastructure plans) -->
- **ADRs touched or followed:** <!-- e.g. ADR-0003; "none" if none -->

## Verification

<!-- How each targeted criterion was verified: test names, commands, or manual steps with their results. -->

- [ ] `just check` is green locally
- [ ] `just e2e` is green locally (if the UI changed)

| Criterion | Verified by |
| --------- | ----------- |
|           |             |

## Deviations and decisions

<!-- Anything that differs from the plan task, recorded in the plan's Changelog. New architectural decisions are
     ADRs in the PR, not PR text. Write "none" if none. -->

## Code organization ([ADR-0008](https://github.com/farrcraft/brewtheory/blob/main/docs/adr/0008-code-organization.md))

<!-- `just lint` checks sizes and imports between features. These need judgment. Write "n/a" if no code changed. -->

- [ ] Each new or grown file has one job, and code sits in the feature it belongs to
- [ ] Commands only forward, and `Session` only holds state
- [ ] Shared modules hold only what two features use, and each new abstraction has a second real use (or is a test seam)
- [ ] Any new exception to a size limit has a reason that holds up

## Docs updated (Definition of Done)

- [ ] The plan task is checked off and the plan Changelog records any deviations
- [ ] Specs and ADRs are updated if behavior or decisions changed (agents never set a spec to `accepted` or a plan to
      `approved`)
- [ ] Indexes (`docs/**/README.md`) match any status changes
- [ ] New dependencies have allowed licenses, exact versions, and committed lockfiles (a new core-crate dependency is
      named here)
- [ ] Generated files (TS bindings) were regenerated, not hand-edited
