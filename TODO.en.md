# Development tasks and acceptance log

[繁體中文](TODO.md) · **English**

[TODO.md](TODO.md) is the authoritative progress log. This translation uses the same task IDs. [Product priorities](keyboard_requirements.en.md) are not implementation order. See [architecture](README.en.md).

**Next: A1.** For “continue with the next item”, take only the first unchecked task with satisfied dependencies. For a named milestone, follow dependencies through its endpoint. A documentation review does not authorize implementation, installation, deployment or desktop changes.

## Existing evidence, not engine acceptance

- [x] R0 Public baseline: `research/probe.py` verifies SHA-256 for seven files. [Results](research/results.txt) · [Reproduction](research/README.en.md#reproduction-and-next-steps). Text only; no Rust, desktop or performance evidence from this probe.

## Phase 1A.1 · Offline exact queries (A1 → A5)

Rust, fixtures and explicitly supplied public data directories only. Default Rust tests must not require downloads, full dictionaries, private history, Python or desktop services. No fuzzy matching, segmentation, English, real memory or platform integration here.

- [ ] **A1 · Minimal testable Rust core.** Root Cargo package, lockfile and verified toolchain settings. Separate library and CLI. Implement [candidate types, registry and query interface](keyboard_requirements.en.md#provider-contract). Allow injected policy and path metadata without a full parser. Use doubles: query when enabled, skip disabled or `can_handle=false`, reset without residue. Zero providers returns empty without crashing. Deliver an offline command and output. Stop here for A1 alone, without production tables or platform dependencies.
- [ ] **A2 · Load and merge tables.** Requires A1. Use [manifest](research/sources.tsv) rows for `cj3.txt` and `Cangjie5_HK.txt`, first column as local filename. Verify digests. Preserve order, sources, annotations, aliases, literal `z` and U+3000 for `zxaa`. Test missing files, digest mismatch, malformed rows, duplicate codes and alternative codes. Compare every full-data column to R0. See [formats](research/README.en.md).
- [ ] **A3 · Exact lookup and explainable ranking.** Requires A2. Add `rime-essay_essay.txt` and `OpenCC_TSCharacters.txt`. Default conversion needs no reverse, English or Jyutping files. Verify classification evidence and unknown handling separately for hard filtering. Implement `query <code> --explain`, document paths and reproducible commands. Check raw sets before conversion and stable ordering. Text settings for conversion, Simplified ban and reservation. Test C1–C3 and A3 portions of P1–P3. No English gaps. Test incompatible formats and safe rebuild if persisting indices.
- [ ] **A4 · Equal-length wildcards.** Requires A3. Support initial, middle, final, consecutive and all-unknown `z`. Preserve literal and wildcard paths separately with complete exact retrieval. Test C4–C5 and wildcard P3. Exclude `≈` and derived forms from exact counts.
- [ ] **A5 · Integration and measurements.** Requires A4. Replay 1A cases C1–C5 and P1–P3 on fixtures and pinned full data. Measure optimized cold start, warm single-query P99, RAM and disk. Record environment, sample counts and commands. Without full data report fixture success only. Not platform key-to-screen latency.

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

- [ ] **A6 · Chinese tolerance and segmentation.** Requires A5. Add HK vocabulary from `rime-cantonese_jyut6ping3.words.dict.yaml`, not Jyutping controls. Prioritize two-to-four-character words without truncating longer input. Test C6, short codes and `≈` with one wrong known position. Preserve C4 raw recall. Reserve P6 code overrides. Remeasure P99 and separate recall from top-five hits.
- [ ] **B1 · Offline key state machine.** Requires A6. Address [open decisions](README.en.md#4-open-decisions) first. Replay composition, cancellation, cursor, 5→6→7→8 and 6→5, Tab/Space/digits/Enter. Fake frontend counts commits and learning without history. Support partial selection and optional callbacks. Test composition branches of P9 and P11.
- [ ] **B2 · English option C and shared ranking.** Requires B1. Check library and data licenses. Integrate exact, completion, correction and case. Keep Chinese usable without English. Complete configuration, triggers, calibration, overlap deduplication, reservations and stable paging. Run [mixed cases](keyboard_requirements.en.md#prototype-acceptance-cases). Add manual weights, optional reverse generation and conditional rules. Test reverse P1, P4–P7 and P9. Freeze mixed replay baseline.
- [ ] **B3 · Extension boundary.** Requires B2. Add only test provider, registration and settings. Run [mock acceptance](keyboard_requirements.en.md#mock-third-provider-acceptance) and P8. If core changes are needed, record failure, fix B2, rebuild baseline and retest independently. No Pinyin downloads.

## Beyond Phase 1

- [ ] **D1 · IBus frontend.** Requires B3. Isolate first; do not replace active keyboard. Verify focus, cancellation, horizontal layout at four corners, shortcuts, dual keyboards, recovery and [two-release compatibility](research/runtime.en.md). Start in-process, leave an IPC boundary and compare using identical events.
- [ ] **D2 · Next word and recent memory.** Requires D1. Separate public prediction, recent pairs and panel. Test fresh and learned fixtures, restart, clearing, sensitive-field isolation, prediction keys and P9–P10. Cold-start model and license undecided.
- [ ] **D3 · Independent dictation.** Requires D1, independent of D2. Commit once per utterance. Check cancellation, focus, no learning and voice P11. No long-term personalization prerequisite or default microphone activation.
- [ ] **Separate later projects:** long-term personalization, manual alias file, Windows, other languages, dial/HID and grammar. Before release check [redistribution](research/README.en.md#5-licensing-and-maintenance) and exclude private data.

## Policy matrix

Verify [policy](keyboard_requirements.en.md#candidate-policy-layer) by stage, not with another engine. Use identical binaries, fixtures and initial scores. Change settings individually, replay and restore. Compare text, order, sources and actions on every page. Only equate “not generated” with “not displayed” absent independent hits.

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
