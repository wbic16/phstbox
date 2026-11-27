# The seven reviews — closed against phstbox totals

Will's items 9–17 (2026-11-27), each answered with the combined
box's numbers: who in the box uses the crate, at what versions,
and what its subtree costs the total tree (external crates in its
own transitive closure, host resolve graph). Verdicts:
**phextize** (replace with a phext-native implementation),
**adopt-with-audit** (keep; record/refresh its audit scroll),
**excise** (remove / not needed).

| crate | in phstbox | versions | used by members | subtree cost | verdict |
|---|---|---|---|---|---|
| rand | yes | 0.8.8 + 0.10.4 | phext-lattice, sq (both transitive — no member names it directly) | 28 | adopt-with-audit, converge |
| syn | yes | 2.0.119 + 3.0.10 | holo-phext, phext-drop, phext-lattice, phext-mcp, phext-serve, sq (all via derive/proc-macro deps) | 3 | adopt-with-audit (build-time) |
| chrono | **no** | — | none | 0 | excise (nothing to do) |
| memchr | yes | 2.8.3 | phext-lattice, phext-mcp, phext-serve, sq | 0 | adopt-with-audit |
| getrandom | yes | 0.2.17 + 0.4.3 | phext-lattice (direct, web), sq (transitive) | 21 | adopt-with-audit, converge on 0.4 |
| miniz_oxide | yes | 0.9.1 | phext-lattice only (via flate2) | 2 | adopt-with-audit |
| clap | yes | 4.6.10 | phext-drop (direct, derive), phext-lattice (transitive) | 20 | phextize (minimal CLI core) |

## Per-crate reasoning

- **rand — adopt-with-audit, converge.** Nobody in the box depends
  on rand on purpose; it arrives inside other crates' trees, at two
  major versions, costing a 28-crate subtree. That is an argument
  for version convergence and an audit scroll, not for a rushed
  phextization: the scheduled rand study (tasks.phext) stands for
  the fleet, and inside the box the 0.8 line should fall when sq's
  legacy chain (raw_sync / shared_memory, Will's items 1–2) is
  removed.
- **syn — adopt-with-audit, build-time boundary.** Six members
  reach syn through derive macros (serde_derive, tokio-macros,
  clap_derive, thiserror-impl); its own subtree is 3 crates
  (proc-macro2, quote, unicode-ident) and it never ships in a
  runtime artifact. Two versions (2 + 3) coexist because part of
  the tree has moved to syn 3. The phextization study's
  build-time-only audit boundary is exactly right; phstbox's
  numbers change nothing about it.
- **chrono — excise, by absence.** The combined tools do not use
  chrono at all: zero cost, zero presence. Its 23-tree fleet usage
  lives in other repos; from phstbox's chair there is nothing to
  study, adopt, or remove. (Will's item 3 question lands similarly
  for thiserror — see below.)
- **memchr — adopt-with-audit.** A leaf: one version, four users,
  zero subtree. The cheapest citizen in the box. The phextize
  study (#12) is justified by byte-searching's centrality to phext
  scanning, not by any cost memchr imposes here.
- **getrandom — adopt-with-audit, converge on 0.4.** Two versions:
  phext-lattice names 0.4 directly (web feature); 0.2 rides sq's
  legacy chain. Its 21-crate subtree is mostly platform backends
  shared with rustix/libc consumers. Convergence should follow the
  sq removals; the leaf-shaped phextize study (#13) remains the
  long-term answer.
- **miniz_oxide — adopt-with-audit.** One member, one path
  (flate2), 3 crates total cost to the box (itself + adler2 +
  simd-adler32 class). DEFLATE phextization (#16) is a fleet /
  archive question; phstbox's numbers make it the lowest-urgency
  of the seven.
- **clap — phextize (minimal CLI core).** The one review where the
  box's own numbers argue for replacement: phext-drop is a
  182-line tool carrying a 26-crate combined closure, ~20 of them
  clap's tree (clap + clap_builder + clap_derive + the syn stack
  beneath). ashfall — a member of this box — already ships a
  hand-rolled std-only parser as the working proof of the pattern.
  Until the minimal core exists: adopt-with-audit.

## Context items (Will's 1–8, as they land in the box)

- **thiserror (item 3 — "are we using it directly?"):** In the
  combined box, exactly one member uses thiserror, directly:
  phext-mcp (2.0.21, subtree 5). No core tool — libphext, sq,
  phext-lattice, phext-serve, ashfall, phdoc, kgoat — uses it at
  all. Exiling it costs one stale member's error types, nothing
  more; its fate rides DESIGN Q3.
- **tracing (item 7):** the phext-native replacement does not
  exist yet (DESIGN §5). The box's whole tracing exposure is
  phext-mcp: tracing 0.1.44 + tracing-subscriber (25-crate
  subtree). Building the replacement clears both, via the same
  member decision as thiserror.
- **raw_sync / shared_memory (items 1–2):** present only in sq,
  audit-FAIL on record with exceptions; their removal is already
  directed and will shrink sq's closure and likely take rand 0.8
  and getrandom 0.2 out of the box with them.
- **libc (item 5, keep) / futures (item 6, likely ok) / sha2,
  uuid, bytes (items 8, 14, 15, approved):** consistent with the
  box's numbers — libc underlies the platform layer throughout;
  futures does not appear in the combined tree at all (tokio
  covers the members' async needs); sha2 is phext-lattice's
  (web); bytes arrives transitively at a single version (1.12.2,
  tokio's stack); uuid does not appear in the combined tree at all.
