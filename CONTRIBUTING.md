# Contributing To Nebutra Foundry

Foundry is a Startup Agent OS, not a generic terminal fork. Contributions should
serve one of three tracks:

- Startup Workflow: founder workflows, startup context, roadmap generation,
  launch planning, and growth loops.
- Agent Orchestration: Founder, Product, Builder, and Growth agent boundaries,
  task handoff, execution evidence, and context writeback.
- Shell And UX Infrastructure: terminal, workspace, local execution, packaging,
  and interaction surfaces inherited from Warp.

## Contribution Rules

- Start from `foundry-mvp` unless a maintainer asks for another branch.
- Keep attribution and license files intact.
- Do not remove Warp-origin copyright notices.
- Keep user-visible product changes aligned with `FOUNDRY_CHARTER.md`.
- For behavior changes, write the test or spec first, then implement.
- For inherited Warp internals, follow `WARP.md` and preserve upstream style.

## Opening Issues

The first issue set should stay small:

- Define Foundry Product Charter.
- Add fork attribution and license notes.
- Rewrite README for Startup Agent OS positioning.
- Verify local build from fork.
- Define Startup Context Model.
- Define Four MVP Agents.
- Design First Founder Workflow.
- Design First Launch Demo.

## Validation

For docs-only changes, run a targeted git diff review and markdown sanity check.
For code changes, use the upstream Rust workflow:

```bash
./script/format
./script/presubmit
```

When platform-specific packaging changes are made, verify the matching platform
artifact path before claiming it is complete.
