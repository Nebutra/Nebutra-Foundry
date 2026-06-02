# Nebutra Foundry Opening Design

## Decision

Create `Nebutra-Foundry` as a sibling project based on Warp, not as a copy of
Nebutra Sailor.

## Rationale

Foundry is a Startup Agent OS. Warp provides a mature terminal and workspace
base, while Sailor provides Nebutra's brand system and product-governance
pattern. The opening work should establish identity, attribution, and local
build boundaries before product features.

## Opening Scope

- Clone Warp upstream into a sibling local repository.
- Create the `foundry-mvp` branch.
- Preserve `LICENSE-AGPL`, `LICENSE-MIT`, and upstream attribution.
- Add `NOTICE.md`, `FOUNDRY_CHARTER.md`, `ROADMAP.md`, and a Foundry README.
- Import Nebutra brand assets from Sailor's canonical brand package.
- Replace visible app logo, favicon, channel icon, bundled logo, and Linux
  desktop branding.

## Deferred Scope

- GitHub fork creation and remote `origin` setup.
- Full bootstrap/run/presubmit proof.
- Deep source renaming of `warp_*` crates and protocols.
- Startup Context and agent workflow implementation.

## Verification

- Inspect git status and changed file list.
- Verify the generated stable channel PNG renders as the Nebutra mark.
- Run a targeted Cargo check if the local toolchain supports it.
