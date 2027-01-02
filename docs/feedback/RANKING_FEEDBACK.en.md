# Candidate ranking feedback

[繁體中文](RANKING_FEEDBACK.md) · **English**

## R1 · `phqm` should rank 性 first, ahead of 心生

2026-12-29 · Reported behavior before D1.1; now fixed and replayed.

- **Observed:** `phqm` ranks 心生 first.
- **Expected:** 性 ranks first. 心生 remains selectable below 性.
- **Proposed rule:** In default Chinese ranking, a single character whose exact Cangjie code consumes the entire input must outrank a two-character phrase formed by splitting that same input. Do not special-case `phqm` or give this priority to prefix-only matches.

### Preliminary check

In the generation 5 table, `phqm` encodes 性 and also splits into `p` (心) + `hqm` (生). Essay frequencies are 25,403 for 性 and 1,624 for 心生. The [ranker](../../src/policy.rs) assigns a base of 900 to a four-letter phrase (`Match::Phrase`) and 800 to an exact character (`Match::Literal`). The current formula gives estimated scores of 1,007 for 心生 and 946 for 性 before personal preferences.

### Regression check

With default settings and no history, `phqm` must rank 性 first and retain 心生. Also verify that `abmk` still offers 明天 without giving 明, which matches only `ab`, full-input priority.

## R2 · Backspace undoes partial selection

2026-12-29 · Confirmed, implemented in D1.1. After Tab selects 金門 from `cangjie`, the entire `[金門]gjie` remains in preedit. Brackets only mark the selected segment. One Backspace restores the unselected `cangjie` and its candidate bar without deleting `e`, committing or learning. The next Backspace produces `cangji`. Undo multiple partial selections one at a time; Esc cancels the entire composition.

## R3 · Any uppercase letter makes the input English-only

2026-12-29 · Option B confirmed, implemented in D1.1. Inspect the unconfirmed string, not Caps Lock state. Suppress Chinese candidates for `Cangjie`, `iPhone` and `USB`. Uppercase `Z` has no exception: `Zb` and `bkZZf` are English-only; `zb` and `bkzzf` still support Cangjie. Restore mixed lookup when the last uppercase letter is removed. Enter preserves original case.

### R3.1 · Hide candidates from the first uppercase letter for all-caps input

2026-12-30 · **Option A implemented.** This all-caps exception to R3 takes precedence over RC1–RC3 ranking. Space must not replace an abbreviation, model number or variable name with a suggestion.

- Inspect the actual unconfirmed text, not Shift or Caps Lock. Starting with a single uppercase letter, keep all-caps composition editable without committing early, showing candidates or ranking the raw text first.
- Space commits the original text and inserts one ordinary space. Tab, Enter, digits and punctuation commit the original text and pass the key through once. No selection, correction, automatic spacing, next-word prediction or learning. R5 must not adjust manual spaces.
- Reevaluate on every edit. `H` hides candidates → `He` shows English only → Backspace to `H` hides them again. `ZB` hides candidates, `Zb` allows English only, and `zb` restores mixed lookup with Cangjie wildcards.
- Acceptance: `USB` + Space → `USB␠` (one space only), `STM` + `32` → `STM32`, `FPGA` + `,` → `FPGA,`, `GPIO` + `_` + `PIN` + Space → `GPIO_PIN␠`.

Linux IBus d2.8: uppercase preedit remains editable. For plain Space, or Space immediately after a handled uppercase letter while the same Shift is still down, commit the all-caps raw composition and exactly one manual space together. Do not forward this Space again, learn it or apply automatic punctuation spacing to it. Standalone Shift+Space and other modified shortcuts still pass through. This adapter-specific ordering does not change the core event or Windows contract.

## R4 · English next-word prediction (D2)

2026-12-29 · Confirmed for D2, not urgent. After an English selection, show a next-word bar when predictions are credible. Tab selects the first; Shift+digits default to Chinese-confirmed slots only; Alt+digits pass through. Space and numbers remain literal. `hello → world` is a demo, not evidence of general English prediction coverage.

## R5 · Attach punctuation to the selected word

2026-12-29 · Confirmed, implemented in D1.1. `␠` denotes one space and `|` the cursor. After confirming English by Tab, Space, number or any other selection method, put immediately typed English sentence punctuation before the automatic space. Leave the cursor after the space. This proposes changing the current no-space-retraction rule; the formal spec has been updated.

| Before | Action | Expected |
|---|---|---|
| `hello␠\|` | `,` | `hello,␠\|` |
| `hello,␠world␠\|` | `!` | `hello,␠world!␠\|` |
| `你好\|` | `，` then `世界。` | `你好，世界。\|` |
| `你好\|` | `「世界」` | `你好「世界」\|` |

Treat Chinese punctuation `、，。「」` like Chinese characters: no automatic trailing space. Proposed safeguard: adjust only the space just inserted by the engine, never manual whitespace. Do not delete existing text after cursor movement, focus change or when context cannot be verified.

### Confirmed spacing rules

1. Chinese punctuation after English removes the automatic space without adding another: `firmware␠` + `，` + `版本` → `firmware，版本`.
2. Keep consecutive English punctuation together with one trailing space: `Really␠` + `?!` → `Really?!␠`.
3. English quotation marks and parentheses hug the enclosed text. Keep one separating space next to an outside word, but none at the start of a line or before adjacent punctuation. Examples: `He said "hello" yesterday.` and `Hello (world) again.` Treat apostrophes in `don't` and `Jeff's` as part of the word. Preserve the user's punctuation order rather than imposing US or UK quote style.

### R5.1 · Cross-client spacing compatibility

2026-12-29 · Owner report: Ubuntu Text Editor works; all four Codex attempts produced `hello␠,` instead of `hello,␠`. Type `hello`, confirm with Tab, Tab followed by a two-second wait, Space or `1`, then press `,`. Waiting did not help. The cause is unconfirmed: check surrounding-text support, post-commit update timing and deletion separately before concluding that Codex lacks support.

**Original proposal (superseded by R5.2 below):** Keep Verified spacing for reliable clients. Trial Deferred spacing only in fields where verified editing is unreliable: commit the English word immediately and hold just one automatic space until the next event. No timer or line buffering or rewriting. Where neither approach is safe, use Immediate spacing and pass punctuation through. Choose in the shared commit controller, without hardcoding application names. Deferral changes the [immediate-space requirement](../development/keyboard_requirements.en.md); scope and defaults remain open.

- **R5.1a**: Replay the four sequences and `Really?!␠` without regressing Text Editor. Choose the strategy before committing the English word; never simulate Backspace to delete text.
- **R5.1b**: Insert the pending space once when the next letter starts composition, without guessing the language. Check `hello␠world␠`, `更新firmware␠版本`, `firmware，版本` and Tab prediction selection without duplicate spaces. Space confirms the preview once; Backspace cancels only the pending space, not the word.
- **R5.1c**: Test cursor movement, mouse clicks, focus changes, copy/paste and Enter. Never transfer a pending space elsewhere, delete manual whitespace or swallow shortcuts. A preview is not committed text.

R5.2 (d2.4): Verified remains the default. In Deferred, commit the word immediately and preview the separator as one preedit space with cursor 1. The first additional Space confirms it; only the next inserts another. Preserve a verified right-hand space without duplicating or stepping over it. Clear old preedit, commit, then publish new preedit. No automatic hybrid mode. Codex `method BB` on d2.3 did not reproduce in either isolated GTK version; d2.4 still needs owner testing.

## R6 · Click candidates, especially next-word predictions

2026-12-29 · Implemented; physical panel checks pending.

Apps such as Codex may bind `Alt+number` to their own shortcuts. A single left click on a visible candidate should select it directly during composition or next-word prediction, without requiring `Alt+1`–`Alt+5`. Keep existing keyboard controls.

### Acceptance cases

- **R6a**: In an app with an `Alt+2` conflict, show at least two predictions. With the first highlighted, click the second. Insert only the second prediction, once, in the original field without triggering the app shortcut. Apply R5 to English spacing and subsequent punctuation.
- **R6b**: During composition, click slot two on page two to select the seventh candidate overall. Hovering must not commit. After a focus change or candidate refresh, a stale click must not select a new item.

## RC1–RC3 · Option C: protect credible English intent

2026-12-29 · RC-v1 trial implemented. RC1–RC3 refer to discussion C1–C3, not the original A-stage C1–C3 tests. [Requirements](../development/keyboard_requirements.en.md) · [Acceptance](../development/TODO.en.md).

### RC1 · Touch typing and Shift

In Chinese priority, the best eligible full-code direct Cangjie character wins whenever one exists. Segmentation, correction, frequency and context cannot displace it. Preserve the first Cangjie choice, not legacy second/third collision keys. This goes beyond D1.1 R1 and is not current behavior.

Tap Shift alone to toggle priority without disabling either language. When both qualify, select the same pair and swap slots one and two only. Leave the tail unchanged. Release unused slots. English priority favors trusted exact words, then high-confidence corrections; never force weak English. If Chinese has a phrase but no full-code character, a trusted English correction can also lead that phrase in English priority; Chinese priority gives it no forced promotion. Ordinary completion does not qualify. English top-five reservation is separate.

| Case | Chinese priority first | English priority first | Check |
|---|---|---|---|
| `my` | 下 | my | Both exact; slot three onward unchanged |
| `mks` | 功 | 功 without extra evidence | Q1-B/C: weak literal remains selectable; membership alone is insufficient |
| `thsi` | 𦳰 | this | Adjacent swap, strong correction versus direct character |
| `wirm` | 國 | 國 | Q2-B: competing `firm`, `wire`, etc. cannot qualify by boosting; retain 国 |
| `funcition` | Normal ranking | function | Extra i; use a separate exact Chinese phrase collision fixture |
| `phqm` / `abmk` | 性 / 明天 | Same without trusted English | Keep 心生; prefix 明 does not qualify |
| `anmk` | 𨳨 | Same without trusted English | Keep 明天; reverses B2 top two, requiring a versioned baseline at implementation |

### RC2 · Confidence calculation

**Match type, confidence and rank score are distinct fields.** English evaluates whether a word plausibly represents the input; Fusion determines eligibility and placement. Do not compare raw frequencies across languages or interpret final rank scores as probabilities. Pinned list line 32811 contains `mks 418134`; observed English literal 943 versus 功 915. This proves membership, not intent.

| Class | Meaning | Protected slots |
|---|---|---|
| E1 | Trusted English exact, e.g. `my` | Eligible, before E2 |
| E2 | High-confidence correction, e.g. `funcition` → `function` | Eligible; can beat a full Cangjie character only in English priority |
| E3 | Weak literal, e.g. `mks` on a fresh profile | Ordinary; reassess with independent evidence |
| E4 | Completion, including completion after correction | Ordinary |
| E5 | Weak or ambiguous correction, e.g. English suggestions for `wirm` | Ordinary |
| E6 | Unrecognized raw text | Raw Enter, no fabricated candidate |

**Proposed computation, not fixed thresholds or a final formula:**

1. Preserve original input, output, match type, actual edits and dictionary version on English paths. Group by length and literal/correction. Use within-list log frequency or percentiles, general vocabulary, technical lexicons or explicit personal confirmations. Missing evidence is not strong evidence; do not blacklist `PCB` or `MCU` for lacking vowels. R3 routing is not lexical trust.
2. Try `S = lexical + domain − edit_cost − ambiguity`. Consider edits relative to length, adjacent swaps, repeats, omissions, neighboring keys and multiple errors. Frequency alone must not erase implausible edits. Compare distinct English outputs, not duplicate evidence for one word.
3. E1 needs an exact threshold. E2 requires both an absolute correction threshold and a margin over the runner-up distinct English correction. Even a lone candidate must pass the absolute threshold. Compute margin before ambiguity penalties to avoid double counting. Allow abstention. Start with tiers, not purported calibrated probabilities.
4. **Q1-B/C**: test B first (same exact threshold in both modes), then C (modest relaxation for borderline literals with extra evidence in English priority). Shift alone cannot turn every E3 into E1. **Q2-B**: optionally trial bounded English weight after qualification, never to qualify E5 or inflate the margin. Keep the tail fixed when both complementary slots are locked. Vary threshold and weight separately.
5. `--explain` should expose lexicon, literal/edit evidence, bucket, margin, tier, threshold version, mode offset and reasons for abstention. Replay fixed public fixtures only; support cold start and no personal reads or writes in private mode.

**Calibration and acceptance:** Pin dictionaries and separate tuning from held-out cases. Bucket short collisions, common words, technical abbreviations, short/long typos, ambiguity and empty results. Include a mock exact Chinese phrase against `funcition`, and test abstention on boosted `wirm`. Report full-code Chinese first-choice coverage (default Chinese priority, no manual overrides, denominator distinct inputs with eligible direct characters, target 100%), English false promotions, strong correction top-one accuracy, abstention, top-five and P99. Report counts and intended outputs per bucket; dictionary membership is not ground truth. Compare Q1-B/C before fixing coefficients, thresholds and boost caps. Never hardcode examples.

### RC3 · Context and personalization

RC2 first improves unprotected slots without history. RC3 then uses confirmed context, recent pairs and per-method preferences for slots three onward and released positions. Never alter Shift state or override RC1. Composition intent is separate from R4 post-commit prediction; this does not start D2 or F-pre.

## 2026-12-30 · Trial status

R3.1 and RC1–3 are in the local trial. [New ranks](../../research/rc1.tsv) change `anmk` to 𨳨 then 明天. R6: isolated IBus panel events passed for second-page slot two and prediction two. The protocol carries a slot, not a snapshot ID: focus and revision checks cannot identify a delayed event arriving after a newer page is already painted. Physical testing remains necessary. R5.1 is opt-in, not automatic client detection. Owner: Text Editor OK, Codex failed four times on the previous version; F13–20 and 26.04 not tried. See [results](../development/TODO.en.md).

## R7

**2026-12-31 · Insert-only mode tested; see gaps below.** [Requirements](../development/keyboard_requirements.en.md) · [Plan](../history/validation.en.md#r7). Report: `ly`, `ing`, `ed`, `ion` or `tion` typed against existing English may commit 补, an independent `in`, 沐 or `ion` instead. Test every row with **Tab and Space separately**. `+` separates existing text and newly typed keys, not a literal key. The result excludes trailing spacing, checked separately. A fragment need not be a standalone word. Do not hardcode the examples.

| ID | Existing + new → expected word |
|---|---|
| R7a | `quick + ly → quickly` · `slow + ly → slowly` |
| R7b | `work + ing → working` · `read + ing → reading` |
| R7c | `work + ed → worked` · `test + ed → tested` · `play + ed → played` |
| R7d | `update + d → updated` · `create + d → created` · `like + d → liked` · `move + d → moved` · `change + d → changed` |
| R7e | `act + ion → action` · `func + tion → function` · `sta + tion → station` |
| R7f | `word + s → words` · `work + s → works` · `test + s → tests` · `keyboard + s → keyboards` · `user + s → users` · `update + s → updates` |
| R7g | `box + es → boxes` · `watch + es → watches` |
| R7h | `develop + ment → development` · `kind + ness → kindness` |
| R7i | `fast + er → faster` · `fast + est → fastest` |
| R7j | `read + able → readable` · `access + ible → accessible` · `use + ful → useful` · `use + less → useless` |
| R7k | `Jeff + 's → Jeff's` · `don't` |
| R7l | `key + board → keyboard` · `user + name → username` · `firm + ware → firmware` · `data + base → database` · `some + thing → something` · `note + book → notebook` · `electro + nic → electronic` · `config + uration → configuration` · `micro + controller → microcontroller` |
| R7m | `LED + s → LEDs` · `MCU + s → MCUs` · `PCB + s → PCBs` · `GPIO + s → GPIOs` |

- **R7d/f:** A final `e` can take `d`, not an extra `ed`. Require combined-word evidence. `update + ed` must not auto-rewrite the stem or validate `updateed`. Single `d` and `s` must retain normal Cangjie behavior without context. R7k checks the apostrophe path, not a requirement to put contractions into the dictionary. Use independent fixtures for missing words and abbreviations; report real-dictionary misses separately.
- **R7n:** `update|` + `d` shows `updated`, consumes 1 and inserts `d` only before spacing. Verified → `updated␠|`; Deferred → `updated[␠]` (preedit cursor 1); Q2-B → `updated|` with Tab or `updated␠|` with Space. Also test an existing right space, manual Space, punctuation, number/click, raw Enter, Esc, invalidated selection and learning counts.
- **R7o:** Negative controls: line start, Chinese left context, `word␠|`, `word[␠]`, `USB|` + `ab` (明 remains selectable), disabled English, unknown context, selection, cursor/focus change, stale callbacks and private fields. Check preview cancellation → continuation and normal mixed input `更新firmware␠版本`.
- **R7p:** Boundary fixtures: `work|s` + `er` → `workers` (R7.2, no space inside); `run + ing`, `make + ing`, `happy + ly`, `study + ed/s` (R7.3). Do not silently rewrite existing letters or treat these as simple append successes. Record safe fallback separately until replacement editing is specified.

### R7 results · 2026-12-31

[Matrix](../../research/r7.tsv): 46 splits, Tab and Space separately. With fixed synthetic evidence all 46 pass. The pinned vocabulary supports R7a–k (including `don + 't` via the apostrophe path) and 8/9 R7l; `micro + controller` inserts standalone `controller`, not a joined match. All four R7m plurals lack lexical evidence: ordinary `s` selects 尸. Those five misses are negative controls, not successful continuations. R7n–o: selection/spacing and invalidation tests in [Rust](../../tests/r7.rs) and isolated desktop. R7p `work|s` + `er` inserts two letters before `s`; no automatic stem replacement. Actual ordinary choices for `update + ed`, `study + ed` are 沐; `run/make + ing` → `in`; `happy + ly` → 补; `study + s` → 尸. Do not treat them as successful inflections. No Codex acceptance.
