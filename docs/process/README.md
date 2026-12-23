# BrewTheory Development Process

> Status: **Draft v0.1**. This process is itself subject to change through ADRs.

BrewTheory is built with an **AI-driven, docs-as-code SDLC**. Humans set direction,
make decisions, and approve work. AI agents do most of the drafting, implementing,
and verifying. The documents in `docs/` keep both sides aligned and give every
agent session the same context to work from.

## Principles

1. **Write it down before building it.** Any non-trivial change traces back to an
   accepted spec, ADR, or plan. A chat transcript doesn't count as a decision.
2. **Small, self-contained units.** Each artifact should fit in one agent's context
   and be workable in one focused session. Split anything bigger.
3. **Traceability over ceremony.** Use stable IDs and links (spec → plan → task →
   PR → test) rather than heavyweight review rituals.
4. **Humans own the "why" and the "whether"; agents own the "how" drafts.** Agents
   may propose specs and ADRs, but only a human accepts them: a spec by setting its status, an ADR by merging its PR.
5. **Acceptance criteria are executable intent.** Every criterion should map to an
   automated test or an explicit manual check.
6. **Docs evolve with the code.** A PR that changes behavior updates the spec. A PR
   that contradicts an ADR is blocked until a new ADR supersedes the old one.

## Artifact types

| Artifact | Answers | Location | ID | Template |
|---|---|---|---|---|
| **Inventory** | What existed before? | `docs/inventory/` | n/a | n/a |
| **Vision** | Why does this exist, and for whom? | `docs/vision.md` | n/a | n/a |
| **Roadmap / Milestone** | What's next, in what order? | `docs/roadmap/` (done: `completed/`) | `M0`, `M1`, … | [milestone.md](../templates/milestone.md) |
| **Spec** | *What* should the system do, and how do we know it does? | `docs/specs/` | `SPEC-0001` | [spec.md](../templates/spec.md) |
| **ADR** | *Why* did we choose this approach? | `docs/adr/` | `ADR-0001` | [adr.md](../templates/adr.md) |
| **Implementation Plan** | *How* will we build a spec, step by step? | `docs/plans/` (closed: `completed/`) | `PLAN-0001` | [plan.md](../templates/plan.md) |
| **Glossary** | What does this brewing or domain term mean? | `docs/glossary.md` | n/a | n/a |

The process for each type is described in [lifecycle.md](lifecycle.md). Agent operating
rules are in [ai-workflow.md](ai-workflow.md).

## The flow

```
 Vision ──► Roadmap (milestones)
                │  each milestone lists the specs it needs
                ▼
             Spec (WHAT + acceptance criteria) ◄──── ADRs (WHY / constraints)
                │  once accepted                       ▲
                ▼                                      │ new decisions found
          Implementation Plan (HOW, phased tasks) ─────┘
                │  once approved
                ▼
          Tasks ──► PRs ──► verification against acceptance criteria
                │
                ▼
          Spec → Implemented; milestone progress updated
```

## Conventions

- **File naming:** `NNNN-kebab-title.md`, e.g. `docs/specs/0003-recipe-editor.md`.
  The number is the ID and is never reused.
- **Front matter:** every spec, ADR, plan, and milestone starts with YAML front matter
  (`id`, `title`, `status`, `created`, `updated`, plus links). This makes the docs
  machine-readable for agents and tooling.
- **Statuses** (shared vocabulary):
  - Specs: `draft` → `review` → `accepted` → `implemented` (or `superseded` / `rejected`)
  - ADRs: `accepted` from the start, in effect once the PR merges (later `deprecated` / `superseded`)
  - Plans: `draft` → `approved` → `in-progress` → `done` (or `abandoned`)
  - Milestones: `planned` → `active` → `done`
- **Cross-references:** link by relative path and mention the ID, e.g.
  `[SPEC-0003](../specs/0003-recipe-editor.md)`. Acceptance criteria are referenced
  as `SPEC-0003/AC-2`.
- **Indexes:** each artifact directory has a `README.md` index table. Update it in the
  same change that adds or changes the status of an artifact.
- **Legacy material:** `docs/legacy/` and `reference/` are read-only history. They inform **features and domain
  understanding only**: legacy technology choices carry **no weight** in new ADRs, which are judged on present-day merit. Cite
  them, but don't edit them.
