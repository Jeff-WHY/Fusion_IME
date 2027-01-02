# Personal Cangjie and English keyboard requirements

[繁體中文](keyboard_requirements.md) · **English**

2026-12-28 · Interviews Q1–Q33 and revisions complete · [Progress](TODO.en.md) · [Architecture](DEVELOPMENT.en.md)

Compare everyday Cangjie use against Gboard. Rank with keys, context and habits without a language switch. **It must work well on a new device or for someone with no history.** These requirements override the [historical Rime draft](../history/rime_cangjie_en_guide.en.md). See [research](../../research/README.en.md): build our own shared core but keep frontends and English replaceable.

## Current scope takes precedence over the full specification

- [Technology](../../research/runtime.en.md): Rust core, Chinese and shared ranking; prefer mature C/C++ for English. Python only for test scripts. Linux IBus first, leaving room to compare process models. Favor stability, low idle cost and isolation over language uniformity.
- 1A: offline Chinese and minimal shared interfaces. 1A.1 covers generations 3/5, Traditional to Simplified, exact `Z` and basic ranking. 1A.2 adds error tolerance and segmentation. Public data or fixtures only. No recent words, personal frequencies, user data, English dependency, Rime or desktop. No empty English slot.
- 1B: option C uses existing English dictionaries and correction libraries without Rime. Test mixed ranking and the mock third provider. Add recent memory and long-term personalization separately from the Chinese baseline.

## Delivery priorities (Q1, Q22)

Physical Linux keyboards first, Windows later. User priority is not dependency order.

| Rank | Original option | Feature | Scope |
|---|---|---|---|
| 1 | 3 | Both generations, both scripts, plausible alternate codes, English correction | Required |
| 2 | 2 | `Z` lookup and ranking | Required |
| 3 | 1 | Shared bar without switching | Required |
| 4 | 5 | Context and next words | After top three |
| 5 | 4 | Personal ranking | Important, never required to start |
| 6 | 6 | Continuous Chinese | Word units |
| 7 | 8 | Extensions | Grammar and newly discovered issues |
| 8 | 7 | Cross-platform consistency | No automatic sync required |

## Keys and candidates (Q4–Q11, Q19, Q25–Q26, Q28, Q30–Q31)

Commit means sending selected text to the application. Distinguish active composition from predictions after commit.

| State | Tab | Space | `1`–`5` | `Shift+1`–`Shift+5` | Enter |
|---|---|---|---|---|---|
| Composing with candidates | Highlight or first | Highlight or first | Page slot | Unbound | Raw input, original case |
| Prediction only | First | Space | Digit | After Chinese only, valid slots | Prefer passthrough |
| Neither | Normal | Normal | Normal | Unbound | Normal |

- In Verified mode, confirmed English immediately appends one space. Retain it before Chinese text; see R5 for punctuation. Chinese adds none. Confirmation itself never adds a second space; a subsequent explicit Space works normally. Raw Enter is not a selection.
- Confirm Chinese by character or word, allowing continuous input. Optimize two to four characters first. Confirm 明天 for `abmk`, then 去 for `gi`. No sentence prediction or unseparated cross-language stream required.
- English corrections stay suggestions until confirmed. Switch to a plain system keyboard for full bypass.

### Prediction shortcut policy · B

Only an active post-commit prediction with no composition or recent panel qualifies. Option B uses the last successfully selected segment’s source language, not its script, current priority or the prediction language. After Chinese, Shift + main-row 1–5 selects an existing slot; after English, preserve the layout symbol and normal punctuation handling. Tab selects the first after either. Unknown source, missing slot, stale revision, focus loss, cancellation, private or unacknowledged edit: no shortcut. Physical Alt+digits belong to the application. Plain digits, Space, Enter and navigation are not prediction selection. Composition, clicks and recent-panel controls stay independent.

## Candidate policy layer

The shared Rust core decides eligible paths, visible output, order and reserved positions. These are requirements, not a configuration schema; check [implementation status](TODO.en.md). Independent text settings must work at least on restart without recompilation, public table rebuild or GUI. Hot reload is optional.

| Control | Defaults and effects |
|---|---|
| Provider and language | Query only registered, enabled, triggered providers passing `can_handle`. Disabling one removes its paths only. A language ban spans all providers; check each mixed-provider result. |
| Variant generation | Traditional → Simplified on, reverse off. Generate one layer from eligible originals. Preserve originals, direction and source. Only a unique, distinct, clear mapping by default; never take the first ambiguous entry. |
| Hard output filter | Simplified allowed by default. A ban removes whole outputs containing Simplified-only characters, including direct, converted, phrase and future paths. Keep shared 明. Do not transliterate instead. |
| Soft weights | Independently adjust language, form, provider, match type and individual terms. Manual offsets start at zero. Demotion changes neither eligibility nor generation. |
| Top-five reservations | Independently disable Simplified and English guarantees without removing candidates or preventing natural top-five placement. Release unused slots; never invent replacements. |

Minimum distinctions with Cangjie alone, no independent hit or override:

| Setting | `wirm` | `wmgi` | `ab` |
|---|---|---|---|
| Default | 國 first, 国 in top five | 国 without 國 | 明 |
| Forward conversion off | No derived 国 | 国 selectable | 明 |
| Simplified demoted | 国 still protected | 国 eligible | 明 |
| Simplified reservation off | 国 may fall below fifth | 国 eligible | 明 |
| Simplified banned | No 国 | Neither 国 nor reverse 國 | 明 |

### Overrides and precedence

- Boost, pin or hide only existing eligible matches by current code and text. Boost 明天 for `anmk` without affecting `abmk`; hide 国 for `wirm` without affecting `wmgi`. Never add codes, change public data or fabricate learning counts.
- Disable, ban and hide beat pins, reservations, weights, history and prediction. Remove invalid paths before calibration and scoring. Display text once without accumulating duplicate preferences. Preserve valid provenance and callback data.
- **Provisional:** place valid pins first, then reservations, then fill by score. Count a pin satisfying a reservation once. Positions are global and one-based. Never duplicate or move a later pin back to page one. Declaration order wins collisions; losers return to normal ranking. Ignore out-of-range pins without holes. Use stable ranking when reservations compete for limited slots. Preserve defaults without overrides.

### Scope and recovery

- Apply provider, language and output checks to composition, literal codes, `Z`, prediction, recent words and future providers. Memory cannot bypass restrictions. Without a query code do not reuse prior code rules. Rank and reserve by context; recent words need not follow composition ordering.
- Settings change visibility, not history, personal codes or preferences. Stale snapshots, caches, late responses and callbacks cannot restore banned items. Restoring settings with identical data, history and context restores results. Raw Enter and whole-utterance dictation bypass policy.

## Default ranking (Q6, Q10–Q13, Q29)

With providers enabled and no overrides:

1. **Composition:** Traditional, Simplified and English share five slots. Keep a primary Traditional match and its clear Simplified counterpart in the top five, direct first. No reverse expansion. Show shared forms once. Reserve at least one place for plausible exact English, completion or correction. Fill by score. Never hard-switch on length or lowercase `z`; uppercase follows R3. Do not show meaningless raw codes as English; Enter still works.
2. **After a word (Q11-C):** reserve dynamically only for a plausible close-scoring prediction in the other language. Otherwise use scores. Never force cross-language generation or quotas.

Expect mixed use. Prefer combined judgment > recent habits > sentence context > long-term frequency (Q12-D>C>B>A), not fixed numbers. Strong context can override history. Per-application learning remains open.

### RC1–RC3 · Option C (RC-v1 trial)

Protect touch typing. Chinese priority defaults to the best full-consumption direct Cangjie character, excluding prefixes, variants, corrections and wildcard matches. In English priority, trusted exact words then high-confidence corrections may lead even a direct Chinese character or phrase. A dictionary hit alone does not qualify. Q1-B is the conservative baseline; compare Q1-C for borderline exact words. Q2-B excludes ambiguous corrections from protection even with a possible English boost. See [confidence design and cases](../feedback/RANKING_FEEDBACK.en.md#rc2--confidence-calculation).

A standalone Shift tap toggles priority across commits, cancellations, fields and apps until the next tap or logout. No toggles on chords, repeats or interrupted taps. Preserve R3, application shortcuts, private bypass, explicit navigation and raw Enter. Apply eligibility, hard bans and valid manual pins first. With both choices eligible and slots free, exchange only the first two, not the tail. Release unused protection; RC2/RC3 rank the rest. No mandatory second/third Cangjie collision positions. Do not infer a persistent mode change from selection or prediction.

## R7 — English word continuation (insert-only trial, 2026-12-31)

- **Q1-C:** At the start of composition, inspect only the adjacent English fragment to the left of an unselected caret at a word end. Rank credible **combined** words ahead of the normal RC1 winner even in Chinese priority, retaining valid Chinese alternatives. A suffix alone is insufficient. Keep hard bans, disabled sources, pins, R3/R3.1 on the *new input*, explicit navigation and Shift preference. No credible join → normal routing. This is editing, not R4 prediction.
- **Q2-C:** With reliable surrounding text, follow R5/R5.2 Verified or Deferred. An actual separator on the left or a pending space preview starts a new word. Cancelling the preview with Backspace may restore adjacency. Do not duplicate or skip existing right whitespace.
- **Q2-B fallback:** Without reliable surrounding text, only use an independently trustworthy same-field, uninterrupted engine-local word end (e.g. immediately cancelled preview). Tab appends the fragment only; Space appends it plus exactly one ordinary space. No dependable prefix → normal behavior, not a global change to Tab/Space. Never reconstruct arbitrary text from history.
- Show the full candidate, consume and insert only the new fragment once, never reinsert or delete the prefix. Learn at most the confirmed full word when allowed; never log surrounding text. Enter sends only raw new input; Esc cancels. Recheck before selection, invalidate on focus/caret/selection, edits, reset or lost evidence. No private context access. [Cases](../feedback/RANKING_FEEDBACK.en.md#r7) · [Plan](../history/validation.en.md#r7).

## Cangjie and `Z` (Q2–Q3, Q14–Q17, Q23–Q24, Q27–Q29)

- For more than five unconfirmed letters, Cangjie may offer phrases of two or more characters, including partial phrases, but no single-character prefixes on any page. This does not force English. Reevaluate on every edit.

- Accept generations 3 and 5 together and intuitive nonstandard decompositions. Derive Simplified only from direct Traditional by default. Preserve independent Traditional hits. Keep ambiguous originals without expanding every variant. Merge identical outputs with code provenance.
- Ordinary composition may add a few low-weight mistakes even with exact hits. Strong context can promote approximate hits outside protected slots; be conservative for one or two keys. `anmk` is an adjacent-key error for `abmk`, not a fixed alias.
- Prioritize shared alternate codes, variants and rare characters against Gboard coverage. Later allow personal codes in a separate manual text file. Treat configured aliases as valid. No shortcuts, editor or glyph creation required.
- `Z` names the key; examples use `z`. Preserve literal table hits separately. In codes without literal `z`, each wildcard replaces one root anywhere, including consecutive positions. `bkzzf` has length five with positions three and four unknown. Variable lengths are low priority.
- Known roots may also be wrong. Find exact known-position hits first, then a few labeled approximate results such as one wrong known position. Test relaxation and ranking without losing exact recall.
- Aim for top-five discovery while paging through every eligible exact hit. Test raw recall separately from filtered visibility. Forgotten characters may be uncommon for the user; combine quality, context and general frequency.
- Only wildcard searches show full Chinese roots and letters: `= 明 日月 (AB)`. `=` means correct length and all known positions; `≈` means relaxed. Unknown positions are not errors. No per-key boxes or highlights. Prefer the matching full code among alternatives. English containing `z` still competes.

## English, data and resources (Q18, Q20–Q21)

- Cover adjacent keys, transpositions, omissions, insertions/repeats, visual similarities, common misspellings and multiple errors (A–F, I). Defer grammar and tense. Homophones not required.
- Start with tables and statistics. Target resident core RAM below 300 MB, not an SSD cap. See [offline results](TODO.en.md); platform P99 is still pending. No GPU needed. Do not let prediction block typing.
- Learn offline word counts, adjacent pairs and bounded N-grams. No full sentences or raw key logs. Exclude identifiable password and sensitive fields. Allow pausing, individual deletion, export and backup.
- Separate shared dictionaries, personal aliases and learning. Exclude private data from sharing by default. Prefer portable formats; automatic Linux/Windows sync optional.

## Prototype acceptance cases

Default settings; see [policy matrix](TODO.en.md#policy-matrix) for toggles, conflicts and recovery. These are expectations, not test results.

| Scenario | Expected |
|---|---|
| Fresh profile, `mwyl` (3), `mwsl` (5) | Both find 面 without duplicates |
| `abmk`, `anmk` | Exact 明天 for the first, recoverable for the second. Then select 去 from `gi` for 明天去 |
| `wirm` (田戈口一) | Example: 國, 国, wire and two by score. `wire` is not pinned. Hide raw `wirm` but allow Enter |
| `wmgi` (田一土戈) | 国 first, no derived 國, score the rest without forced English |
| `hello`, `world` | `hello␠world␠` where ␠ is a space |
| 更新, `firmware`, 版本 | `更新firmware␠版本` |
| `functoin` with `function` first | Tab → `function␠`; separate Enter run → `functoin` |
| Five composition items | Tab/Space selects highlight, initially first. `2` selects page slot two |
| Five predictions, separate runs | Tab selects first, `Shift+2` second after Chinese, `2` a digit, Space only a space |
| `zb` | `= 明 日月 (AB)`; label relaxed known positions `≈` |
| `bkzzf` | `= 鷄 月大竹日火 (BKHAF)` in top five, not 雞 or 鸡 |
| `zoom`, `size` | Keep English despite `z`. Ordinary Cangjie has no full-code hint |

Replay fresh and learned profiles. Record top-one and top-five accuracy and page turns. For regressions capture context, keys, expected output, actual candidates and version.

## Extension interfaces (2026-12-28)

Reserve boundaries now, not all features. Example actions and bindings are unverified. Providers receive composition and allowed context; shared ranking deduplicates and reserves without a slot per language. Load independent open-source speech recognition on demand without blocking typing or entering the dictionary or bar. Bind named actions by state, key and press/release. Disabled features do not intercept keys. No keyboard brand required.

### Provider contract

Phase 1 uses a registry, not two hardcoded engines or a Pinyin branch. Configure each provider's enablement, automatic or shortcut trigger and score calibration. Check feasibility only after gates. Calibrate to comparable scales before common merge, ranking, display, memory and commit. Voice remains independent.

| Method | Responsibility |
|---|---|
| `initialize` | Read settings; initialize resources and composition |
| `can_handle` | Check input and allowed context; skip if false |
| `query` | Return zero or more standard candidates without drawing or committing |
| `reset` | Clear temporary state on completion, cancellation or disable |
| `on_select` | Optional internal state callback. Only the core consumes input, decides commits and notifies memory |

| Field | Meaning |
|---|---|
| `text` | Selected output |
| `provider_id` | Origin such as Cangjie or Pinyin |
| `language` | e.g. `zh`, `en` |
| `script` | `Hant`, `Hans`, `Latn`, not per-character exclusivity |
| `match_type` | Exact, completion, approximate, etc. |
| `score` | Provider calibration and shared ranking input |
| `consumed_length` | Input characters consumed from the unconfirmed prefix, not output length |
| `comment` | Optional display annotation, never parsed for provenance |

Pinyin is a Chinese provider, not a fourth quota. Merge identical text while retaining each path's evidence, length and callback identity. Select only the winning path once. Partial selection consumes its prefix and requeries the remainder.

### Mock third provider acceptance

Freeze the 1B Cangjie/English baseline first. Add only a test module, registration and settings. No core, existing provider or frontend edits. Use fixtures and offline replay, not real Pinyin or downloads.

| Case | Pass condition |
|---|---|
| Trigger | Auto: `ming` → 明, `mingtian` → 明天, `zhongguo` → 中國 selectable. No participation before shortcut activation; false `can_handle` skips `query` |
| Ranking | Same bar. Change only mock calibration to verify relative rank. No special slot |
| Overlap | Mock `ab` → 明 overlaps Cangjie. One item, two traceable paths. Make mock win: one callback, one commit, one learnable event to fake sink, no real history |
| Navigation | At least six mixed items. Cross pages with `↓`, `↑`. Test Tab, Space and page digits separately against highlight or target |
| Partial and reset | Also offer 明 for four keys of `mingtian`, then 天 for `tian`. Total 明天. Cancel midstream separately with no residue |
| Disable | Same initial history and context: restore baseline candidates, order, keys and commits |

This verifies only this extension boundary, not zero changes for every future provider.

### Dual keyboards and dial

- Keep NuPhy Node75 typing normally without firmware changes. A hot-pluggable macropad adds shortcuts and a dial to the same session. All basics remain available without it.
- Level 1 distinguishes keycodes, not devices. Example: `F13` recent words, `F14` dictation, counterclockwise/clockwise/press sends `F15`/`F16`/`F17` for previous/next/confirm. Same code means same action on either device. Pass unbound events through.
- Level 3 optionally adapts custom HID events to these actions with origin, press/release or step count. No custom main keyboard protocol. One event path per control. Disconnect releases held state and cancels that device's held recording.
- Q33 idea only: turn to select and press to confirm in composition, prediction and recent panel. Open recents when idle; press to finish recording.

### Bar and arrows (Q31)

Horizontal by default, optionally vertical independently of keys. Place below caret, above when needed, shift inward at edges and avoid obscuring input. Test four corners, long English and full `Z` hints.

Customizable layout B by default. Five per page. Repeated or held `↓` crosses pages item by item; `↑` reverses. With eight or more items, seven downs from first reach item eight (page two, slot three); Tab confirms it. Up from six reaches five. Test holding down past five.

| State | Left/right | Up/down | Confirm or cancel |
|---|---|---|---|
| Composing with results | Edit; optionally right at end advances if simple | Previous/next across pages | Tab/Space highlight or first; Enter raw |
| Predictions only | Application | Application | Clear stale predictions on movement. Apply Tab and Shift+digit policy |
| Recent panel | Previous/next page | Previous/next item | Enter confirms; Esc restores |
| Idle | Application | Application | Pass through |

### Short-term memory

May precede personalization. Sizes are suggestions.

- MRU: 100 eligible confirmed terms, deduplicated and moved to front. Filter or demote low-reuse entries only for `recent.open`, never delete them (Q32-C). Slightly boost only current matches during composition.
- Separately track 200 recent adjacent selected pairs such as 更新 → firmware. Boost existing plausible predictions only. Recency alone is not prediction. Break pairs on field or sentence boundaries. Use base ranking without history.
- No long-term database dependency. Persist both across restarts in small local files by default. Restrict access, allow clearing and never share with settings. No history reads, writes or display in sensitive/private contexts. Exclude raw keys and dictated sentences.

### Independent dictation

- `voice.toggle` → record → open-source recognition → commit once at original location after completion. Provisionally no automatic English space, candidate ranking, recent memory or separate personal training. Evaluate engine personalization separately.
- Test Cantonese, Mandarin and English code-switching in actual mixed utterances, not three isolated languages. Show status or a separate draft, never incremental application edits.
- Ignore key repeats. Esc cancels. Stop and discard on focus change. Prompt to confirm or cancel pending composition rather than submitting it. Offer push-to-talk only with reliable release events.

### D1 provisional editing rules

Unbound printable ASCII (including `6` and `.`) during composition commits the original remainder after any selected fragments, then passes the key through. Backspace at the start of preedit does not delete application text. Shift+Tab and application shortcuts pass through. Password, PIN and private fields bypass the test engine.

D1.1: R1 prioritizes full direct Cangjie characters over same-code two-character splits only. R2 Backspace undoes the latest partial selection at its original remainder, otherwise edits the remainder first; Esc cancels all. Callbacks wait for final confirmation. R3 any uppercase letter in the unconfirmed input permits English only, including Z. R5 only moves a verified automatic space around punctuation; preserve manual whitespace and raw Enter. Accept actual Unicode punctuation without new bindings; pair quotes, keep word-internal apostrophes. If ownership is uncertain never delete. See [examples](../feedback/RANKING_FEEDBACK.en.md).

R3.1: all uppercase, even one letter, keeps editable raw composition with no lookup. Space commits it with one space; Tab, Enter, digits and punctuation commit it and pass the key once, without learning. Mixed case stays English-only. RC1 supersedes old `anmk` ranking: 𨳨 first, 明天 second. Shift alone toggles Chinese/English priority within the running engine. R6: left-click a page slot or prediction, not hover. R5.1 optional deferred mode holds a separator until the next letter or selection. English punctuation stays attached; Chinese punctuation drops the pending space. Backspace cancels it. Movement, focus loss, shortcuts or Enter discard it when reported. No simulated deletions.

R5.2 (d2.4): Verified remains the default. In Deferred, commit the word immediately and preview the separator as one preedit space with cursor 1. The first additional Space confirms it; only the next inserts another. Preserve a verified right-hand space without duplicating or stepping over it. Clear old preedit, commit, then publish new preedit. No automatic hybrid mode. Codex `method BB` on d2.3 did not reproduce in either isolated GTK version; d2.4 still needs owner testing.

### F-pre-B

Old `boost.code.text`, `hide.code.text` and `pin.code.text` still apply across providers. Insert a provider ID before the code to scope a rule. Filter inactive paths, derive variants, then apply hard bans and hides before scoring. A scoped hide removes only matching paths. Global and scoped boosts add once per matching path, never across duplicates. Merge by text using the best surviving path (stable ties). A scoped pin requires that winner; it cannot swap callback identity. Global and scoped pins share declaration order: first available valid placement wins, conflicts and out-of-range positions are ignored. No code-specific rules in recents or predictions.

Opt-in history writes a separate `recent.tsv.v2` (plaintext, 0600 on Linux); legacy `recent.tsv` has unknown provenance, stays untouched and is not used for suggestions. No import or guessing. Unknown v2 formats disable memory without rewriting. Only explicit `clear` removes both files. `W` and `P` rows record selected text and each winning language/provider route, not codes. Multiple routes can coexist; deduplicate visible text after checking all segments. Public `zh:*` / `en:*` requires an active provider for that language. Learned composition bonuses match the exact provider and language. Private mode bypasses lookup and learning. Single-writer only; cross-application shared profiles are not implemented.

Explicit navigation includes returning to the first slot. Preserve the chosen text across repeated Shift swaps until the composition changes. Unknown words with uppercase inside (excluding first and last) are not guessed as spelling corrections or completions. Exact dictionary matches retain case.

Linux IBus d2.8: uppercase preedit remains editable. For plain Space, or Space immediately after a handled uppercase letter while the same Shift is still down, commit the all-caps raw composition and exactly one manual space together. Do not forward this Space again, learn it or apply automatic punctuation spacing to it. Standalone Shift+Space and other modified shortcuts still pass through. This adapter-specific ordering does not change the core event or Windows contract.
