# phstbox — complexity ledger

Measured on aletheia-core, 2026-11-27 (rustc 1.94.0), from the
imported trees and the combined resolve. "Standalone" = each
member's own committed Cargo.lock as imported (libphext-rs and
phext-mcp commit no lock; theirs are the resolutions generated at
import, marked *).

## Per-member

| member | .rs LOC | standalone lock entries | external deps in combined resolve |
|---|---|---|---|
| libphext-rs | 6,995 | 10 * | 2 |
| holo-phext | 1,791 | 13 | 27 |
| sq | 5,160 | 55 | 66 |
| phext-lattice | 35,651 | 218 | 193 |
| phext-serve | 4,712 | 29 | 34 |
| ashfall | 2,062 | 1 | 0 |
| phdoc | 3,962 | 3 | 2 |
| md2phext | 182 | 27 | 26 |
| phext-mcp | 2,153 | 54 * | 53 |
| kgoat | 1,034 | 3 | 2 |
| **sum** | **63,702** | **413** | **405** |

Notes on the combined-resolve column: it counts each member's
external closure *inside the shared resolution*, so it differs
from the standalone lock where unification moved versions (sq:
55 standalone → 66 combined, because the root patch moves its
libphext 0.6.4 → in-tree 0.6.6 with the `binary` feature tree;
phext-lattice: 218 → 193, because its libphext and holo-phext git
pin became in-tree members). LOC is identical before/after —
consolidation moves lockfiles, not source.

## Before / after

| measure | standalone sum | combined phstbox | delta |
|---|---|---|---|
| lockfile package entries | 413 (10 lockfiles) | **272** (1 lockfile) | −141 (−34%) |
| external packages, host resolve graph | 405 (sum of closures) | **229** (union) | −176 (−43%) |
| libphext copies in tree | 7 repos resolving it independently (crates.io 0.6.4 / 0.6.6, git rev af3867c, plus 0.3.3) | **2**: in-tree 0.6.6 (patched, serves 9 of 10 members) + registry 0.3.3 (phext-mcp only, deliberate — DESIGN Q3) | |
| holo-phext copies | 2 git pins (bafed5f) + 1 standalone | **1**: in-tree member at the pinned rev | |
| crate names at >1 version | (per-repo, uncounted across repos) | 17 names / 21 groups (ashfall count, incl. windows-* target variants) | named below |

Remaining multi-version names in the combined lock: bitflags,
cfg-if, cpufeatures, getrandom, hashbrown, itertools, libphext
(deliberate, above), linux-raw-sys, nix, rand, rand_core, rustix,
syn, unicode-width, webpki-roots, windows-sys + windows target
crates. Every one is an inheritance from member trees, not a
consolidation artifact; REVIEWS.md closes the seven Will named.

## ashfall on phstbox

```
ashfall — REPORT MODE
policy: audits.phext — 10 audits passing, 4 failing on record; budget 60
phstbox: direct 30 · transitive 262 · budget 60 · status: FAIL
  [audit-failed-direct] ×4 — xz2 (libphext), tempfile (phext-lattice),
    raw_sync (sq), shared_memory (sq): the four FAIL-audit crates,
    all inherited from members, none introduced by consolidation.
    raw_sync / shared_memory carry recorded exceptions for SQ.
  [budget-exceeded] ×1 — 262 > 60 (see DESIGN §3: the flat budget
    is a per-tool metric; the box is judged union-vs-sum + per-member)
  [duplicate-versions] ×21 groups (above)
  [unaudited-transitive] ×211 — the audit phext's seed pass covered
    the lineage core (14 crates); the long tail of member trees is
    unaudited, which under the doctrine means findings, queued for
    the audit programme — not grandfathered.
```

Full ashfall output: run `ashfall --policy <ashfall>/policy/audits.phext
--exceptions <ashfall>/policy/exceptions.toml .` at the box root.

## Build & test state

- `cargo build --workspace` — **green**, 39.66s on aletheia-core
  (warm registry cache), warnings only.
- `cargo test --workspace --no-fail-fast` — **680 passed, 2 failed**
  across 27 test binaries. Both failures are phext-lattice
  timing-threshold tests (`real_phext::index_real_phext`,
  144ms vs 100ms limit; `e2e_local::local_editor_regression`) and
  **both reproduce in the pristine standalone phext-lattice clone
  on the same host** (135ms; HTTP sample 90ms vs 50ms limit) with
  the hub at ~86°C under load. The workspace run additionally
  shows e2e_local's binary-path assumption (it looks for phext-edit
  under the member's own target/; a workspace puts it at the root)
  — recorded as PATCHES P4. No member test that passes standalone
  fails in the box for a code reason.
