# Historical validation: R0 to Linux d2.8

[繁體中文](validation.md) · **English**

These results, commands and next steps belong to their original revisions. See [current progress](../development/TODO.en.md) and [setup](../../README.en.md) before running anything.

2026-12-31 · Core `6c88c16`: clean checkout 62 offline passes, 12 skipped; `D=data` full built-in and Aspell 74 each. Stage reports below are historical; desktop commands require the Linux branch.
2026-12-31 · Linux `7db37c4`: clean clone 62 offline passes, 12 skipped; 74 full built-in, 13 portable CLI replays passed. `desktop/package.sh` built d2.6. Option B commands below passed six isolated IBus groups (18/6/2/2/2/2; three additional skips in normal), four GTK groups (384 R7 operations) and recovery. No installation; fmt/Clippy components unavailable for this rerun. Next: Ubuntu daily desktop acceptance.



| Item | Verification and limits |
|---|---|
| R0 | 2026-12-28: compared `python3 research/probe.py "$D"` with [results.txt](../../research/results.txt). After U+3000 correction, union 139,221 pairs. Seven pinned inputs only. |
| Docs | 2026-12-28: checked seven bilingual pairs and 143 local links including section anchors. `git diff --check` passed. Documentation only; no milestone change. |
| A1 | Offline suite below: registry, reset, CLI; 7 passed, 4 data tests skipped. |
| A2 | Full suite: CJ3 116455/102544/524/0, CJ5 132441/103602/1524/0, union 139221/103943/1949/0 (pairs/glyphs/literal-z pairs/long). R0 matches; all pairs checked against reverse index. |
| A3 | C1–C3, P1–P3 (1A), config and explanation passed. No disk index. |
| A4 | C4: 62/7/9 distinct hits, plus 10 literal `zb` symbols. C5 four-row fixture, P3 wildcard and exhaustive all-unknown paths passed. |
| A5 | Full suite: 11 passed including CLI. Format and Clippy passed. [Measured data](../../research/a5.txt). Stop before A6. |
| A6 | C6, short codes, HK words, partial input, C4 exact sets and one wrong known root. Chinese-only recall 9/9, top five 8/9. |
| B1 | Simulated arrows, page boundaries, commits, focus, callbacks, stale revisions, P9/P11 composition and mock prediction keys passed. No history or voice. |
| B2 | P1 reverse, P4–P7, P9, mixed replay and missing frequency file passed. Stop before B3. |
| B2.1 | 2026-12-29 · [Native CI for 2e48932](https://github.com/Jeff-WHY/Fusion_IME/actions/runs/52346289901): Ubuntu 24.04 pwsh 7.6.10, Windows Server 2022 PowerShell 5.1.20348.6016 and pwsh 7.6.11 passed independently. See below. |
| B3 | 2026-12-29: [third provider](../../tests/third.rs), 4/4 including P8. Registered fixture only; no B2 edits required. Disabling restores all 30 B2 snapshots, target ranks and Tab events. |
| D1 | In progress. Isolated tests below do not replace real dual-release and hardware checks. Option A allows D2 in parallel. |

## A5 baseline

2026-12-28 · Ubuntu 24.04.5 x86_64, Ryzen 5 5500U, Rust 1.100.0, release, zero Cargo dependencies. Use Bash from the root with the five [CLI inputs](../development/DEVELOPMENT.en.md). This machine used existing local rustfmt and Clippy 1.100 tool binaries; use matching tools on PATH.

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

Classification v1: pinned OpenCC ST self-mappings and [reviewed shared data](../../research/shared.txt) from the requirements are shared. Other ST keys require a TS return mapping to count as Simplified-only. Remaining TS keys are shared if self-inclusive, otherwise Traditional. Han-range leftovers are unknown and retained. Full dictionary: Traditional 3,197, Simplified 3,801, shared 1,147, non-Han by range 5,241, unknown 90,557. This heuristic is not comprehensive linguistic classification. No reverse generation.

## B2 replay

2026-12-28, same machine as A5, all seven [pinned files](../../research/sources.tsv). A5 numbers are historical, not expected output from the updated ranker. Format and Clippy passed; 13 offline tests, 20 including full data. [Frozen cases](../../research/b2.tsv): code, target, observed rank (one per target, not per unique code). Recall 30/30, first 23/30, top five 29/30. `bkzzg` → `≈ 鷄` ranked tenth, one page forward. This is a regression set, not general accuracy.

[Timing](../../research/b2-times.txt): stage, code, ns P50/P95/P99/max. One warmup then 1,000 full session replacements per code, first with English disabled, then mixed. Highest P99 among 11 inputs: 0.279 ms Chinese, 0.728 ms mixed. Includes synchronous worker replies, not drawing, startup or the A5 five-Z stress case. No desktop latency or timeout guarantee.

Local package notices checked under `/usr/share/doc`: GNU Aspell 0.60.8.1-1build1 (LGPL-2.1+), aspell-en 2020.12.07-0-1 (SCOWL/Ispell notices). Existing C++ engine via pipe, no new native binding. SymSpell frequencies use Google Books Ngram and SCOWL; local testing only, no redistribution clearance. Hong Kong vocabulary from CanCLID via rime-cantonese (CC BY 4.0), word surfaces only. See [data notes](../../research/README.en.md#5-licensing-and-maintenance). Different dictionary versions may change rankings. Full replay needs these tools; default fixture tests do not.

```bash
cargo test --locked --offline
D=data cargo test --release --locked --offline -- --include-ignored --nocapture
cargo run --locked --offline --release --example mixed -- data
```

2026-12-28 · B2 long-input follow-up: rerun the above suites (14 offline, 21 full). `neccessay`, `neccessary`, `funciotnal` now rank necessary / necessary / functional first without single-character Cangjie hits. All 30 frozen ranks unchanged. Timings above predate this adjustment.

## B2.1 portable CLI

Use the [tester guide](../install/TESTING.en.md) for initial setup; run `cargo fetch --locked` before offline Cargo commands. Re-run the [workflow](../../.github/workflows/portable.yml) on `codex/testing-b2` for three disposable jobs. Each runs `tests/download.py` with its own extracted package, temporary home and caches, Unicode and spaces in paths, and native `-NoProfile -NonInteractive -File`. Seven pinned downloads, independent SHA-256 checks, unchanged reruns, preserved corrupt files and failed download cleanup passed. `tests/portable.py` checked 13 queries/replays and Windows also exercised `Start.cmd` with a missing file. All 21 full tests passed in each job without Aspell and locally on Linux with and without Aspell. ZIP contents and GitHub digests verified. No Wine, TSF, desktop double-click, SmartScreen or managed-device policy tests. A5/B2 timings predate the RustCrypto dependency and built-in correction changes.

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

- [IBus](../../desktop/test_bus.py): 13/13. Fifth `z` P99 137.348 → 1.385 ms (100 rounds each; final build prewarms and disables Aspell). Final typical keys P99 1.720 ms (118), rapid backspace 1.139 ms (128), highest group P99 4.322 ms (`zz`). Includes synchronous bus calls and pending signals, not display. Warm engine RSS/PSS 238252/231471 KiB, not whole desktop. Not a long soak or uppercase stress result.
- [GTK](../../desktop/test_gtk.py): private headless Wayland, virtual keys, two real entry widgets. Corrected `ab.` and `ab6` ordering. Focus, cancellation, five bursts, editing, shortcuts, Chinese and English passed. [Recovery](../../desktop/test_recovery.py): isolated worker killed mid-composition, passthrough after 33.7 ms, explicit restart and one 明 within 1.14 s (one sample; not automatic restart).
- **Not passed yet:** verify real 24.04 and 26.04 GNOME/Wayland, visible panel at all corners, 125%/150% scaling, actual dual keyboards, F13–F20 and desktop shortcuts. Unbound keys pass through in bus tests only. No system input method changes. Deferred under option A.

## 2026-12-29 · Option A, D2 preview

[Install](../development/DEVELOPMENT.en.md). Run `desktop/test-install.sh` and `desktop/test-install.sh memory` in separate temporary homes with private IBus and relocated package paths. Test discovery, auto-launch, the D1 suite, public suggestions, recent selection, private field bypass and clearing; `cargo test --locked --offline --test recent` checks restart and policy changes. Not a live installation. Disabled by default for this trial. Public continuations use essay suffixes and four fixed demo pairs, not a general next-word model. Cross-language calibration, wider quality tests and physical D1 checks remain.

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

Rust 33 offline, 43 full with or without Aspell. Full-code default coverage 110915/110915 distinct non-z codes. New [baseline](../../research/rc1.tsv) reverses only `anmk`; B2 remains frozen. Package 0.1.0~d2.3: isolated bus 17 normal, 4 memory, 1 deferred; GTK normal/memory/deferred, recovery passed. Normal IBus P99 7.974 ms (196 general keys), 2.054 ms (128 uppercase), not drawing.

RC-v1: frequency ≥1M for E1, explicit trusted word ≥250k in English priority for C; E2 requires length ≥4, floor(log₂ frequency) minus edit cost ≥18, cost ≤2 and distinct runner-up margin ≥3. E3–5 have no guarantee, E6 is raw. No inferred domain or personal vocabulary. Recent entries +8 and last-pair occurrences +6 each (max three) affect free slots only. Small separate fixture: short Chinese 3, words 3, technical 3, typos 4, ambiguous 2, no result 2. B/C/B+15: first 13/14/13 of 15 labeled targets, top five 15/15 each, abstentions 7/6/7 of 17; E2 first 5/5; English taking Chinese first 0/3. C explicitly trusts hi, not a blind gain. P99 0.174/0.182/0.172 ms (100 replacements per code). Not population accuracy.

```bash
KEYBOARD_NO_ASPELL=1 cargo run --release --locked --offline --example coverage
KEYBOARD_NO_ASPELL=1 cargo run --release --locked --offline --example intent
desktop/test-install.sh deferred
desktop/gtk-test.sh --deferred
```

2026-12-30 · R5.2 trial `0.1.0~d2.4`: `cargo test --locked --offline` 34 passed, 10 ignored. Format, Clippy, `desktop/test-install.sh deferred`, `desktop/gtk-test.sh --deferred` and normal GTK passed. Space preedit cursor 1. GTK did not reproduce `method BB` on either version. Retest in Codex. Automatic traversal of existing right whitespace and hybrid strategy deferred.

## 2026-12-30 · F-pre-A → F-pre-B

Starting point: shared d2.4 worktree, not HEAD. Baseline 34 offline (10 skipped), 44 full with and without Aspell. A: 45 full built-in. Final: 41 offline (10 skipped), 51 full in each mode, fmt and Clippy passed. [38 Cangjie-only replays](../../examples/fusion.rs) yielded the same SHA-256 before, after A and after B, including path order, evidence, scores and consumption: `1232be04e866dcc530adf9e63d6231b053da72c63611be9155ba185112a669a3`. Non-z literal coverage 110915/110915. RC-v1 unchanged (𨳨 then 明天). F2/F4/F5 and fixture portions of F1/F3 passed; no real second method, opt-in multi-app profile or Windows acceptance. Unknown legacy history stays in place, is not read or given a provider, and does not rank or populate recents. New data in `recent.tsv.v2`; see [rules](../development/DEVELOPMENT.en.md#f-pre-a--f-pre-b).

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

2026-12-31 · [Word continuation requirements](../development/keyboard_requirements.en.md) · [R7a–p test matrix](../feedback/RANKING_FEEDBACK.en.md#r7). Insert-only and fallback cases tested. D1 physical checks stay open.

- [x] **R7.0** Capture the current baseline and reproduce suffix collisions with fixed fields, not just standalone CLI fragments. Preserve ongoing changes and the existing D2 pilot.
- [x] **R7.1** Implement append-only Q1-C, Q2-C and evidence-gated Q2-B. Reuse R5.2 context and invalidation, English lexical evidence and global policy. Separate display/commit/learning text, maintain callback identity. Test R7a–l, n–o, especially `update + d` and `word + s`.
- [x] **R7.2 / R7.3** Test R7p as a boundary, distinguishing insert-only edits from stem replacements. Do not delete committed text or guess unconfirmed replacement rules. Report any decisions needed.
- [x] **R7.4** Test R7m and absent-word controls. Preserve case; lower-case `s` is not a universal English trigger. No example-specific aliases.
- [x] **R7.V** Replay all rows with both confirmation keys. Check final text, cursor, preedit, rankings, consumed length, single commit/callback/learning and fallback. Run offline, pinned full dictionaries ± Aspell, RC1, isolated IBus and GTK Verified/Deferred, memory off/on in temporary profiles. Report per-case failures, missing vocabulary, untested clients and performance separately. No active IME changes.

## 2026-12-31 · Prediction shortcuts B

Steps 1–3 and Linux step 5 implemented. Compared fb77f8e with eb05237 and 1f53ec8: only the four shared session/recent and intent/recent test files differed under src/tests. Integrated RAM and delayed ACK support without switching branches. Default Chinese-only Shift slots, independent Tab and mouse selection; see [guide](../development/DEVELOPMENT.en.md). 44 offline tests before; 53 passed, 11 skipped afterward, 64 full with and without Aspell. Format and Clippy passed. Six private IBus runs (17/5/1/2/1/1), GTK normal, memory, deferred and combined, recovery passed. First-run correction: deferred punctuation may consume `!` to commit the symbol, not a prediction. No desktop installation. Physical client labels, non-US layouts, Codex, F13–20, dual keyboards and Ubuntu 26.04 remain open. Step 4 TSF and R7 not performed.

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

Fixed fields reproduced 补, `in`, 沐 and standalone `ion`. GTK initially provided `quick` after the first key; requesting context on non-sensitive focus fixed `quick补` in isolation. [R7a–p results](../feedback/RANKING_FEEDBACK.en.md#r7); checked boxes cover testing, not a general inflector. Pending: owner decision on rewriting committed stems; technical dictionary evidence. The model does not guess replacements or infer acronyms from capitalization alone.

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
