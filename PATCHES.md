# PATCHES.md — the phstbox integration delta

phstbox is a combined build of ten member tools, each imported
with full history from its source repo (see README.md). Member
sources are **not rewritten** in this pass. This file is the
complete record of how the box differs from "the ten repos side
by side": every integration delta is a row here. No row, no
delta — a difference not recorded here is a defect.

## Import record

| member | source | ref imported | method |
|---|---|---|---|
| libphext-rs | wbic16/libphext-rs | exo @ 84c1039 | git subtree add |
| holo-phext | wbic16/holo-phext | rev bafed5f (P2) | git subtree add |
| sq | wbic16/SQ | exo @ 6d7aa6d | git subtree add |
| phext-lattice | wbic16/phext-lattice | exo @ f8fa979 | git subtree add |
| phext-serve | wbic16/ravel | exo @ 8fa2cee, path phext/serve | git subtree split + add |
| ashfall | wbic16/ashfall | exo @ d88713c | git subtree add |
| phdoc | wbic16/phdoc | exo @ ca51cfa | git subtree add |
| md2phext | wbic16/md2phext | exo @ 2fcf882 | git subtree add |
| phext-mcp | wbic16/phext-mcp | exo @ c15a158 | git subtree add |
| kgoat | wbic16/kgoat | exo @ 54e441c | git subtree add |

Base: Will's initial commit 335ff8e (LICENSE), 2026-11-27.
Imported history: 813 commits, author dates 2024-08-12 →
2026-11-27, original authors preserved (subtree merges only).

## Patch table

| ID | Scope | Delta | Why | Verification |
|---|---|---|---|---|
| P1 | root Cargo.toml | `[patch.crates-io]` + `[patch]` for the two git sources redirect libphext and holo-phext to the in-tree members | one libphext / one holo-phext / one Coordinate type across the box; collapses 7 independent resolutions to 1 | cargo tree: libphext 0.6.6 resolves to members/libphext-rs for 9 of 10 members; holo-phext resolves in-tree for phext-lattice + phext-serve; build green |
| P2 | members/holo-phext | member imported at rev bafed5f (emise/compat-parity line, v0.2.5), not default HEAD 50accbe (v0.2.0 + holo-edit line) | bafed5f is the rev phext-lattice and phext-serve pin; the consumers' pin is the requirement | phext-lattice + phext-serve build and test against the in-tree member |
| P3 | root Cargo.toml | `exclude = ["members/libphext-rs/counter"]` | counter is a self-contained sub-workspace (own [workspace] root); carried with history, built standalone | workspace resolves; counter untouched |
| P4 | (no file change) known test deltas | phext-lattice `e2e_local` assumes the phext-edit binary under the member's own `target/` (a workspace puts it at the root), and `real_phext::index_real_phext` + `e2e_local::local_editor_regression` carry timing thresholds (100ms / 50ms) | layout assumption + perf thresholds, not code differences | both targets fail identically in the pristine standalone clone on the same host (135ms; 90ms samples, hub ~86°C); box totals 680 passed / 2 failed — see COMPLEXITY.md |
| P5 | (no file change) profile warnings | ashfall's and phext-mcp's `[profile.release]` tables are ignored in a workspace (profiles live at the root) | cargo workspace semantics; release tuning for those two tools is a root-manifest decision if ever wanted | warning text in build log; no behavior change to `cargo build` / `cargo test` defaults |

## Rules

- Rows are numbered P1, P2, … in landing order and never reused.
- Any future change to a member's files inside phstbox lands as a
  row here in the same commit, naming the member source repo it
  diverges from — divergence is allowed, silence about it is not.
- Moving a member's imported ref (a re-import at a newer source
  HEAD) is a row of its own: old ref, new ref, what changed.
