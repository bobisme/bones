# Changelog

## v0.26.3 — 2026-12-14

### Added

- **`bn gui` opens the [bones-ui](https://github.com/bobisme/bones-ui)
  desktop app** on the current project. It starts in the background so the
  terminal stays free (`--wait` keeps it attached), and options after `--` go
  to bones-ui. When bones-ui is not installed, it says to run
  `cargo install bones-ui` (bn-3psd).

### Fixed

- **`cargo install bones-cli` builds again.** bones-search accepted any
  `ort` 2.0 release candidate from rc.10, so an install without `--locked`
  picked rc.15, which changed `Session::builder` and failed to compile. `ort`
  is now pinned to rc.13, the version bones is tested with (bn-3psd).

## v0.26.2 — 2026-12-14

### Fixed

- **The 0.26.1 lock files no longer show up in `git status`.** 0.26.1 added
  `.bones/bones.db.lock` and `.bones/bones.db.lock.gate`, but bones only wrote
  `.bones/.gitignore` entries during `bn init` and `bn migrate`, so projects
  made earlier saw both files as untracked. Every write to the projection now
  adds any missing entries, so existing projects fix themselves the next time
  `bn`, the TUI or another bones-core program writes there. Your own lines in
  `.bones/.gitignore` are kept (bn-8uh6).

### Changed

- **`ensure_bones_gitignore` moved from `bones-cli` to `bones-core`**
  (`bones_core::gitignore`), so programs that link `bones-core` share it.

## v0.26.1 — 2026-12-14

A fix release for the projection (`.bones/bones.db`) when several processes
use one project at once, such as `bn`, the TUI, agents and other programs that
link `bones-core`. The event log format and the projection schema (v8) are
unchanged.

### Fixed

- **Writes no longer hide other processes' events.** After a single-event
  write, the projection cursor jumped to the end of the log. An event that
  another process had appended but not yet projected was then never projected,
  so its item was missing until a full rebuild. The writer now catches up from
  its cursor and projects every event it has not seen (bn-1lsg).
- **Readers stop before a torn last line.** Catching up while another process
  is still writing a line could read half a line, mark the projection dirty and
  force a full rebuild. Readers now leave an unterminated last line for the
  next pass (bn-1oan).
- **Fair projection lock.** Writers no longer starve under heavy contention.
  The lock file is now per database (`bones.db.lock`, was `projection.lock`),
  so databases in one directory no longer share a lock (bn-1c0n).
- **Rebuilds work while the database is open (Windows).** A full rebuild now
  clears the projection in place instead of deleting `bones.db`, which failed
  on Windows while a TUI or another `bn` held it open (bn-x6aa).
- **CI passes on all platforms again**: `--all-features` builds, Windows and
  macOS (bn-qse5).

## v0.26.0 — 2026-09-27

This release is a correctness pass on the CRDT and projection layers, driven by
property tests, a deterministic simulator, Kani and Verus. Replicas that hold
the same events now show the same items, whatever order the events arrived in.

**Upgrade note:** the projection schema moves to v8. The first `bn` command
after upgrading rebuilds `.bones/bones.db` from the event log once. The event
log format is unchanged, and old event lines still parse and hash the same.

### Added

- **Verified merge kernels (`bones-verified` crate).** The LWW ordering, the
  lifecycle (epoch/phase) merge and the created/updated timestamp merges are
  now small functions proved correct with [Verus](https://github.com/verus-lang/verus)
  for all inputs. `bones-core` calls them. A plain `cargo build` does not need
  Verus; `just verus` runs the proofs. The crate depends on `vstd`, which adds
  seven crates to the build.
- **Kani proofs** for the binary cache codec (varints, zigzag, timestamp
  deltas, run-length encoding) and for the LWW order. Run them with
  `just kani`; each harness runs in its own memory-capped scope.
- **Projection simulator** in `bones-sim`: seeded multi-replica runs with
  union and rebase pulls, duplicate lines and dropped projections, checking
  that incremental apply matches a full rebuild and that replicas converge.

### Changed

- **Your edits after a pull win, even with a slow clock.** Applying events now
  moves the local clock past the newest one seen (capped at one hour ahead),
  so a write made after pulling gets a later timestamp than what was pulled.
- **LWW ties no longer depend on causal stamps.** Writes are ordered by
  `(wall clock, agent, event hash)` only. The old causal step could make the
  order non-transitive under clock skew, so merges depended on merge order.
- **Interval Tree Clocks are removed.** `bn` no longer writes a stamp file per
  event. New events carry the constant `itc:AQ` in the `itc` column, which is
  kept for format compatibility. Old `.bones/itc/` directories can be deleted.
- **`bn update --description ""` clears the description** (stored as none).
- **Malformed update values are ignored.** An invalid kind, urgency, size or
  parent in an update is no write, instead of failing or writing a default.
  `null` still clears description, size and parent.
- **Compaction snapshots match `bn show`.** Snapshots keep raw link types and a
  separate compact summary, ignore duplicate log lines, and re-running
  `bn compact` no longer adds a new snapshot when nothing changed. Snapshots
  carry a format version (`_format: 3`); older snapshots are regenerated.
- **A link or parent to an item with no events** creates a hidden placeholder
  row instead of failing. It does not appear in lists, search, triage or the
  TUI, and `bn dep add` to that ID still reports it as not found.
- A projection built by a newer `bn` is never written by an older one; it is
  rebuilt at the older binary's schema instead.

### Fixed

- The SQLite projection no longer depends on the order of events in the log:
  per-field winner keys decide every field, set member, reset and redaction.
- Incremental apply no longer resumes at a stale byte offset after a rebase
  pull rewrites the log before the cursor; a prefix digest forces a rebuild.
- `created_at` is correct for items that had events at time 0, such as items
  migrated from beads with dependencies (they showed 1970 before).
- Negative timestamps no longer win every LWW merge.
- A failing event during a full rebuild no longer leaves partial writes.
- Two processes migrating the projection at once no longer trigger a
  spurious rebuild.
- Varint decoding in the binary cache accepts only canonical encodings.
- Link keys can no longer collide when a target ID contains `/`.
- Redacting an event also hides content that a snapshot copied from it.
- Labels containing a NUL character are removed correctly by a label reset.

## v0.25.0 - 2026-08-09

### Added

- **Click-drag text selection in the TUI detail pane.** Because the TUI enables
  mouse capture, the terminal's own selection is bypassed, and the shift-drag
  fallback grabs a raw screen rectangle — borders, the list column, and all.
  Dragging inside the detail pane now selects flowing text, highlights it, and
  copies it to the clipboard on release (`?` lists it under `drag`). Dragging
  past the top or bottom edge scrolls. Text selected across a soft wrap rejoins
  without the viewport's line break, so a wrapped paragraph pastes as a
  paragraph; hard line breaks are preserved.

### Changed

- **The detail pane wraps its own text instead of using `Paragraph::wrap`.**
  Wrapping in the app gives a 1:1 mapping from screen row to cached line, which
  is what makes mouse coordinates resolvable to characters. Two side effects:
  the scroll extent is now exact rather than a `chars / width` estimate that
  mismeasured wide characters and word wrapping, and each frame clones only the
  visible rows instead of the entire detail buffer.

- **The selection highlight uses a theme-stable mid-blue.** It was
  `Color::Blue`, i.e. ANSI slot 4, which the terminal theme remaps; dark themes
  typically render it as a near-black navy that the white selected text
  disappeared into. Indices 16 and up in the 256-color cube are not remapped, so
  `Indexed(25)` (`#005faf`) holds roughly 6.5:1 against white whatever theme is
  loaded. Exposed as `SELECTION_BG` / `SELECTION_FG`.

## v0.24.7 - 2026-08-07

### Fixed

- **Projection no longer loses events skipped mid-batch.** `incremental_apply`
  advanced the projection cursor past events that `project_batch` had skipped on
  error, and `ensure_projection` deleted the dirty marker unconditionally after a
  rebuild. A transiently-skipped `item.create` was therefore dropped for good and
  the item stayed unfindable until someone re-created it. A present dirty marker
  now forces a full rebuild, and the marker is cleared only when that rebuild
  finished with zero projection errors (counts surfaced via `ApplyReport` and
  `RebuildReport`).
- **Manifest integrity survives git merges.** The generated `.bones/.gitattributes`
  applied `events/** merge=union` to `.manifest` files as well as event logs.
  Manifests are single coherent snapshots (`event_count` / `byte_len` /
  `file_hash`); union-merging one duplicates every key and the parser silently
  keeps the last value, mixing fields from two shard states and breaking
  `bn verify`. Both `ensure_bones_gitattributes` (which runs on every command)
  and `bones_core::init()` now emit `events/*.events merge=union` alongside
  `events/*.manifest -merge`, and migrate the legacy over-broad glob in place so
  existing projects self-heal on their next `bn` invocation.
- **`goal:manual` and `goal:auto-close=off` are honored when a child closes.**
  `check_goal_auto_complete` in `bn done` was a second auto-complete path that
  ignored goal policy labels, so closing the last child auto-completed a parent
  that had explicitly opted out of exactly that. It now resolves the parent's
  `GoalPolicy` through the same `goal_policy_override_from_labels` logic used by
  `check_auto_close_with_policy`.
- **Namespaced labels are accepted consistently.** `bn create -l` and
  `bn list --label` rejected the `:` namespace separator that
  `bn bone label add` accepted, so a label like `goal:manual` could be added but
  never created or filtered on. All three paths now share
  `validate::normalize_label` and normalize identically.
- **`bn triage graph --format text` no longer panics.** A clap argument
  collision on `--format` aborted the command instead of rendering the graph.

## v0.24.6 - 2026-05-06

### Added

- **`bn unstart`** — revert a bone from `doing` back to `open`. Closes the
  gap between `bn do` (open → doing) and `bn reopen` (done/archived → open):
  there was no first-class way to walk back a `bn do` when an agent
  abandoned or handed off work mid-flight, and the workaround
  (`bn done` then `bn reopen`) round-tripped through `done` and polluted
  the event log with a spurious closure. `bn unstart <id> [<id>...]`
  emits an `item.move` event with `{"unstart": true}` in extra fields so
  downstream filters can distinguish a true reversion. Available as both
  `bn unstart` and `bn bone unstart`. Rejects `done`/`archived` with a
  hint to use `bn reopen` instead.

## v0.24.5 - 2026-05-06

### Improved

- **`bn next` and `bn triage` now name the bottleneck when parent-blocked
  propagation suppresses every leaf.** Previously, on projects where a chain
  of `goal A blocks goal B` edges fenced off all descendants, `bn next` just
  said "(no unblocked items ready right now)" and agents got stuck. The
  empty-state output now reports how many leaves are suppressed and lists
  the top blocked/punted ancestors driving the suppression. `bn triage`
  gains a "Blocking Ancestors" section between Blocked Hubs and Quick Wins
  with the same data, plus a `parent-blocked-chain` advice line in text
  mode. The propagation rule itself is unchanged.

## v0.24.4 - 2026-04-30

### Fixed

- **Rebuild projection before mutations** — `bn do`, `bn done`, `bn reopen`,
  `bn update`, and `bn archive` now refresh the projection before applying
  state changes, preventing mutations from being applied against a stale
  in-memory view.
- **UTC consistency for shard naming** — `bn init` now uses UTC (matching
  shard rotation and event timestamps) instead of local time. Removes a
  month-boundary inconsistency where init could create a shard named for
  a different month than the one the rotator would select.

## v0.24.3 - 2026-04-28

### Fixed

- **Hardened TUI event writes** — event-writing actions now preserve user
  input and error state more reliably across selection, filtering, and search
  flows.
- **Improved data integrity checks** — import, undo, parser, and reporting
  paths now reject more malformed inputs and surface clearer failures instead
  of silently accepting inconsistent state.
- **Fixed cache and projection edge cases** — binary cache freshness,
  projection dirty-state handling, incremental replay, and triage graph
  construction now handle stale or inconsistent derived data more defensively.
- **Repaired create/block and ITC state handling** — `bn create` block-link
  flows and ITC path state updates now behave correctly in nested and
  multi-event cases.
- **Hardened projection and golden-file tests** — projection selection and
  canonical parser fixtures now fail more predictably when assumptions drift.
- **Anchored triage feedback and compaction locking** — triage support output
  is tied to the selected item, and compaction now respects lock ownership
  more consistently.
- **Made text truncation Unicode-safe** — CLI graph/list rendering, event
  display, validation output, and shard range reads no longer split inside
  multi-byte characters.
- **Validated search threshold configuration** — invalid semantic search
  threshold values are now rejected during config parsing instead of producing
  surprising runtime behavior.
- **Saturated cache range reads** — `CacheReader::read_range` no longer
  overflows in debug builds when passed an extremely large count.

## v0.24.2 - 2026-04-27

### Changed

- **`bn` binary now uses mimalloc by default** — long-running TUI sessions
  on larger corpora were exhibiting RSS bloat (1.3+ GB on glibc) due to
  per-thread arena fragmentation that does not deflate after spikes.
  mimalloc returns freed pages to the OS more aggressively. Selecting
  `jemalloc` or `dhat-heap` at build time still takes precedence, so
  profiling builds continue to work without `--no-default-features`.

### Fixed

- **`bn doctor` now hints at `--fix` for missing-manifest failures** —
  matching the existing UX for `projection_drift` and `stale_symlink`.
  The repair logic was already wired through `verify_repository`'s
  `regenerate_missing` parameter; only the user-facing hint was missing.

## v0.24.1 - 2026-04-26

### Added

- **Chief provider JSON contract** — adds a strict machine-readable JSON
  contract for the chief provider, enabling stable downstream parsing.

### Fixed

- **TUI search now matches bone IDs** — typing a literal ID (e.g.
  `bn-002` or `001`) reliably surfaces the matching bone in the list
  view and the dedicated search view, even when the semantic ranker
  did not surface it. Direct ID matches (exact, prefix, or substring)
  outrank lexical/semantic results.
- **Tier-2 search failures no longer wipe Tier-1 results** in the
  dedicated search view — when semantic refinement errors out, the
  foreground lexical/structural results stay visible instead of being
  replaced by an empty set.
- **Backend search errors are visible by default** — bumped
  `hybrid_search_fast` failure logs from `debug!` to `warn!` so a
  broken FTS/SQLite layer surfaces in default logs.

## v0.24.0 - 2026-04-11

### Extreme performance pass

Measurement-driven performance sweep inspired by techniques from
[fff.nvim](https://github.com/fff-nvim). Every change was benchmarked
before/after with criterion; speculative optimizations were rejected.

**Headline numbers (10k-item corpus, criterion benchmarks):**

| path | before | after | speedup |
|------|--------|-------|---------|
| `bn triage` end-to-end | ~104 ms | ~18 ms | **5.8x** |
| PageRank (full, 10k) | 64.7 ms | 2.53 ms | **25.6x** |
| `bn admin rebuild` (Tier M) | 4.76 s | 2.39 s | **2.0x** |
| `NormalizedGraph::from_raw` (10k) | 39.9 ms | 13.8 ms | **2.9x** |

**What changed:**

- **PageRank CSR inner loop** — rewrote power iteration to use a flat
  CSR (compressed sparse row) adjacency view built once, replacing
  per-iteration petgraph neighbor walks and `.count()` calls. Folded
  dangling-node mass into the teleport term as a single scalar instead
  of an O(n) inner loop per dangling source.
- **Bitset-based transitive reduction** — replaced
  `HashMap<NodeIndex, HashSet<NodeIndex>>` reachability sets with
  `Vec<FixedBitSet>` (one bit per node). Cache-friendly O(n/64) union
  operations instead of hash-set insertions.
- **SQLite bulk-load pragmas for rebuild** — during `bn admin rebuild`,
  set `synchronous=OFF`, `journal_mode=OFF`, `locking_mode=EXCLUSIVE`
  (safe: the DB is throwaway on failure). Disabled FTS5 maintenance
  triggers during bulk insert, then repopulated the FTS5 index in a
  single query at the end.
- **TUI list sort** — switched three sort sites from `sort_by` to
  `sort_unstable_by` (safe because all comparators tiebreak on
  unique `item_id`).
- **Release profile flip** — `[profile.release]` moved from
  `opt-level = "z"` (size) to `opt-level = 3` + `lto = "thin"`.
  Binary grows from 28.9 MB to 34.6 MB (+19.7%), but all the
  above speedups now reach end users instead of being
  benchmark-only.

### New features

- **`mimalloc` allocator option** — `cargo install bones-cli --features
  mimalloc` for a ~2% latency win at the cost of higher RSS. Measured
  and documented in `benches/ALLOCATORS.md`.
- **Triage benchmarks** — new criterion bench suite in `bones-triage`
  covering `NormalizedGraph::from_raw`, `pagerank`, `composite_score`,
  and a composed end-to-end pipeline. Tiered at 1k/10k items.
- **Flamegraph script** — `scripts/flamegraph.sh` wraps `samply record`
  for triage/search/list/rebuild profiling.
- **`[profile.bench]`** — explicit bench profile pinned to opt-level=3
  so criterion numbers are representative of shipped performance.

### Infrastructure

- `benches/BASELINE.md` — captured baseline numbers with SLO targets.
- `benches/ALLOCATORS.md` — system vs mimalloc vs jemalloc A/B data.
- `benches/RELEASE_PROFILE.md` — opt-level trade-off measurements.

## v0.23.3 - 2026-04-07

- Downgraded PageRank incremental fallback warnings to info level.
- Refactored TUI list.rs into focused modules.
- Added Windows CI jobs to GitHub Actions.

## v0.23.2 - 2026-03-22

- `cargo install bones-cli` now just works on Windows — semantic backend is auto-selected per platform via target-specific dependencies. No special flags needed.

## v0.23.1 - 2026-03-22

### Two-tier progressive search in TUI

- TUI search now returns instant results from FTS5/BM25 + structural similarity, then refines with semantic search in a background thread. No more UI blocking during search.
- Search results stay visible while typing — no flash on keystroke.
- Spinning indicator shows when background semantic refinement is in progress.
- Search results display in flat rank order (best match first) instead of being reshuffled by hierarchy.

### Semantic search improvements

- Lowered semantic score thresholds (0.60 → 0.15) so semantic search actually bridges vocabulary gaps (e.g. "authentication" now finds "auth" items).
- Added `--semantic-threshold` flag to `bn search` for experimenting with threshold values.
- Added `hybrid_search_fast()` and `hybrid_search_with_threshold()` to the public API.

### Fixes

- Fixed TUI auto-refresh re-triggering search every 1-2s when a query was active, causing result flashing.

## v0.23.0 - 2026-03-22

### Windows support

- Made `semantic-ort` (ONNX Runtime) an opt-in feature, resolving CRT linking conflicts on Windows (MD vs MT `RuntimeLibrary` mismatch between `ort` and `esaxx-rs`).
- Added `model2vec` embedding backend (`safetensors` + `tokenizers`, no ONNX) for Windows-friendly semantic search with real embeddings.
- Added hash embedder as a zero-dependency semantic baseline — always available regardless of feature flags.
- Added `windows` convenience feature: `cargo install bones-cli --no-default-features --features windows`.
- Backend priority chain: ORT > model2vec > hash embed, with automatic fallback.

### Fixes

- Fixed hardcoded 384-dimension requirement in `knn_search` that rejected non-ORT embedding backends.
- Content hash now includes backend ID, so switching backends triggers re-embedding instead of silently using stale vectors.
- Embedding dimensions are now dynamic per-backend instead of hardcoded to MiniLM's 384.

## v0.22.11 - 2026-03-11

- Added `bn create --from-file <path>` with YAML, JSON, and TOML support for creating one or many bones from structured input files.
- Stopped surfacing goal bones in executable triage recommendations so `bn triage` and `bn next` focus on actionable work items.
