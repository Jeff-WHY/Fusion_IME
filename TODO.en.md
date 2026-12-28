# Development tasks and acceptance log

[繁體中文](TODO.md) · **English**

[TODO.md](TODO.md) is the authoritative progress log. This translation uses the same task IDs. [Product priorities](keyboard_requirements.en.md) are not implementation order. See [architecture](README.en.md).

**Next: B3.** For “continue with the next item”, take only the first unchecked task with satisfied dependencies. For a named milestone, follow dependencies through its endpoint. A documentation review does not authorize implementation, installation, deployment or desktop changes.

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
- [x] **B1 · Offline key state machine.** Requires A6. Address [open decisions](README.en.md#4-open-decisions) first. Replay composition, cancellation, cursor, 5→6→7→8 and 6→5, Tab/Space/digits/Enter. Fake frontend counts commits and learning without history. Support partial selection and optional callbacks. Test composition branches of P9 and P11.
- [x] **B2 · English option C and shared ranking.** Requires B1. Check library and data licenses. Integrate exact, completion, correction and case. Keep Chinese usable without English. Complete configuration, triggers, calibration, overlap deduplication, reservations and stable paging. Run [mixed cases](keyboard_requirements.en.md#prototype-acceptance-cases). Add manual weights, optional reverse generation and conditional rules. Test reverse P1, P4–P7 and P9. Freeze mixed replay baseline.
- [x] **B2.1 · Native portable CLI.** Verify Linux PowerShell 7 and Windows x64 PowerShell 5.1/7 separately in isolated runners. Download seven pinned files, reject corrupt data, replay packaged CLI and run full tests. No Windows TSF or desktop integration. [Guide](TESTING.en.md).
- [ ] **B3 · Extension boundary.** Requires B2. Add only test provider, registration and settings. Run [mock acceptance](keyboard_requirements.en.md#mock-third-provider-acceptance) and P8. If core changes are needed, record failure, fix B2, rebuild baseline and retest independently. No Pinyin downloads.

## Beyond Phase 1

- [ ] **D1 · IBus frontend.** Requires B3. Isolate first; do not replace active keyboard. Verify focus, cancellation, horizontal layout at four corners, shortcuts, dual keyboards, recovery and [two-release compatibility](research/runtime.en.md). Start in-process, leave an IPC boundary and compare using identical events.
- [ ] **D2 · Next word and recent memory.** Requires D1. Separate public prediction, recent pairs and panel. Test fresh and learned fixtures, restart, clearing, sensitive-field isolation, prediction keys and P9–P10. Cold-start model and license undecided.
- [ ] **D3 · Independent dictation.** Requires D1, independent of D2. Commit once per utterance. Check cancellation, focus, no learning and voice P11. No long-term personalization prerequisite or default microphone activation.
- [ ] **Separate later projects:** long-term personalization, manual alias file, Windows TSF, other languages, dial/HID and grammar. Before release check [redistribution](research/README.en.md#5-licensing-and-maintenance) and exclude private data.

## Policy matrix

P1–P7 and composition branches of P9 and P11 passed. Verify [policy](keyboard_requirements.en.md#candidate-policy-layer) by stage, not with another engine. Use identical binaries, fixtures and initial scores. Change settings individually, replay and restore. Compare text, order, sources and actions on every page. Only equate “not generated” with “not displayed” absent independent hits.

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
| B2.1 | 2026-12-29 · [Native CI for 2e48932](https://github.com/Jeff-WHY/keyboard_Engine/actions/runs/52346289901): Ubuntu 24.04 pwsh 7.6.10, Windows Server 2022 PowerShell 5.1.20348.6016 and pwsh 7.6.11 passed independently. See below. |

## A5 baseline

2026-12-28 · Ubuntu 24.04.5 x86_64, Ryzen 5 5500U, Rust 1.100.0, release, zero Cargo dependencies. Use Bash from the root with the five [CLI inputs](README.en.md). This machine used existing local rustfmt and Clippy 1.100 tool binaries; use matching tools on PATH.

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
