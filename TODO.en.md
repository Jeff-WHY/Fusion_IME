# Development tasks and acceptance log

[繁體中文](TODO.md) · **English**

[TODO.md](TODO.md) is the authoritative progress log. This translation uses the same task IDs. [Product priorities](keyboard_requirements.en.md) are not implementation order. See [architecture](DEVELOPMENT.en.md).

**[R7](#r7) insert-only trial tested. Vocabulary and stem replacements remain open. D1 physical checks for Codex, mouse and Shift remain open.** For “continue with the next item”, take only the first unchecked task with satisfied dependencies. For a named milestone, follow dependencies through its endpoint. A documentation review does not authorize implementation, installation, deployment or desktop changes.

2026-12-31 · Core `6c88c16`: clean checkout 62 offline passes, 12 skipped; `D=data` full built-in and Aspell 74 each. Stage reports below are historical; desktop commands require the Linux branch.
2026-12-31 · Linux `7db37c4`: clean clone 62 offline passes, 12 skipped; 74 full built-in, 13 portable CLI replays passed. `desktop/package.sh` built d2.6. Option B commands below passed six isolated IBus groups (18/6/2/2/2/2; three additional skips in normal), four GTK groups (384 R7 operations) and recovery. No installation; fmt/Clippy components unavailable for this rerun. Next: Ubuntu daily desktop acceptance.


## Existing evidence, not engine acceptance

- [x] R0 Public baseline: `research/probe.py` verifies SHA-256 for seven files. [Results](research/results.txt) · [Reproduction](research/README.en.md#reproduction-and-next-steps). Text only; no Rust, desktop or performance evidence from this probe.

## Phase 1A.1 · Offline exact queries (A1 → A5)

Rust, fixtures and explicitly supplied public data directories only. Default Rust tests must not require downloads, full dictionaries, private history, Python or desktop services. No fuzzy matching, segmentation, English, real memory or platform integration here.

- [x] **A1 · Minimal testable Rust core.** Root Cargo package, lockfile and verified toolchain settings. Separate library and CLI. Implement [candidate types, registry and query interface](keyboard_requirements.en.md#provider-contract). Allow injected policy and path metadata without a full parser. Use doubles: query when enabled, skip disabled or `can_handle=false`, reset without residue. Zero providers returns empty without crashing. Deliver an offline command and output. Stop here for A1 alone, without production tables or platform dependencies.
- [x] **A2 · Load and merge tables.** Requires A1. Use [manifest](research/sources.tsv) rows for `cj3.txt` and `Cangjie5_HK.txt`, first column as local filename. Verify digests. Preserve order, sources, annotations, aliases, literal `z` and U+3000 for `zxaa`. Test missing files, digest mismatch, malformed rows, duplicate codes and alternative codes. Compare every full-data column to R0. See [formats](research/README.en.md).
- [x] **A3 · Exact lookup and explainable ranking.** Requires A2. Add `rime-essay_essay.txt` and `OpenCC_TSCharacters.txt`. Default conversion needs no reverse, English or Jyutping files. Verify classification evidence and unknown handling separately for hard filtering. Implement `query <code> --explain`, document paths and reproducible commands. Check raw sets before conversion and stable ordering. Text settings for conversion, Simplified ban and reservation. Test C1–C3 and A3 portions of P1–P3. No English gaps. Test incompatible formats and safe rebuild if persisting indices.
- [x] **A4 · Equal-length wildcards.** Requires A3. Support initial, middle, final, consecutive and all-unknown `z`. Preserve literal and wildcard paths separately with complete exact retrieval. Test C4–C5 and wildcard P3. Exclude `≈` and derived forms from exact counts.
- [x] **A5 · Integration and measurements.** Requires A4. Replay 1A cases C1–C5 and P1–P3 on fixtures and pinned full data. Measure optimized cold start, warm single-query P99, RAM and disk. Record environment, sample counts and commands. Without full data report fixture success only. Not platform key-to-screen latency.

### Chinese test reference

Full counts apply only to [pinned versions](research/sources.tsv). Count raw literal and wildcard sets separately before variants, approximations and other sources. Evaluate C1–C6 top-five positions after default policy. Never hardcode examples.

| ID | Input | Expected |
|---|---|---|
| C1 | `mwyl`, `mwsl`, `ab` | 面 from 3 and 5 respectively; one 明 with both sources |
| C2 | `wirm`, `wmgi` | First raw 國 and 㽣, 國 first and 国 in top five. Second 国 first, no reverse 國 |
| C3 | `zxaa`, `anmk`, `abmk` | Raw U+3000, 𨳨 and no single character respectively. No segmentation required at A3 |
| C4 | `zb`, `azc`, `bkzzf` | 62, 7, 9 distinct equal-length wildcard forms excluding literal z. Ten extra literal symbols for `zb`. Top five for `zb` and `bkzzf` respectively: `= 明 日月 (AB)` and `= 鷄 月大竹日火 (BKHAF)` |
| C5 | Fixture only: `ab` 明, `aa` 昌, `bkhaf` 鷄, `za` quote | `az` and `zz` wildcard sets both 明 and 昌, no length changes. `za` allows literal quote and wildcard 昌. No full hint on `ab` |
| C6 | `abmk`, `anmk`, `gi` from A6 | Both first inputs find 明天 without masking 𨳨. `gi` gives 去. Verify complete 明天去 at offline replay stage |

## Phase 1A.2 → 1B · Chinese tolerance, then English

- [x] **A6 · Chinese tolerance and segmentation.** Requires A5. Add HK vocabulary from `rime-cantonese_jyut6ping3.words.dict.yaml`, not Jyutping controls. Prioritize two-to-four-character words without truncating longer input. Test C6, short codes and `≈` with one wrong known position. Preserve C4 raw recall. Reserve P6 code overrides. Remeasure P99 and separate recall from top-five hits.
- [x] **B1 · Offline key state machine.** Requires A6. Address [open decisions](DEVELOPMENT.en.md#4-open-decisions) first. Replay composition, cancellation, cursor, 5→6→7→8 and 6→5, Tab/Space/digits/Enter. Fake frontend counts commits and learning without history. Support partial selection and optional callbacks. Test composition branches of P9 and P11.
- [x] **B2 · English option C and shared ranking.** Requires B1. Check library and data licenses. Integrate exact, completion, correction and case. Keep Chinese usable without English. Complete configuration, triggers, calibration, overlap deduplication, reservations and stable paging. Run [mixed cases](keyboard_requirements.en.md#prototype-acceptance-cases). Add manual weights, optional reverse generation and conditional rules. Test reverse P1, P4–P7 and P9. Freeze mixed replay baseline.
- [x] **B2.1 · Native portable CLI.** Verify Linux PowerShell 7 and Windows x64 PowerShell 5.1/7 separately in isolated runners. Download seven pinned files, reject corrupt data, replay packaged CLI and run full tests. No Windows TSF or desktop integration. [Guide](TESTING.en.md).
- [x] **B3 · Extension boundary.** Requires B2. Add only test provider, registration and settings. Run [mock acceptance](keyboard_requirements.en.md#mock-third-provider-acceptance) and P8. If core changes are needed, record failure, fix B2, rebuild baseline and retest independently. No Pinyin downloads.

## D1.1 · Correction checklist for the A1–D1 maintainer

2026-12-29 · [Feedback](RANKING_FEEDBACK.en.md) · [Fusion proposal](FUSION_ARCHITECTURE.en.md) · [Requirements](keyboard_requirements.en.md). **Goal: the same keys produce consistent, reversible, explainable results in the core and on the desktop.** Do not redo A1–B3. D1 has an isolated prototype, not physical acceptance; option A permits the parallel D2 pilot. Prioritize everyday typing before expanding prediction without changing existing milestone status.

### D1.1 code boundaries (part of 0–5, not a separate refactor)

Reuse `Provider`, `Registry` and `Path` in `src/lib.rs`. Language scopes output; providers decode input. Shape-based and phonetic are method families, not two mandatory runtime stages. `script` describes the writing system, not the method. Extract tested Rust modules for concrete fixes if useful; do not scaffold empty directories, new processes or a second registry.

| Fix | Responsibility | Extra D1.1-5 checks using the mock Chinese provider in `tests/third.rs` |
|---|---|---|
| R1 | Cangjie supplies full-code evidence; `src/policy.rs` applies this priority only to Cangjie paths during merging | Give another `zh` provider a full-code character and a split phrase. With fixed raw scores and configuration, its independent scores and relative order must not change. Mixed positions may change. |
| R3 | Filter by language in `src/session.rs` before lookup and check `Path.language` again on receipt | With uppercase present, neither Cangjie nor the other Chinese-only provider gets additional `query` calls. Both resume after removing the last uppercase letter. Do not test only `provider_id == "cangjie"`. |
| R2, R5 | Shared composition and commit logic owns undo and automatic spaces; the platform executes only verifiable safe edits | Undo a partial mock selection too. Cancellation writes no memory; final commit is not duplicated. No desktop branching on Cangjie codes or provider names. |

### Order and acceptance criteria

- [x] **D1.1-0 · Align specifications and failing cases first.** Reproduce each issue with a fixed fixture before editing its module. R1 proposes default ranking; R3 supersedes the no-capitalization-switch rule; R5 changes only the punctuation exception to no space retraction. Align both languages of the requirements and README, existing tests and examples before accepting the new behavior. Document R2 under partial selection. Feedback is not implementation. Clarify undo after editing a remainder, ambiguous quotes and Chinese punctuation input routes; do not invent shortcuts.
- [x] **D1.1-1 · R1, full-code character priority (A3/A6/B2).** `src/policy.rs` currently gives a four-key phrase 900 versus 800 for a character. With defaults and no history, prioritize a direct single Cangjie character (`Literal`, full consumption, not derived) over a two-character split of the same input. Do not globally weaken frequency or boost all characters. `phqm` must lead with 性 and retain 心生; add another synthetic high-frequency collision to prevent hardcoding. Keep 明天 for `abmk` without promoting prefix 明; retain 𨳨 and corrected 明天 for `anmk`. Check wildcard, English reservation, Simplified ban, pins and stable pagination. Show priority reasons and provenance in `--explain`.
- [x] **D1.1-2 · R2, reversible partial selection (B1/B3/D1).** `src/session.rs` previously drained the prefix and called `on_select` immediately. Use a composition-local undo stack for raw codes, selected segments, cursor and selection position. Requery on restoration and invalidate stale candidates. `cangjie Tab` → `[金門]gjie` (brackets illustrative, still preedit) → Backspace restores `cangjie` and candidates → another gives `cangji`. Test two successive undos, Esc cancelling everything, focus loss and reset. No commit or learning on undo; audit callback side effects, defer if needed and notify only surviving winning paths once each. Count in `tests/mixed.rs` and `tests/third.rs`; verify desktop preedit and cursor.
- [x] **D1.1-3 · R3, uppercase means English only (B2/D1).** Inspect unconfirmed original text in `Session` before querying and before `src/chinese.rs` lowercases it. Apply the same restriction to late results, independent of Caps Lock and pagination. No Chinese on any page for `Cangjie`, `iPhone`, `USB`, `Zb`, `bkZZf`, even if English is disabled or empty. Enter preserves case. Keep wildcard support for `zb`, `bkzzf`. Test mid-string insertion, removal of the last uppercase letter, caches and stale selections. Prove Chinese providers were not called using a mock.
- [x] **D1.1-4 · R5, punctuation and safe commits (B1/D1).** Track ownership of the automatic English space in core and mock frontend first, then connect `desktop/bridge.rs` and `desktop/ibus.c`. The current interface emits commit strings and forwards only ASCII as ordinary printable input to the core. Verify actual punctuation events and application surrounding-text support. Adjust only a proven adjacent engine space in the same field with unchanged cursor and no selection. For manual spaces, movement, focus changes, reset, private fields or insufficient evidence, never delete text, swallow or duplicate keys. Never request private context. Record unsupported clients as degraded, not full passes.
  - Cover Tab, Space, numbers and other English selection paths. `␠` means one space, cursor at end: `hello␠` + `,` → `hello,␠`; `Really␠` + `?!` → `Really?!␠`; `firmware␠` + `，版本` → `firmware，版本`. Ordinary Chinese still yields `更新firmware␠版本`. No extra space for `、，。「」`. Unselected `ab.` and `ab6` still send raw text first.
  - Replay the entire R5 table, line starts, adjacent punctuation, `He said "hello" yesterday.`, `Hello (world) again.`, `don't` and `Jeff's`. Preserve punctuation order and check final text, cursor, commit and learning counts, not just string replacements.
- [x] **D1.1-5 · Integration (requires 1–4).** Run the commands below and the D1 isolated suite on this page. Extend `desktop/test_bus.py` and real-field checks in `desktop/test_gtk.py`; run memory off and on with temporary data only. Check applicable P8–P11 branches, cancellation and recovery. Compare long uppercase and rapid Backspace P99 latency against same-environment baselines. Record before/after results, gaps and blockers by ID. Do not check off D1 for isolated passes. Physical Ubuntu 24.04/26.04 GNOME Wayland, four corners, 125%/150%, dual keyboards, F13–F20, shortcuts and client-specific punctuation fallback remain separate checks.

### Architecture gaps and later scope

- [ ] **D2-R4 · Next word, not a D1.1 blocker.** `src/recent.rs` / `tests/recent.rs`: separate public, learned and no-credible-result (hide) cases. `hello → world` is only a demo. After English selection, Tab picks first, Shift+digits preserve symbols after English, Space and numbers stay literal. Movement and focus changes clear stale predictions. Check R5 spacing, P9–P10, clearing and restart without private history.
- [x] **F-pre · Fusion foundations.** See [fixture coverage](tests/fusion.rs) and the handoff below. Physical D1 remains open.
  - [x] **F-pre-A · Shared vocabulary.** Shared text, frequencies, provenance and form evidence, independent code indexes. Missing Cangjie codes do not remove vocabulary.
  - [x] **F-pre-B · Scoped preferences and history.** Global compatibility, scoped path filters, winner-only pins and versioned history. No legacy migration.

### Before fixes and reproduction

2026-12-29 · Local offline suite: 18 passed, 9 ignored. Seven public files, default CLI: `phqm` 心生 1007 > 性 946; `abmk` and `anmk` lead with 明天; `Zb` still returns 有; R2 Backspace leaves 金門 selected with `gji`. Full suite, IBus and physical tests not rerun here. CLI `:keys` rejects `,`; R5 needs frontend testing. Existing D1/D2 records are prior baselines.

```bash
cargo test --locked --offline
cargo build --release --locked --offline
for q in phqm abmk anmk cangjie Zb; do
  target/release/keyboard query "$q" --data data --explain
done
printf ':keys cangjie Tab Backspace\n:q\n' | target/release/keyboard interactive --data data
```

## RC1–RC3 · Trial ranking

Separate from A-stage C1–C3. [Option C and confidence](RANKING_FEEDBACK.en.md) · [Requirements](keyboard_requirements.en.md). Do not replace the D1 physical gate or rewrite frozen B2 ranks.

- [ ] **RC1** Test full-code coverage and persistent Shift with fixture confidence tiers first. Check top-two stability, fallback, modifiers, focus, logout, pins, reservations and R3/R5. Compare `anmk` against the old baseline explicitly.
- [ ] **RC2** Calibrate E1–E6 on held-out data, compare Q1-B/C and Q2-B with/without bounded English weight. Record false promotions, recall, abstention, top-five, latency and explanations. Repeat RC1 with real English evidence before acceptance.
- [ ] **RC3** Compare context and history against a fresh profile only in unprotected positions. Verify no mode drift or protected-slot regressions. R4 remains separate.

## Beyond Phase 1

- [ ] **D1 · IBus frontend.** Requires B3. Isolate first; do not replace active keyboard. Verify focus, cancellation, horizontal layout at four corners, shortcuts, dual keyboards, recovery and [two-release compatibility](research/runtime.en.md). Start in-process, leave an IPC boundary and compare using identical events.
- [ ] **D2 · Next word and recent memory.** Requires D1. Separate public prediction, recent pairs and panel. Test fresh and learned fixtures, restart, clearing, sensitive-field isolation, prediction keys and P9–P10. Cold-start model and license undecided.
- [ ] **D3 · Independent dictation.** Requires D1, independent of D2. Commit once per utterance. Check cancellation, focus, no learning and voice P11. No long-term personalization prerequisite or default microphone activation.
- [ ] **Windows TSF**: thin DLL + separate Rust engine. Lab controls are not system acceptance. See [handoff](GIT_WORKFLOW.en.md).
- [ ] **Separate later projects:** long-term personalization, manual alias file, other languages, dial/HID and grammar. Before release check [redistribution](research/README.en.md#5-licensing-and-maintenance) and exclude private data.

## Policy matrix

P1–P8 and composition branches of P9 and P11 passed. Verify [policy](keyboard_requirements.en.md#candidate-policy-layer) by stage, not with another engine. Use identical binaries, fixtures and initial scores. Change settings individually, replay and restore. Compare text, order, sources and actions on every page. Only equate “not generated” with “not displayed” absent independent hits.

| ID / stage | Action | Required observation |
|---|---|---|
| P1 / A3, B2 | Replay C2 at default, forward off, restored | Derived 国 disappears and returns for `wirm`; direct 国 remains for `wmgi`, no reverse 國. No rebuild. B2 explicitly enable reverse on fixture: add 國 without recursion, then restore |
| P2 / A3 | `儘 → 尽／侭` and shared forms | Only unique clear mappings by default. No arbitrary first choice or shared duplicates. Explain sources |
| P3 / A3, A4 | Ban Simplified; `wirm`, `wmgi`, `ab`, `mwyl`, `zmgi`, 中国 test | No 国 or containing phrases. Keep 明 and 面. Raw `zmgi` includes 国, visible set excludes it. Empty if none eligible |
| P4 / B2 | `wirm` fixture: direct 國 first, demote derived 国 to natural sixth behind four more valid items | Reservation brings 国 into first five; off leaves sixth, ban removes on all pages. Other five fill. Higher score can naturally reach top five without reservation |
| P5 / B2 | Change only language, form, provider, match type or term weight in turn | Compare two distinguishable items and score reasons each time. Unrelated scores unchanged. Demotion not filtering. No duplicate boost |
| P6 / B2 | Boost only `anmk` 明天, hide only `wirm` 国, try pinning hidden item | Unchanged `abmk` 明天 and `wmgi` 国. Hide wins. No invented matches, code or learning changes |
| P7 / B2 | Start 甲乙丙丁戊己, pin 丙 then 丁 to 2, then hide 丙. Test invalid position and fully pinned first five with reservation | Provisional: 甲丙乙丁戊己 then 甲丁乙戊己. No holes or displaced pins. Banned item cannot be pinned even at highest weight |
| P8 / B3 | `ab` overlap plus direct mock `wirm` → 国. Disable conversion, mock, ban Simplified or hide that pair | One item with provenance, one winning callback. Independent 国 survives conversion off until mock disabled. Ban or hide blocks all identical paths |
| P9 / B1, B2, D2 | Inject policy revision, replay stale selection and late response without hot reload. Disable a provider, language, English reservation or everything separately | No stale callbacks, commits or learning. Other enabled providers work; banned language never returns via prediction or other sources. English can rank naturally. Refill from later pages. All off passes keys through. Diagnose invalid settings atomically |
| P10 / D2 | Temporary history: high-scoring 国, shared forms, pairs and aliases. Ban, restart, check composition/prediction/recents, restore. Test `wirm` hide separately | No revival or panel Enter selection of banned terms. No code-specific hide without query. Aliases, contents and counts unchanged; restore original data. Private mode never reads, writes or displays history |
| P11 / B1, D3 | With ban, compose `WiRm` then Enter; simulate dictation 中国 test | Commit `WiRm` and `中国 test` unchanged once each, without spacing or learning. Cancelled or unfocused voice never commits |

## Handoff rules

Record reproducible commands, results and limitations before checking an item and updating the next task. Untested, blocked or documentation-only work is not acceptance. With Cargo run `cargo fmt --check`, `cargo test --locked --offline` and, when available, `cargo clippy --locked --offline --all-targets -- -D warnings`. Report missing tools or dependencies instead of changing the system. Explain baseline changes; never overwrite expectations with new output.

| Item | Verification and limits |
|---|---|
| R0 | 2026-12-28: compared `python3 research/probe.py "$D"` with [results.txt](research/results.txt). After U+3000 correction, union 139,221 pairs. Seven pinned inputs only. |
| Docs | 2026-12-28: checked seven bilingual pairs and 143 local links including section anchors. `git diff --check` passed. Documentation only; no milestone change. |
| A1 | Offline suite below: registry, reset, CLI; 7 passed, 4 data tests skipped. |
| A2 | Full suite: CJ3 116455/102544/524/0, CJ5 132441/103602/1524/0, union 139221/103943/1949/0 (pairs/glyphs/literal-z pairs/long). R0 matches; all pairs checked against reverse index. |
| A3 | C1–C3, P1–P3 (1A), config and explanation passed. No disk index. |
| A4 | C4: 62/7/9 distinct hits, plus 10 literal `zb` symbols. C5 four-row fixture, P3 wildcard and exhaustive all-unknown paths passed. |
| A5 | Full suite: 11 passed including CLI. Format and Clippy passed. [Measured data](research/a5.txt). Stop before A6. |
| A6 | C6, short codes, HK words, partial input, C4 exact sets and one wrong known root. Chinese-only recall 9/9, top five 8/9. |
| B1 | Simulated arrows, page boundaries, commits, focus, callbacks, stale revisions, P9/P11 composition and mock prediction keys passed. No history or voice. |
| B2 | P1 reverse, P4–P7, P9, mixed replay and missing frequency file passed. Stop before B3. |
| B2.1 | 2026-12-29 · [Native CI for 2e48932](https://github.com/Jeff-WHY/Fusion_IME/actions/runs/52346289901): Ubuntu 24.04 pwsh 7.6.10, Windows Server 2022 PowerShell 5.1.20348.6016 and pwsh 7.6.11 passed independently. See below. |
| B3 | 2026-12-29: [third provider](tests/third.rs), 4/4 including P8. Registered fixture only; no B2 edits required. Disabling restores all 30 B2 snapshots, target ranks and Tab events. |
| D1 | In progress. Isolated tests below do not replace real dual-release and hardware checks. Option A allows D2 in parallel. |

## A5 baseline

2026-12-28 · Ubuntu 24.04.5 x86_64, Ryzen 5 5500U, Rust 1.100.0, release, zero Cargo dependencies. Use Bash from the root with the five [CLI inputs](DEVELOPMENT.en.md). This machine used existing local rustfmt and Clippy 1.100 tool binaries; use matching tools on PATH.

```bash
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline
D=data cargo test --release --locked --offline -- --include-ignored --nocapture
( export CARGO_TARGET_DIR=$(mktemp -d); for i in 1 2; do /usr/bin/time -f '%e s' cargo build --release --locked --offline; done )
cargo build --release --locked --offline --bin keyboard --example baseline
wc -c data/* target/release/keyboard
for i in {1..10}; do target/release/examples/baseline data cold; done
/usr/bin/time -f 'max RSS %M KiB' target/release/examples/baseline data
```

Clean/no-change builds: 1.08/0.01 s. CLI 665,264 bytes; five files 8,854,341 bytes (ST 36,038 optional). Ten fresh processes from main through hashes, in-memory indexing and first `wirm`: median 218.19 ms, range 212.41–226.33 ms; OS caches not flushed. Warm RSS/PSS 72,428/70,714 KiB, peak RSS including stress 140,348 KiB.

One warmup per code, then 10,000 calls each, nearest-rank P99 to full ranked results, excluding output and result disposal: `wirm` 2.445 µs, `zb` 43.441 µs, `bkzzf` 22.349 µs, `zz` 1.488 ms. Separate stress `zzzzz` (100 calls, 52,665 outputs) 87.618 ms: above the provisional 50 ms budget. Not key-to-screen latency or a resident soak test. Raw columns: code, visible count, trials, ns P50/P95/P99/max.

Classification v1: pinned OpenCC ST self-mappings and [reviewed shared data](research/shared.txt) from the requirements are shared. Other ST keys require a TS return mapping to count as Simplified-only. Remaining TS keys are shared if self-inclusive, otherwise Traditional. Han-range leftovers are unknown and retained. Full dictionary: Traditional 3,197, Simplified 3,801, shared 1,147, non-Han by range 5,241, unknown 90,557. This heuristic is not comprehensive linguistic classification. No reverse generation.

## B2 replay

2026-12-28, same machine as A5, all seven [pinned files](research/sources.tsv). A5 numbers are historical, not expected output from the updated ranker. Format and Clippy passed; 13 offline tests, 20 including full data. [Frozen cases](research/b2.tsv): code, target, observed rank (one per target, not per unique code). Recall 30/30, first 23/30, top five 29/30. `bkzzg` → `≈ 鷄` ranked tenth, one page forward. This is a regression set, not general accuracy.

[Timing](research/b2-times.txt): stage, code, ns P50/P95/P99/max. One warmup then 1,000 full session replacements per code, first with English disabled, then mixed. Highest P99 among 11 inputs: 0.279 ms Chinese, 0.728 ms mixed. Includes synchronous worker replies, not drawing, startup or the A5 five-Z stress case. No desktop latency or timeout guarantee.

Local package notices checked under `/usr/share/doc`: GNU Aspell 0.60.8.1-1build1 (LGPL-2.1+), aspell-en 2020.12.07-0-1 (SCOWL/Ispell notices). Existing C++ engine via pipe, no new native binding. SymSpell frequencies use Google Books Ngram and SCOWL; local testing only, no redistribution clearance. Hong Kong vocabulary from CanCLID via rime-cantonese (CC BY 4.0), word surfaces only. See [data notes](research/README.en.md#5-licensing-and-maintenance). Different dictionary versions may change rankings. Full replay needs these tools; default fixture tests do not.

```bash
cargo test --locked --offline
D=data cargo test --release --locked --offline -- --include-ignored --nocapture
cargo run --locked --offline --release --example mixed -- data
```

2026-12-28 · B2 long-input follow-up: rerun the above suites (14 offline, 21 full). `neccessay`, `neccessary`, `funciotnal` now rank necessary / necessary / functional first without single-character Cangjie hits. All 30 frozen ranks unchanged. Timings above predate this adjustment.

## B2.1 portable CLI

Use the [tester guide](TESTING.en.md) for initial setup; run `cargo fetch --locked` before offline Cargo commands. Re-run the [workflow](.github/workflows/portable.yml) on `codex/testing-b2` for three disposable jobs. Each runs `tests/download.py` with its own extracted package, temporary home and caches, Unicode and spaces in paths, and native `-NoProfile -NonInteractive -File`. Seven pinned downloads, independent SHA-256 checks, unchanged reruns, preserved corrupt files and failed download cleanup passed. `tests/portable.py` checked 13 queries/replays and Windows also exercised `Start.cmd` with a missing file. All 21 full tests passed in each job without Aspell and locally on Linux with and without Aspell. ZIP contents and GitHub digests verified. No Wine, TSF, desktop double-click, SmartScreen or managed-device policy tests. A5/B2 timings predate the RustCrypto dependency and built-in correction changes.

## D1 isolated tests

2026-12-29 · Ubuntu 24.04.5 amd64, IBus 1.5.29, GNOME Shell 46, GTK 3. Use the seven local public files. Build headers only: if absent, download into `target` as below, without installing packages. Already installed headers: skip downloads and use `SDK=/usr desktop/build.sh`. Tests need existing system GI, GNOME Shell, IBus, D-Bus and private socket permission. Never run the private inner commands separately.

```bash
mkdir -p target/d1-sdk
(cd target/d1-sdk && apt download libibus-1.0-dev libglib2.0-dev)
for f in target/d1-sdk/*.deb; do dpkg-deb -x "$f" target/d1-sdk; done
desktop/build.sh
cargo test --locked --offline
D=data cargo test --release --locked --offline -- --include-ignored
desktop/isolated.sh /usr/bin/python3 desktop/test_bus.py
desktop/gtk-test.sh
desktop/isolated.sh /usr/bin/python3 desktop/test_recovery.py
```

- [IBus](desktop/test_bus.py): 13/13. Fifth `z` P99 137.348 → 1.385 ms (100 rounds each; final build prewarms and disables Aspell). Final typical keys P99 1.720 ms (118), rapid backspace 1.139 ms (128), highest group P99 4.322 ms (`zz`). Includes synchronous bus calls and pending signals, not display. Warm engine RSS/PSS 238252/231471 KiB, not whole desktop. Not a long soak or uppercase stress result.
- [GTK](desktop/test_gtk.py): private headless Wayland, virtual keys, two real entry widgets. Corrected `ab.` and `ab6` ordering. Focus, cancellation, five bursts, editing, shortcuts, Chinese and English passed. [Recovery](desktop/test_recovery.py): isolated worker killed mid-composition, passthrough after 33.7 ms, explicit restart and one 明 within 1.14 s (one sample; not automatic restart).
- **Not passed yet:** verify real 24.04 and 26.04 GNOME/Wayland, visible panel at all corners, 125%/150% scaling, actual dual keyboards, F13–F20 and desktop shortcuts. Unbound keys pass through in bus tests only. No system input method changes. Deferred under option A.

## 2026-12-29 · Option A, D2 preview

[Install](DEVELOPMENT.en.md). Run `desktop/test-install.sh` and `desktop/test-install.sh memory` in separate temporary homes with private IBus and relocated package paths. Test discovery, auto-launch, the D1 suite, public suggestions, recent selection, private field bypass and clearing; `cargo test --locked --offline --test recent` checks restart and policy changes. Not a live installation. Disabled by default for this trial. Public continuations use essay suffixes and four fixed demo pairs, not a general next-word model. Cross-language calibration, wider quality tests and physical D1 checks remain.

## D1.1 · 2026-12-29 · automated acceptance only

- 0–1: reproduced top-two inversion and synthetic collision. `phqm` now 性 946 > 心生 945 (formerly 1007); only matching Cangjie split paths capped. `abmk` and `anmk`, aliases, overrides, mock scores, P8 and all 30 B2 targets passed.
- 2–3: `cangjie Tab Backspace` previously left 金門 + `gji`, now restores `cangjie`, cursor 7. Two-level rollback, callback counts, cancellation and stale replies checked. `Zb` previously returned 84 items including 明; now no Chinese. Lowercase wildcard remains. Supersedes previous uppercase examples.
- 4: GTK reproduced `hello ,` before the change, now `hello, `; tested punctuation sequences, quotes, parentheses, apostrophes, manual spaces and mixed text in both modes. Chinese comma via IBus Unicode key and simulated surrounding text; other Chinese punctuation via Rust. Unsupported clients keep the space and pass the key. Not a guarantee for clients reporting stale context.
- 5: format, Clippy, 27 offline passes (9 skipped), 36 full passes each with and without Aspell. Packaged IBus: 15 normal + 3 memory tests, both GTK runs passed. Isolated recovery 33.9 ms to passthrough, explicit restart 1.136 s total. Package `0.1.0~d2.2`, no live install. D1 hardware checklist below remains open; R4 and F-pre deferred.
- Same machine, release desktop Session, built-in English, fixed dictionaries, one startup per revision (no cache flush): 965 → 1000 ms; RSS 218948 → 218940 KiB. 100 cycles per string, per-key P99 input/backspace in ms: Q×128 0.446/0.448 → 0.446/0.445; `zzzzz` 1.681/1.694 → 1.974/2.139; `phqm` 0.115/0.103 → 0.101/0.087; `cangjie` 0.229/0.172 → 0.184/0.167. New normal IBus uppercase/backspace 1.745/1.492 ms (128 each), excluding rendering. No cross-run significance claim.

```bash
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline
D=data cargo test --release --locked --offline -- --include-ignored
D=data KEYBOARD_NO_ASPELL=1 cargo test --release --locked --offline -- --include-ignored
KEYBOARD_NO_ASPELL=1 cargo run --release --locked --offline --example d11
desktop/package.sh
desktop/test-install.sh
desktop/test-install.sh memory
desktop/gtk-test.sh
desktop/gtk-test.sh --memory
desktop/isolated.sh /usr/bin/python3 desktop/test_recovery.py
```

## 2026-12-30 · RC-v1, R3.1, R5.1, R6

Owner reports other routine behavior seems fine, not blanket physical acceptance. Codex spacing failed; F13–20 and Ubuntu 26.04 untested. R3.1 passed GTK including USB, STM32, FPGA, GPIO_PIN. Shift toggled 下/my; mode retained across composition and blur in one engine, not tested across logout. Mouse page two and prediction slot two passed via isolated panel. No application-specific workaround. Deferred GTK replay passed all four reported sequences, not actual Codex. Check movement and shortcuts in real clients. Keep RC1–3 open for user validation and larger calibration; R4 and F-pre unchanged.

Rust 33 offline, 43 full with or without Aspell. Full-code default coverage 110915/110915 distinct non-z codes. New [baseline](research/rc1.tsv) reverses only `anmk`; B2 remains frozen. Package 0.1.0~d2.3: isolated bus 17 normal, 4 memory, 1 deferred; GTK normal/memory/deferred, recovery passed. Normal IBus P99 7.974 ms (196 general keys), 2.054 ms (128 uppercase), not drawing.

RC-v1: frequency ≥1M for E1, explicit trusted word ≥250k in English priority for C; E2 requires length ≥4, floor(log₂ frequency) minus edit cost ≥18, cost ≤2 and distinct runner-up margin ≥3. E3–5 have no guarantee, E6 is raw. No inferred domain or personal vocabulary. Recent entries +8 and last-pair occurrences +6 each (max three) affect free slots only. Small separate fixture: short Chinese 3, words 3, technical 3, typos 4, ambiguous 2, no result 2. B/C/B+15: first 13/14/13 of 15 labeled targets, top five 15/15 each, abstentions 7/6/7 of 17; E2 first 5/5; English taking Chinese first 0/3. C explicitly trusts hi, not a blind gain. P99 0.174/0.182/0.172 ms (100 replacements per code). Not population accuracy.

```bash
KEYBOARD_NO_ASPELL=1 cargo run --release --locked --offline --example coverage
KEYBOARD_NO_ASPELL=1 cargo run --release --locked --offline --example intent
desktop/test-install.sh deferred
desktop/gtk-test.sh --deferred
```

2026-12-30 · R5.2 trial `0.1.0~d2.4`: `cargo test --locked --offline` 34 passed, 10 ignored. Format, Clippy, `desktop/test-install.sh deferred`, `desktop/gtk-test.sh --deferred` and normal GTK passed. Space preedit cursor 1. GTK did not reproduce `method BB` on either version. Retest in Codex. Automatic traversal of existing right whitespace and hybrid strategy deferred.

## 2026-12-30 · F-pre-A → F-pre-B

Starting point: shared d2.4 worktree, not HEAD. Baseline 34 offline (10 skipped), 44 full with and without Aspell. A: 45 full built-in. Final: 41 offline (10 skipped), 51 full in each mode, fmt and Clippy passed. [38 Cangjie-only replays](examples/fusion.rs) yielded the same SHA-256 before, after A and after B, including path order, evidence, scores and consumption: `1232be04e866dcc530adf9e63d6231b053da72c63611be9155ba185112a669a3`. Non-z literal coverage 110915/110915. RC-v1 unchanged (𨳨 then 明天). F2/F4/F5 and fixture portions of F1/F3 passed; no real second method, opt-in multi-app profile or Windows acceptance. Unknown legacy history stays in place, is not read or given a provider, and does not rank or populate recents. New data in `recent.tsv.v2`; see [rules](DEVELOPMENT.en.md#f-pre-a--f-pre-b).

Same machine, release, built-in spelling, one initialization each, OS cache not flushed. d2.4 / A / B: startup 984 / 1097 / 1068 ms, RSS 218952 / 225884 / 225924 KiB. Per-key P99 in ms (input/backspace, 100 cycles):

| Input | d2.4 | A | B |
|---|---|---|---|
| Q × 128 | .00189/.00196 | .00196/.00196 | .00189/.00189 |
| zzzzz | 2.038/2.094 | 1.699/1.812 | 1.896/1.888 |
| phqm | .160/.121 | .093/.082 | .109/.094 |
| cangjie | .266/.210 | .184/.161 | .185/.168 |

Isolated desktop: IBus 17 normal, 4 memory, 1 deferred; three GTK modes and recovery passed (34.2 ms passthrough, 1.195 s including explicit restart). Normal IBus P99 7.658 ms over 196 general events, not rendering. Original d2.4 package unchanged. Run the last six commands inside the directory printed by the test build, not the project root. Next: owner checks Codex `method BB`, pointer, scale, keyboards and 26.04.

```bash
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline
D=data cargo test --release --locked --offline -- --include-ignored
D=data KEYBOARD_NO_ASPELL=1 cargo test --release --locked --offline -- --include-ignored
for e in fusion coverage d11; do KEYBOARD_NO_ASPELL=1 cargo run --release --locked --offline --example "$e"; done
desktop/fusion-test.sh
```

```bash
desktop/test-install.sh
desktop/test-install.sh memory
desktop/test-install.sh deferred
desktop/gtk-test.sh && desktop/gtk-test.sh --memory
desktop/gtk-test.sh --deferred
desktop/isolated.sh /usr/bin/python3 desktop/test_recovery.py
```

## First-use tests · 2026-12-30

Four synthetic roles, no real histories. Bilingual replay 493 → 673/673 (172 explicit Shift navigation failures and eight stale-page cases fixed). Chinese-only: 24,000 overlapping targets; 5,000 frequent single characters per generation all in top five. Rare full-code collisions still intentionally lead phrases. Learner: fixed stale policy results, page-local labels, help, argument order and atomic replay. English-only Space: built-in 1926 → 1932/1965, Aspell 1888 → 1931/1965. Both raw Enter 1965/1965. `printf`, `async`, `npm` and ambiguous missing letters can still miscorrect. These are fixed samples, not population accuracy.

44 offline passed (11 skipped), 55 full per spelling mode. Isolated d2.5 IBus: 17 normal, 4 memory including recent clicks, 1 deferred. Three GTK modes, recovery and Linux portable smoke passed. Physical desktop, Codex, F13–20 and Ubuntu 26.04 remain open. No system installation.

```bash
cargo build --locked --offline --release
KEYBOARD_NO_ASPELL=1 python3 tests/english_replay.py
python3 tests/english_replay.py
```

## R7

2026-12-31 · [Word continuation requirements](keyboard_requirements.en.md) · [R7a–p test matrix](RANKING_FEEDBACK.en.md#r7). Insert-only and fallback cases tested. D1 physical checks stay open.

- [x] **R7.0** Capture the current baseline and reproduce suffix collisions with fixed fields, not just standalone CLI fragments. Preserve ongoing changes and the existing D2 pilot.
- [x] **R7.1** Implement append-only Q1-C, Q2-C and evidence-gated Q2-B. Reuse R5.2 context and invalidation, English lexical evidence and global policy. Separate display/commit/learning text, maintain callback identity. Test R7a–l, n–o, especially `update + d` and `word + s`.
- [x] **R7.2 / R7.3** Test R7p as a boundary, distinguishing insert-only edits from stem replacements. Do not delete committed text or guess unconfirmed replacement rules. Report any decisions needed.
- [x] **R7.4** Test R7m and absent-word controls. Preserve case; lower-case `s` is not a universal English trigger. No example-specific aliases.
- [x] **R7.V** Replay all rows with both confirmation keys. Check final text, cursor, preedit, rankings, consumed length, single commit/callback/learning and fallback. Run offline, pinned full dictionaries ± Aspell, RC1, isolated IBus and GTK Verified/Deferred, memory off/on in temporary profiles. Report per-case failures, missing vocabulary, untested clients and performance separately. No active IME changes.

## 2026-12-31 · Prediction shortcuts B

Steps 1–3 and Linux step 5 implemented. Compared fb77f8e with eb05237 and 1f53ec8: only the four shared session/recent and intent/recent test files differed under src/tests. Integrated RAM and delayed ACK support without switching branches. Default Chinese-only Shift slots, independent Tab and mouse selection; see [guide](DEVELOPMENT.en.md). 44 offline tests before; 53 passed, 11 skipped afterward, 64 full with and without Aspell. Format and Clippy passed. Six private IBus runs (17/5/1/2/1/1), GTK normal, memory, deferred and combined, recovery passed. First-run correction: deferred punctuation may consume `!` to commit the symbol, not a prediction. No desktop installation. Physical client labels, non-US layouts, Codex, F13–20, dual keyboards and Ubuntu 26.04 remain open. Step 4 TSF and R7 not performed.

```bash
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline
D=data cargo test --release --locked --offline -- --include-ignored
D=data KEYBOARD_NO_ASPELL=1 cargo test --release --locked --offline -- --include-ignored
desktop/package.sh
for mode in normal memory all none memory-deferred deferred; do desktop/test-install.sh "$mode" || break; done
desktop/gtk-test.sh && desktop/gtk-test.sh --memory && desktop/gtk-test.sh --deferred && desktop/gtk-test.sh --memory-deferred
desktop/isolated.sh /usr/bin/python3 desktop/test_recovery.py
```

### R7 verification · 2026-12-31

Fixed fields reproduced 补, `in`, 沐 and standalone `ion`. GTK initially provided `quick` after the first key; requesting context on non-sensitive focus fixed `quick补` in isolation. [R7a–p results](RANKING_FEEDBACK.en.md#r7); checked boxes cover testing, not a general inflector. Pending: owner decision on rewriting committed stems; technical dictionary evidence. The model does not guess replacements or infer acronyms from capitalization alone.

62 offline passes (12 skipped), 74 full each with and without Aspell; fmt/Clippy passed. Four combinations (Tab/Space × Verified/Deferred): 184 fixture confirmations; 164 true pinned joins, 20 missing-word controls. RC1 110915/110915, Cangjie-only fingerprint unchanged. Six private IBus runs 18/6/2/2/2/2 (normal/memory/deferred/memory-deferred/none/all); four independent GTK runs with and without temporary memory, both spacing modes, each 92 matrix + 4 boundary operations. No live installation, Windows, physical desktop or Codex validation.

Release, built-in English: single startup 1163 → 1332 ms, RSS 225884 → 225868 KiB, `phqm` key P99 0.160 → 0.194 ms (100 cycles). IBus R7 confirmation P99 (82 per run, excludes rendering): normal 1.783 ms, memory 1.874, deferred 18.895 (above 16 ms; isolated repeats 1.347/1.567), combined 2.643. Recovery passthrough 32.9 ms, explicit restart 1.31 s. No claim of sustained latency.

```bash
cargo test --locked --offline --test r7
D=data cargo test --release --locked --offline --test r7 -- --include-ignored --nocapture
D=data KEYBOARD_NO_ASPELL=1 cargo test --release --locked --offline -- --include-ignored
KEYBOARD_NO_ASPELL=1 cargo run --release --locked --offline --example d11
desktop/fusion-test.sh
```

Run the six `test-install.sh` and four `gtk-test.sh` modes above inside the printed isolated directory.

2026-12-31 · Ubuntu F13/F14: `desktop/fusion-test.sh`, then `desktop/test-install.sh memory` inside the isolated build: 6/6 passed. Injected `Tools` 183/191, release, modifiers, unrelated codes, private mode, F14 and `Launch5` 184/192. Owner hardware retest pending.

2026-12-31 · d2.7: owner confirmed Shift+digits; the installed d2.6 matched the earlier build without the Tools mapping. Isolated `desktop/test-install.sh memory` passed 6/6. `desktop/gtk-test.sh --memory` and `--memory-deferred` both verified `ab Space F13 Enter` → 明明 via Mutter evdev 183. F14 remains unbound (dictation not implemented). Physical F13 retest pending; no system install.

## 2027-01-01 · Linux d2.8 · Shift rollover

Before: GTK inserted a second space while `I`/`A` was still preedit. Without reset, `Iam` could become `Am`; explicitly resetting the input context after passthrough reproduced `think  am` in Deferred. Rapid ordinary Space also sometimes arrived late (`think Iam  `). The original client and its reset behavior are unknown. After: one raw commit including the manual space in the Linux adapter; no early submission. GTK checked 128 English-priority sequences (I/A × first Space/Tab × four release orders × paced with reset/rapid × four modes). Also checked sentence start, 600 ms pause, manual/right spaces, acronym editing, apostrophe, lowercase Cangjie, shortcuts and preedit cursor. Private IBus normal/memory/deferred/memory-deferred/all/none passed 19/7/3/3/3/2. Offline 62 passed, 12 skipped; full 74 each ± Aspell, fmt/Clippy passed. No live app acceptance. Rebuild in an isolated copy as above; run `desktop/test-install.sh` in each mode and `desktop/gtk-test.sh` with no flag, `--memory`, `--deferred`, `--memory-deferred`. Owner: retest original client, noting application and mode.

## 2027-01-01 · P1 dictionaries (local, unpublished)

[Usage and Arch checks](DICTIONARY_INSTALLATION.en.md). Isolated `418c1f5` d2.8 plus P1, not the old root d2.5. Ubuntu 24.04 x86-64: real pinned upstream download, hashes and load passed. Offline 64 passed, 12 skipped; full built-in and Aspell 76 each including RC1, R7, Shift and D2. Linux ZIP 39 files and `0.1.0~d2.8+p1` deb 40 files passed inventory and license link checks. CLI and Start.sh each passed 13 cases. Isolated IBus normal/memory/deferred/memory-deferred/all/none passed 19/7/3/3/3/2, normal skipped three. Four headless GTK modes covered 128 Shift rollovers and 384 R7 operations. Not daily desktop acceptance.

Rerun with cached dependencies: `cargo test --locked --offline`; set `D` to verified public data, run `cargo test --release --locked --offline -- --include-ignored` with and without `KEYBOARD_NO_ASPELL=1`. Rebuild via `packaging/linux.sh` and `desktop/package.sh`. With `P` a clean extracted Linux ZIP and `B` a `dpkg-deb -x` directory, run `python3 tests/package.py "$P"`, `python3 tests/package.py "$B"`, `python3 tests/setup.py "$P" "$D"` (counted mock transport, corruption, failure and personal fixture preservation), then `"$P/Start.sh" import "$D"` and `python3 tests/portable.py "$P"`. Use d2.8 desktop isolation commands above.

Next: Arch build/package only simulated with Ubuntu SDK. Native makepkg, pkg-config, separate KDE and GNOME session checks, Windows PS5.1/7 native CI, disk exhaustion, forced interruption and outstanding licensing review remain pending. TSF unchanged.

2027-01-02 · P1 integration: shared `a5f1cf7`. Clean Linux checkout passed 76 full built-in tests, 13 each for both CLI paths, import/repair and inventory checks. With dependencies ready run `packaging/desktop.sh` to build and verify the deb and Arch source kit. See the corresponding Actions run for native CI. Windows packaging integrates separately; no TSF merge.
