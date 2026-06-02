# AGENTS.md - Nebutra Foundry

AI coding agent onboarding guide for Nebutra Foundry.

## Project Identity

Nebutra Foundry is an open-source Startup Agent OS built from Warp.

Treat Warp as the upstream terminal/workspace base. Treat Foundry as the product
layer: startup context, founder workflow, and agent orchestration.

## Operating Contract

1. Start from `foundry-mvp` unless the user asks for another branch.
2. Preserve `LICENSE-AGPL`, `LICENSE-MIT`, and upstream attribution.
3. Do not do broad `Warp` to `Foundry` string replacements. Many `warp_*`
   names are crate names, protocols, paths, tests, or upstream technical terms.
4. Product-facing surfaces should use Nebutra Foundry branding: README,
   roadmap, notices, app bundle metadata, desktop entries, icons, and visible
   marketing copy.
5. First-stage product work must stay aligned with `FOUNDRY_CHARTER.md` and
   `ROADMAP.md`.
6. For inherited Rust implementation work, follow `WARP.md`.
7. Keep fixes scoped. Avoid unrelated formatting churn.

## Brand Assets

Foundry imports Nebutra brand assets from the canonical Sailor brand package and
stores the copied opening set under:

```text
resources/foundry/brand/
```

Use these local copied assets when editing Foundry. Do not depend on a sibling
checkout path in tracked source or docs.

## Validation

Docs-only work can use targeted diff review. Code or packaging changes should
use the upstream scripts when practical:

```bash
./script/format
./script/presubmit
```

If full presubmit is too expensive or blocked, run the narrowest relevant Cargo
check and document the remaining gap.
