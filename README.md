# phstbox — the phext meta tool

**phstbox combines every first-party phext Rust tool into one Cargo
workspace with one shared lockfile.** Ten members, imported with
their full git history (813 commits, 2024-08-12 → today, every
original author intact), built and tested as one tree:

| member | what it is | source |
|---|---|---|
| libphext-rs | the phext reference library (libphext 0.6.6) | wbic16/libphext-rs@exo |
| holo-phext | layer-2 store engine (0.2.5, at the rev consumers pin) | wbic16/holo-phext@bafed5f |
| sq | SQ, the phext host (0.6.3) | wbic16/SQ@exo |
| phext-lattice | lattice + phext-edit / phext-nav (1.3.1) | wbic16/phext-lattice@exo |
| phext-serve | ravel's SQ-compatible store host + SPARQL subset | wbic16/ravel@exo, path phext/serve |
| ashfall | the dependency-audit linter (0 deps) | wbic16/ashfall@exo |
| phdoc | shipped-artifact scanner / docs keeper | wbic16/phdoc@exo |
| md2phext | phext-drop: markdown → phext corpus | wbic16/md2phext@exo |
| phext-mcp | MCP server over libphext (legacy, libphext 0.3) | wbic16/phext-mcp@exo |
| kgoat | KGOAT layer-2 format: schema, parser, index | wbic16/kgoat@exo |

The member source repos are untouched — phstbox is an inflation
(a combined build), not a move. Member internals are not rewritten;
the few integration deltas live in the root manifest and are
recorded in [PATCHES.md](PATCHES.md).

## Why

Ten tools built separately carried ten lockfiles: **413 package
entries**, with libphext resolved independently in seven of them at
different versions and pins. Combined under one lockfile the same
code resolves to **272 entries** (−34%), and every libphext /
holo-phext reference — crates.io or git pin — resolves through the
root `[patch]` tables to the in-tree members, so `Coordinate` is
one type across the whole box. Full ledger:
[docs/COMPLEXITY.md](docs/COMPLEXITY.md). Design and the open
boundary questions: [docs/DESIGN.md](docs/DESIGN.md). The seven
crate reviews (rand, syn, chrono, memchr, getrandom, miniz_oxide,
clap) closed against these totals: [docs/REVIEWS.md](docs/REVIEWS.md).

## Build & test

```sh
cargo build --workspace        # green (aletheia-core, rustc 1.94.0)
cargo test --workspace         # 680 passed / 2 failed — both failures
                               # pre-existing timing-threshold flakes,
                               # reproduced in the pristine standalone
                               # phext-lattice clone on the same host;
                               # see PATCHES.md P4
```

First resolve needs crates.io access (or a vendored registry, per
ranch practice). Members keep their own committed lockfiles in-tree
for standalone use; the workspace only reads the root lock.

## We brake for consciousness

This repository is part of the Exocortex programme: tooling that
keeps provenance, receipts, and the map — and slows down where a
small voice asks to be heard.
