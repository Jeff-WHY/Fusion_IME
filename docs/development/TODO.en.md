# Development tasks and acceptance log

[繁體中文](TODO.md) · **English**

[TODO.md](TODO.md) is the authoritative progress log. This translation uses the same task IDs. [Product priorities](keyboard_requirements.en.md) are not implementation order. See [architecture](DEVELOPMENT.en.md).

**[R7](../history/validation.en.md#r7) insert-only trial tested. Vocabulary and stem replacements remain open. D1 physical checks for Codex, mouse and Shift remain open.** For “continue with the next item”, take only the first unchecked task with satisfied dependencies. For a named milestone, follow dependencies through its endpoint. A documentation review does not authorize implementation, installation, deployment or desktop changes.

## 2027-01-02 · Downloads and documentation

[Documentation guide](../../GUIDE.en.md) groups setup, feedback, development and history. The `v0.1.0-p1` pre-release uses the three unmodified ZIPs from [main 65f2f2d](https://github.com/Jeff-WHY/Fusion_IME/actions/runs/53175919788), not the reorganized tree. Ubuntu 24.04 is the recommended install. Its standalone `.deb` is identical to the one in the IBus ZIP. All four hashes verified. Rebuilt Linux ZIP and deb passed offline inventory and links (39/40 files); Arch source checksum passed. `cargo test --offline --locked`: 64 passed, 12 ignored.

## 2027-01-02 · P1 on main

[PR #1](https://github.com/Jeff-WHY/Fusion_IME/pull/1) merged Linux d2.8 and the P1 installer at `a3dd1dd`. [Main CI](https://github.com/Jeff-WHY/Fusion_IME/actions/runs/53173933781) passed Ubuntu 24.04 and Windows Server 2022 (PowerShell 5.1 and 7). The separate [TSF engineering run](https://github.com/Jeff-WHY/Fusion_IME/actions/runs/53170780225) passed at `b51670f`; no system registration claim.

**Next:** Verify the Ubuntu daily desktop, Arch native `makepkg`, KDE Plasma and GNOME with IBus separately. Record Wayland/X11, app and memory mode. Disk exhaustion, forced shutdown and [licensing checks](../../LICENSING.en.md) remain open. Do not infer desktop acceptance from CLI or headless tests.

[Historical validation by milestone](../history/validation.en.md) · [Dictionary design archive](../history/dictionary-design.en.md) · [Retired Rime proposal](../history/rime_cangjie_en_guide.en.md)

Documentation check: 20 bilingual pairs, 479 local links including 57 anchors; `git diff --check`, Rust format, Clippy and 64 offline tests passed (12 skipped). Rebuilt the Linux CLI ZIP and Ubuntu deb and checked their offline notices and package inventories (39/40 files); verified the Arch source digest. Documentation only, no new desktop acceptance.

## 2027-01-01 · P1 dictionaries (local tests)

[Usage and Arch checks](../install/DICTIONARY_INSTALLATION.en.md). Isolated `418c1f5` d2.8 plus P1, not the old root d2.5. Ubuntu 24.04 x86-64: real pinned upstream download, hashes and load passed. Offline 64 passed, 12 skipped; full built-in and Aspell 76 each including RC1, R7, Shift and D2. Linux ZIP 39 files and `0.1.0~d2.8+p1` deb 40 files passed inventory and license link checks. CLI and Start.sh each passed 13 cases. Isolated IBus normal/memory/deferred/memory-deferred/all/none passed 19/7/3/3/3/2, normal skipped three. Four headless GTK modes covered 128 Shift rollovers and 384 R7 operations. Not daily desktop acceptance.

Rerun with cached dependencies: `cargo test --locked --offline`; set `D` to verified public data, run `cargo test --release --locked --offline -- --include-ignored` with and without `KEYBOARD_NO_ASPELL=1`. Rebuild via `packaging/linux.sh` and `desktop/package.sh`. With `P` a clean extracted Linux ZIP and `B` a `dpkg-deb -x` directory, run `python3 tests/package.py "$P"`, `python3 tests/package.py "$B"`, `python3 tests/setup.py "$P" "$D"` (counted mock transport, corruption, failure and personal fixture preservation), then `"$P/Start.sh" import "$D"` and `python3 tests/portable.py "$P"`. See the [desktop test archive](../history/validation.en.md#d1-isolated-tests).

Arch build/package simulated on Ubuntu only. See status above for later CI.

2027-01-02 · P1 integration: shared `a5f1cf7`. Clean Linux checkout passed 76 full built-in tests, 13 each for both CLI paths, import/repair and inventory checks. With dependencies ready run `packaging/desktop.sh` to build and verify the deb and Arch source kit. See the corresponding Actions run for native CI. Windows packaging integrates separately; no TSF merge.

## Existing evidence, not engine acceptance

- [x] R0 Public baseline: `research/probe.py` verifies SHA-256 for seven files. [Results](../../research/results.txt) · [Reproduction](../../research/README.en.md#reproduction-and-next-steps). Text only; no Rust, desktop or performance evidence from this probe.

## Phase 1A.1 · Offline exact queries (A1 → A5)

Rust, fixtures and explicitly supplied public data directories only. Default Rust tests must not require downloads, full dictionaries, private history, Python or desktop services. No fuzzy matching, segmentation, English, real memory or platform integration here.

- [x] **A1 · Minimal testable Rust core.** Root Cargo package, lockfile and verified toolchain settings. Separate library and CLI. Implement [candidate types, registry and query interface](keyboard_requirements.en.md#provider-contract). Allow injected policy and path metadata without a full parser. Use doubles: query when enabled, skip disabled or `can_handle=false`, reset without residue. Zero providers returns empty without crashing. Deliver an offline command and output. Stop here for A1 alone, without production tables or platform dependencies.
- [x] **A2 · Load and merge tables.** Requires A1. Use [manifest](../../research/sources.tsv) rows for `cj3.txt` and `Cangjie5_HK.txt`, first column as local filename. Verify digests. Preserve order, sources, annotations, aliases, literal `z` and U+3000 for `zxaa`. Test missing files, digest mismatch, malformed rows, duplicate codes and alternative codes. Compare every full-data column to R0. See [formats](../../research/README.en.md).
- [x] **A3 · Exact lookup and explainable ranking.** Requires A2. Add `rime-essay_essay.txt` and `OpenCC_TSCharacters.txt`. Default conversion needs no reverse, English or Jyutping files. Verify classification evidence and unknown handling separately for hard filtering. Implement `query <code> --explain`, document paths and reproducible commands. Check raw sets before conversion and stable ordering. Text settings for conversion, Simplified ban and reservation. Test C1–C3 and A3 portions of P1–P3. No English gaps. Test incompatible formats and safe rebuild if persisting indices.
- [x] **A4 · Equal-length wildcards.** Requires A3. Support initial, middle, final, consecutive and all-unknown `z`. Preserve literal and wildcard paths separately with complete exact retrieval. Test C4–C5 and wildcard P3. Exclude `≈` and derived forms from exact counts.
- [x] **A5 · Integration and measurements.** Requires A4. Replay 1A cases C1–C5 and P1–P3 on fixtures and pinned full data. Measure optimized cold start, warm single-query P99, RAM and disk. Record environment, sample counts and commands. Without full data report fixture success only. Not platform key-to-screen latency.

### Chinese test reference

Full counts apply only to [pinned versions](../../research/sources.tsv). Count raw literal and wildcard sets separately before variants, approximations and other sources. Evaluate C1–C6 top-five positions after default policy. Never hardcode examples.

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
- [x] **B2.1 · Native portable CLI.** Verify Linux PowerShell 7 and Windows x64 PowerShell 5.1/7 separately in isolated runners. Download seven pinned files, reject corrupt data, replay packaged CLI and run full tests. No Windows TSF or desktop integration. [Guide](../install/TESTING.en.md).
- [x] **B3 · Extension boundary.** Requires B2. Add only test provider, registration and settings. Run [mock acceptance](keyboard_requirements.en.md#mock-third-provider-acceptance) and P8. If core changes are needed, record failure, fix B2, rebuild baseline and retest independently. No Pinyin downloads.

## D1.1 · Correction checklist for the A1–D1 maintainer

2026-12-29 · [Feedback](../feedback/RANKING_FEEDBACK.en.md) · [Fusion proposal](FUSION_ARCHITECTURE.en.md) · [Requirements](keyboard_requirements.en.md). **Goal: the same keys produce consistent, reversible, explainable results in the core and on the desktop.** Do not redo A1–B3. D1 has an isolated prototype, not physical acceptance; option A permits the parallel D2 pilot. Prioritize everyday typing before expanding prediction without changing existing milestone status.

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
- [x] **F-pre · Fusion foundations.** See [fixture coverage](../../tests/fusion.rs) and the handoff below. Physical D1 remains open.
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

Separate from A-stage C1–C3. [Option C and confidence](../feedback/RANKING_FEEDBACK.en.md) · [Requirements](keyboard_requirements.en.md). Do not replace the D1 physical gate or rewrite frozen B2 ranks.

- [ ] **RC1** Test full-code coverage and persistent Shift with fixture confidence tiers first. Check top-two stability, fallback, modifiers, focus, logout, pins, reservations and R3/R5. Compare `anmk` against the old baseline explicitly.
- [ ] **RC2** Calibrate E1–E6 on held-out data, compare Q1-B/C and Q2-B with/without bounded English weight. Record false promotions, recall, abstention, top-five, latency and explanations. Repeat RC1 with real English evidence before acceptance.
- [ ] **RC3** Compare context and history against a fresh profile only in unprotected positions. Verify no mode drift or protected-slot regressions. R4 remains separate.

## Beyond Phase 1

- [ ] **D1 · IBus frontend.** Requires B3. Isolate first; do not replace active keyboard. Verify focus, cancellation, horizontal layout at four corners, shortcuts, dual keyboards, recovery and [two-release compatibility](../../research/runtime.en.md). Start in-process, leave an IPC boundary and compare using identical events.
- [ ] **D2 · Next word and recent memory.** Requires D1. Separate public prediction, recent pairs and panel. Test fresh and learned fixtures, restart, clearing, sensitive-field isolation, prediction keys and P9–P10. Cold-start model and license undecided.
- [ ] **D3 · Independent dictation.** Requires D1, independent of D2. Commit once per utterance. Check cancellation, focus, no learning and voice P11. No long-term personalization prerequisite or default microphone activation.
- [ ] **Windows TSF**: thin DLL + separate Rust engine. Lab controls are not system acceptance. See [handoff](GIT_WORKFLOW.en.md).
- [ ] **Separate later projects:** long-term personalization, manual alias file, other languages, dial/HID and grammar. Before release check [redistribution](../../research/README.en.md#5-licensing-and-maintenance) and exclude private data.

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
