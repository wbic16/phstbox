# phstbox — design

Decided 2026-11-27 (EE ~1033) under Will's directive: *"For all
reviewed projects, look at total complexity of phstbox — all of our
rust tools combined into one meta tool. Keep phstbox sane and
well-structured."* Measured on aletheia-core; numbers in
[COMPLEXITY.md](COMPLEXITY.md).

## 1. Census — what counts as "our Rust tools"

Source: the ashfall fleet census (136 repos with Cargo manifests)
plus the member repos' own manifests, read at import time.

**Members (10)** — first-party, phext-lineage, tool- or library-shaped,
buildable as one workspace:

- *Libraries:* libphext-rs (the reference implementation),
  holo-phext (the layer-2 engine two members pin by git rev).
- *Tools:* SQ (the phext host), phext-lattice (lattice + the
  phext-edit / phext-nav binaries), phext-serve (ravel's store host,
  extracted from wbic16/ravel at path `phext/serve`), ashfall (the
  audit linter), phdoc, md2phext (phext-drop), phext-mcp, kgoat.

**Not members, by class:**

- *Forks of upstream projects* (not ours to consolidate): gluesql,
  LocustDB, datafusion-sqlparser-rs / sqlparser-rs, openfang,
  bitcoin, nixpkgs, rustlings, charon. Their wbic16 forks carry
  PATCHES.md deltas upstream, a different discipline.
- *Applications & platforms, not tools:* phextron, phext-notepad,
  Exocortexia, exo, holostore, qexo / quarterexo, shoggoth, vtpu,
  exodroid. Some are first-party Rust and large (phext-lattice at
  218 standalone lock entries was admitted because it *is* the
  toolchain's server half; the rest are products built on the
  tools, and folding products into the tool box is how a meta tool
  stops being sane). See boundary questions.
- *Experiments, benches, task scratch:* the ~79 local-only census
  entries (holo-bench, ravel-opt, *-task, *-stage, *-work trees) —
  working copies and studies, not shipped tools.
- *Duplicate working trees of members:* sq-src, phdoc-src,
  phext-lattice-{claim,fresh,sync-work}, phextron-fresh, etc. —
  the census counts them separately; they are the same tools.

## 2. Structure

```
phstbox/
  Cargo.toml          # the workspace root: members + [patch] tables
  Cargo.lock          # THE lockfile — one per box, committed
  members/<tool>/     # one subtree import per tool, full history
  docs/               # this file, COMPLEXITY.md, REVIEWS.md
  PATCHES.md          # integration deltas vs member source repos
```

- One member per tool, at the tool's own top level — no reshaping
  of member trees. Imports are `git subtree add` merges (ravel's
  phext-serve via `git subtree split` on `phext/serve`), so every
  imported commit keeps its author, date, and message; the phstbox
  history runs 2024-08-12 → today across 813 import commits.
- Consolidation is done by the root manifest's `[patch]` tables,
  not by editing members: every libphext reference (crates.io
  0.6.x or the git pin) and every holo-phext git pin resolves to
  the in-tree member. One libphext, one holo-phext, one
  `Coordinate` type. Member manifests are byte-identical to their
  source repos except where PATCHES.md says otherwise.
- holo-phext is imported at rev `bafed5f` — the exact rev
  phext-lattice and phext-serve pin — not at its default-branch
  HEAD (50accbe, a different line carrying the holo-edit binary).
  The consumers' pin is the requirement; the member serves it.
- libphext-rs/counter is a self-contained sub-workspace (its own
  `[workspace]` root) and is excluded by name: carried in the tree
  with its history, built standalone, not a combined member.

## 3. The budget question

ashfall's doctrine budget is **60 transitive packages per project**.
phstbox as a single project resolves to 262 external packages and
ashfall's verdict on the box is FAIL (see COMPLEXITY.md) — no
honest accounting makes a ten-tool union meet a per-tool budget,
and this design does not pretend otherwise. The meta tool's budget
is therefore stated as the two numbers that actually bind it:

1. **Union ≤ sum.** The combined external tree (262 in the lock;
   229 in the host resolve graph) must never exceed the sum of the
   members' standalone trees (413 lock entries; 405 host-graph
   closures). Consolidation that grows the total is a defect.
2. **Per-member budgets still apply.** Each member keeps its own
   committed lockfile in-tree and is ashfall-judged on its own
   tree, exactly as before. phstbox changes how the tools build
   together, not what each is allowed to cost alone.

## 4. Boundary questions (named, not silently decided)

- **Q1 — phext-lattice: tool or platform?** Admitted as a member
  (it carries the toolchain's binaries and is holo-phext's primary
  consumer), but it is 55% of the box's LOC and 71% of its external
  tree. If the box ever splits, the seam is lattice | the rest.
- **Q2 — teixml-to-mutable.** A first-party repo (wbic16) that
  phext-lattice consumes from crates.io (0.3.0, web feature only).
  It is not a member in this pass; making it one would let the
  root patch collapse it in-tree like libphext. Candidate for the
  next inflation round.
- **Q3 — phext-mcp's disposition.** The member is stale (last
  commit 2026-01-20) and is the box's only direct user of
  thiserror and of tracing+tracing-subscriber, and the reason a
  second libphext (0.3.3) exists in the tree. Retire it and three
  review items leave the box with it; revive it and it needs a
  libphext 0.6 port. Either way it is a decision, not a default.
- **Q4 — phext_cli.** TOOLS.md references phext_cli for one-off
  phext analysis, but no such repo exists under wbic16 and no
  crate by that name exists in any member source. Its function
  appears to live in SQ / phext-nav today. Named here so the
  absence is on record rather than assumed.
- **Q5 — products later?** phextron, phext-notepad, qexo and
  holostore are first-party and Rust. A second, product-class box
  (or a phstbox workspace *section*) is a separate decision;
  nothing in this structure precludes it.
- **Q6 — phext-serve's pre-ravel history.** phext-serve lived in
  phext-lattice before the 2026-11-26 relocation to ravel. The
  import carries its ravel-side history (5 commits, 2026-11-26);
  the lattice-side ancestry remains in phext-lattice's own
  imported history, unstitched. Stitching the two is possible
  (replace/graft) and deliberately not done silently.

## 5. The tracing verification

Will's item 7 read "tracing — built a phext-native trace
replacement." Verified 2026-11-27 against the estate: **no such
replacement exists yet.** Searched: wbic16 repos named phext-trace,
phtrace, trace, phext-telemetry, telemetry (none exist); every
member manifest (only phext-mcp names the tracing crate); every
member source tree (no trace/telemetry module); hub working dirs
(`field-traces/` is a set of ereq JSONL logs; `trace8-seed.sh` is a
JavaScript xxhash seed check — neither is a Rust tracing library).
`telemetry.phext` is a phext *record* referenced by the tracing
study task, not code. Conclusion: the phext-native trace
replacement is **still to build**; the study task stands, and
phstbox's only tracing exposure is phext-mcp (see REVIEWS.md).
