# Development and module boundaries

[繁體中文](DEVELOPMENT.md) · **English** · [Fusion IME](../../README.en.md)

The desktop sections cover `main` and `codex/testing-b2`, not the inherited desktop snapshot on `codex/core`. For P1 artifacts see [setup](../install/DICTIONARY_INSTALLATION.en.md). With cached Rust dependencies and IBus development headers, `packaging/desktop.sh` builds and checks the Ubuntu package and Arch source kit.

## Offline CLI · A1–B2.1

Run from the repository root with Rust 1.100 and Cargo (RustCrypto `sha2` verifies data in-process). Supply the public directory explicitly. Use the filenames and pinned versions in [sources.tsv](../../research/sources.tsv): both Cangjie tables, essay and OpenCC TS. Default B2 also needs the Cantonese word file. Supply ST for classification, ban or reverse conversion, and the SymSpell frequency file for English. Use `--exact` for A5-style single-character retrieval without phrases or English. Local `data/` is ignored; for a fresh checkout see [data preparation](../../research/README.en.md#reproduction-and-next-steps) and substitute your directory below.

```bash
cargo fetch --locked
cargo build --release --locked --offline
target/release/keyboard interactive --data data --config policy.conf
target/release/keyboard query wirm --explain --data data
```

Try `mwyl`, `mwsl`, `ab`, `wirm`, `wmgi`, `zb`, `azc`, `bkzzf`, `zz`. Press Enter after each. `:n` / `:p` move by five; `:e` toggles details for subsequent output; `:q` quits. `:convert`, `:ban`, `:reserve` toggle generation, exclusion and first-match counterpart reservation for the next query. [Text defaults](../../policy.conf) use `key=true` or `key=false`. One-shot `query` prints every candidate. Explanations include rejected paths for diagnostics, not selection.

Normal lines replace the composition. `:keys` continues it; use `Esc` first to start fresh. These are simulated keys, not terminal shortcuts. `commit` is output, `pass` delegates the key, `learn` is eligibility only. No keyboard hooks or saved input.

```text
:keys Esc anmk 2 gi Space
:keys Esc functoin Tab
:keys Esc functoin Enter
:keys Esc hello Tab world Space
:keys Esc mlwkydhml Tab firmware Tab llhedm Tab
:keys Esc zb Down Down Tab
```

- `Chinese` concatenates complete Cangjie aliases for 2–4 characters, indexes essay and Hong Kong words without counting pronunciations, and offers partial prefixes for longer input. A single substitution is allowed for 3–20 letter phrase codes. Z keeps all exact hits, then after global policy normally adds up to 12 one-known-position errors (`≈`).
- `English` uses the pinned frequency list for exact and prefix search. On Linux an optional local `aspell -a` worker (US English, empty home) supplies spelling suggestions, checked against the list and bounded edits. Above five letters, single-character Cangjie prefixes are excluded. If Aspell is missing or returns no usable correction, long inputs can still match words sharing their first two letters within two edits. From eight letters, a corrected long word may also suggest up to four completions; no frequency file means Chinese only. See [local versions and limitations](../history/validation.en.md#b2-replay).
- [Configuration](../../policy.conf): triggers `auto` / `manual` (`:trigger english`, `:trigger auto`), `:reverse` toggles unique ST generation. Calibration adds provider offsets to match bases plus rounded log₂(1+frequency) ×10 Chinese or ×5 English; derived paths cost 100. Five `weight` axes and code-only `boost` use signed integer points. `hide` and hard bans precede scoring. Merge equal text by best path, preserving evidence. `pin` uses absolute one-based positions, first declaration wins. Reserve eligible counterparts and English in remaining top-five slots. `--explain` reports path scores, rejections and changes. [Classification limits](../history/validation.en.md#a5-baseline) still apply.

## 1. Build the index before offline queries

```text
Pinned public data → verify source and SHA-256 → parse per format → merge and check → read-only index
  ├─ code → form, source, original order, notes
  ├─ form → full codes by generation
  ├─ length and position → wildcard search
  └─ public character/word frequencies and Traditional-to-Simplified mappings
```

- Rust builds the production index using only inputs needed at that stage. Separate acquisition from lookup. Default tests use fixed fixtures, not the network, old `/tmp` data or user settings. Verify full runs separately against the [manifest](../../research/sources.tsv); never silently substitute newer data.
- Merge by code and original form, keeping both sources. Split generation 3 on ASCII whitespace and generation 5 on tabs. Never trim forms generically: `zxaa` maps to U+3000. Keep symbols, literal `z`, variants and alternate codes. Report unsupported formats with source locations rather than dropping entries.
- Persist format version and source digests if caching. Build and validate a temporary file before replacement. Retain a good old version or fail explicitly. Keep private data out. Review licenses before distribution.

## 2. One session handles each key

```mermaid
flowchart TD
    A[Replay or frontend] --> B[Session: focus, privacy and bindings]
    B -->|pass through| X[Application]
    B -->|composition changed| C[Enabled and triggered providers]
    C --> D[Chinese: literal, wildcard, fuzzy, segmentation]
    C --> E[English: exact, completion, correction]
    C --> F[Other registered providers]
    D --> G[Shared policy: generate, filter, rank and fill by context]
    E --> G
    F --> G
    G -->|composition| H[Paged snapshot]
    B -->|navigation| H
    H -->|confirmed and current| I[Winning path and consumed length]
    I -->|suffix| C
    I -->|complete| T[Check focus, policy version and eligibility]
    T -->|valid| J[Commit decision]
    B -->|raw Enter| J
    B -->|voice action| V[Dictation controller]
    V -->|complete and focused| J
    B -->|open if permitted| R[Recent history]
    R --> G
    G -->|recent| M[Recent panel]
    M -->|select| T
    J --> K[Frontend commits once]
    K -->|eligible selections only| L[Recent memory and prediction]
    L -->|predictions| G
    G -->|credible| P[Next words]
    P -->|Tab or eligible Shift plus digit| T
```

Branches do not require threads. 1A queries Chinese only; 1B adds English, mocks and offline replay. See [TODO](TODO.en.md) for desktop, real memory and voice stages.

### Lookup and ranking

1. The session owns raw input, a lookup copy, composition cursor, selected segments, highlight and focus/query serials. Normalization must preserve case for raw Enter. Neither case nor length switches languages.
2. The registry selects configured providers before `can_handle` and `query`. See the [eight fields and callbacks](keyboard_requirements.en.md#provider-contract). Providers do not handle selection keys, shared learning or commits. English returns batches. Do not truncate each source to five.
3. Preserve literal and equal-length wildcard paths separately. `=` matches length and known positions; `≈` relaxes known positions. Literal `z` is not unknown. Later fuzzy search and segmentation continue even on exact hits like `anmk`. Return raw evidence and mappings without baking conversions or exclusions into tables.
4. Apply one policy version and [precedence](keyboard_requirements.en.md#overrides-and-precedence). Display only eligible items. On public fixtures, `--explain` should trace generation, exclusions, calibration, weights, pin/reservation conflicts and final position. Never persist real input.
5. Keep order stable for the same query and policy. Navigation neither learns nor reranks. Item 8 is page 2 slot 3. Invalidate snapshots on new input, focus or effective configuration changes. Check versions before even partial selection, not after callbacks. Stale indices must not select new items.

### Policy and data boundaries

```text
Provider/language gates → query → optional variants → filter paths, banned outputs and hides
→ calibrate and weight → deduplicate text → valid pins → contextual reservations → fill and paginate
```

- Store original form, provider, conversion direction and callback identity on paths, not in `comment`. Drop only invalid paths unless text itself is banned. Keep provider, length, annotation and callback consistent with the winning path. Never sum duplicates or break ties by hash iteration. Refill released slots; displaced eligible items remain pageable.
- `script` is not per-character classification. Version classification evidence and document coverage and ambiguity for exclusive, shared, non-Han and unknown forms. ST maps 面 to 面 or 麪; membership alone cannot imply a ban. Check entire phrases, mixed output and assembled partial selections. Report gaps rather than silently disabling filters or claiming complete coverage.
- Separate policy, public index, personal codes and learning. Validate configuration atomically and report errors. Recheck predictions and recent words at display and selection without regenerating forms. Retain provenance, not raw keys. Composition Enter bypasses policy; panel Enter does not.

### Selection, cancellation and commit

- The core decides whether to consume events, change state or commit. The frontend translates and executes once. Never both forward and emit the same key.
- Notify only the winning path once. For composition enforce `0 < consumed_length ≤ unconfirmed input characters`. Only the core consumes the prefix. Buffer partial selections and query the suffix before prediction. Apply spacing on completion, learn only after commit. In 1B count events in a fake sink without private writes. Prediction and recent items need no positive length.
- New input replaces old predictions. Reset affected providers and snapshots on completion, cancellation, disable or focus loss, not prematurely during partial selection.
- Raw Enter and completed voice bypass selection, spacing and learning. Dictation shares only actions and commit output. Discard cancelled or unfocused results. Never read, write or display history in private or sensitive fields or log raw keys.
- Follow the [key tables](keyboard_requirements.en.md). Only composition uses vertical arrows to cross pages. Predictions leave document navigation alone. The recent panel has separate controls; closing it must not transfer composition to new focus.

## 3. Platform boundary

Tests and CLI call Rust without IBus. The Linux pilot uses IBus; compare in-process C ABI and separate-process IPC independently of calling C/C++ for English. Consider Fcitx5 only if IBus falls short. Windows TSF has a separate preview branch; system acceptance is pending. See [runtime](../../research/runtime.en.md).

## 4. Open decisions

These do not block 1A.1. Confirm or explicitly mark provisional before writing stage tests:

- **1A.2:** contextual choice among ambiguous variants and reservations for wildcard-derived Simplified forms. 1A.1 only adds unambiguous counterparts of direct codes.
- **1B:** Tab/Space with no candidates, digits for empty slots and Enter/Esc after partial selection. Never silently lose or duplicate text.
- **Desktop:** prediction confidence for taking Tab, pending composition on panel confirmation and voice cancellation when the cursor moves within the same focus. Test simulated events before real desktops.

### Provisional 1A.2 / 1B boundaries

Generate only unique mappings, never variants or reservations for wildcard hits. Empty Tab/Space or an empty number slot commits selected segments and raw remainder before passing the key through. After partial selection Enter commits the same without learning, Esc/focus loss cancels everything. Left/right edit the remainder; right at end does not navigate. Predictions are fixtures only.

## D1 isolated IBus prototype

[Build](../../desktop/build.sh) links the [Rust adapter](../../desktop/bridge.rs) with the [IBus class](../../desktop/ibus.c) in one process. Only the current five-item horizontal page crosses the synchronous boundary; the core retains all matches. The desktop constructor shares immutable results for `zzz`, `zzzz`, `zzzzz` (lowercase only), invalidated on source or configuration changes. Never cache private input. The [isolated harness](../../desktop/isolated.sh) uses a temporary home, private bus, built-in spelling and no system registration. [Status and tests](../history/validation.en.md#d1-isolated-tests).

D1.1: R1 prioritizes full direct Cangjie characters over same-code two-character splits only. R2 Backspace undoes the latest partial selection at its original remainder, otherwise edits the remainder first; Esc cancels all. Callbacks wait for final confirmation. R3 any uppercase letter in the unconfirmed input permits English only, including Z. R5 only moves a verified automatic space around punctuation; preserve manual whitespace and raw Enter. Accept actual Unicode punctuation without new bindings; pair quotes, keep word-internal apostrophes. If ownership is uncertain never delete. See [examples](../feedback/RANKING_FEEDBACK.en.md).

[Spacing](../../src/spacing.rs) retains a one-shot fingerprint of expected context, not document contents. IBus must report surrounding text after commit, unchanged focus and cursor, no selection and an adjacent owned space. Otherwise pass the punctuation unchanged. The CLI does not edit external text. The desktop adapter asks for Unicode punctuation, not an ASCII-to-Chinese shortcut. Manual verification and [replay results](TODO.en.md) are separate.

## RC-v1 · 2026-12-30

R3.1: all uppercase, even one letter, keeps editable raw composition with no lookup. Space, Tab, Enter, digits and punctuation commit it and pass the key once, without learning. Mixed case stays English-only. RC1 supersedes old `anmk` ranking: 𨳨 first, 明天 second. Shift alone toggles Chinese/English priority within the running engine. R6: left-click a page slot or prediction, not hover. R5.2 Deferred uses a space-only preedit (cursor 1). English punctuation stays attached; Chinese punctuation drops the pending space. Backspace cancels it. Movement, focus loss, shortcuts or Enter discard it when reported. No simulated deletions.

`desktop/install.sh memory deferred` opts into the experimental separator for **all** apps, `desktop/install.sh memory verified` restores the default (use `install` instead of `memory` to disable history). The word is committed immediately; the trailing space is not in copied/sent text until materialized. A space-only preedit previews the separator. Space confirms it once; a second Space inserts another. When a right-hand space is known, leave it in place without advancing the cursor. Clients that do not signal cursor moves may leave a pending separator. No guarantee for Codex until retested. Use `:shift` in the CLI, `query my --english-first --explain --data data` for ranking evidence. `trusted_word.hi=true` is a Q1-C example; `english_bias=0..20` is experimental and defaults to 0.

## F-pre-A / F-pre-B

[ZhResources](../../src/zh_lexicon.rs) shares immutable surfaces, frequency, source and [Forms](../../src/policy.rs) evidence by reference. The [Cangjie provider](../../src/chinese.rs) keeps method-specific code → row indexes. `MethodFamily` is descriptive; only the provider determines legal codes.

```ini
boost.cangjie.anmk.明天=100
hide.cangjie.wirm.国=true
pin.english.functoin.function=1
```

Old `boost.code.text`, `hide.code.text` and `pin.code.text` still apply across providers. Insert a provider ID before the code to scope a rule. Filter inactive paths, derive variants, then apply hard bans and hides before scoring. A scoped hide removes only matching paths. Global and scoped boosts add once per matching path, never across duplicates. Merge by text using the best surviving path (stable ties). A scoped pin requires that winner; it cannot swap callback identity. Global and scoped pins share declaration order: first available valid placement wins, conflicts and out-of-range positions are ignored. No code-specific rules in recents or predictions.

Opt-in history writes a separate `recent.tsv.v2` (plaintext, 0600 on Linux); legacy `recent.tsv` has unknown provenance, stays untouched and is not used for suggestions. No import or guessing. Unknown v2 formats disable memory without rewriting. Only explicit `clear` removes both files. `W` and `P` rows record selected text and each winning language/provider route, not codes. Multiple routes can coexist; deduplicate visible text after checking all segments. Public `zh:*` / `en:*` requires an active provider for that language. Learned composition bonuses match the exact provider and language. Private mode bypasses lookup and learning. Single-writer only; cross-application shared profiles are not implemented.

## Prediction shortcut policy · Linux d2.6

Only an active post-commit prediction with no composition or recent panel qualifies. Option B uses the last successfully selected segment’s source language, not its script, current priority or the prediction language. After Chinese, Shift + main-row 1–5 selects an existing slot; after English, preserve the layout symbol and normal punctuation handling. Tab selects the first after either. Unknown source, missing slot, stale revision, focus loss, cancellation, private or unacknowledged edit: no shortcut. Physical Alt+digits belong to the application. Plain digits, Space, Enter and navigation are not prediction selection. Composition, clicks and recent-panel controls stay independent.

Use `./desktop/install.sh memory` for predictions (`memory deferred` for space previews). The installed engine loads **`~/.local/share/keyboard-test/policy.conf`** on startup, not the repo copy. Old files need no changes. Add missing keys or edit existing lines once; malformed or duplicate values are rejected. Remove the three lines to restore defaults, then log out and back in. Before downgrading to d2.5 remove these lines because the older parser rejects them. `all_languages` extends number shortcuts to English; `none` disables number shortcuts only; `false` disables prediction Tab only. In Verified mode try `ab Space Shift+1` → 明天, `mlwkydhml Space Shift+1` → 更新firmware␠, `hello Space Shift+1` → hello!␠ on a compatible US client, and `hello Space Tab` → hello world␠. Choose the shown slot if learning reordered predictions.

```ini
prediction.shortcut_scope=chinese_only
prediction.shortcut=shift
prediction.tab=true
```

Adapter contract: inspect `Session::prediction_snapshot()` and `permits_number(1..=5)` or `tab`. Map the captured revision with `prediction_key` through spacing, or use `select_prediction(revision, slot)` for a semantic selection. `Key::Alt(n)` is a legacy semantic alias, not a physical binding. Clicks use zero-based `click_key`. For delayed hosts wrap one event in `prepare_edit` with a unique nonzero ID; do not publish predictions or apply learning until `confirm_edit(id)`. On failure or timeout call `abort_edit`; the adapter owns deadlines and edit ordering. `enable_session_recent` is RAM-only. Linux still uses synchronous events. The declared US IBus layout supplies unshifted digit positions, not hardcoded punctuation. Shortcut labels depend on the host panel. TSF integration remains separate.

## R7 · Editing a word in a field

Place the cursor directly after `update`, type `d`, then Tab or Space. The first candidate is `updated`; only `d` is inserted before spacing. Verified adds a space, Deferred previews it, and an existing right space is not duplicated or crossed. `work|s` + `er` inserts only `er`. A pending separator starts a new word; Backspace cancels its preview. Without surrounding text, the only fallback uses the engine's uninterrupted, just-cancelled preview: Tab adds no space, Space adds one. Standalone CLI lookup has no document context.

Pass each event through `Spacing::key` / `punctuation` with current `Context`, forward context changes to `observe`, invalidate on interrupted focus, and use `click_key` plus spacing for selection. `Match::Continuation` displays the merged word but consumes only new input. The provider checks its local lexicon, not Aspell or history. A context fingerprint is checked at selection. Stale choices are discarded without committing. The existing ACK path learns only the confirmed full term, never the rest of the field. See [R7 limitations](../feedback/RANKING_FEEDBACK.en.md#r7).
