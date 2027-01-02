# Fusion IME architecture discussion: shared Chinese resources, independent decoding and correction

[繁體中文](FUSION_ARCHITECTURE.md) · **English** · 2026-12-29 · Proposal, not an implementation or release commitment

**Share what people mean, not how they type it.** 明天 is a shared word. Whether `anmk` might be a mistyped `abmk` is for Cangjie to decide. Other methods must not inherit that correction.

The owner primarily uses Cangjie and English and wants to test Cangjie and Quick independently. **The owner knows neither Pinyin nor Jyutping.** Those methods are considered for other users and future extensibility, not for automatic enablement, immediate development or pronunciation testing by the owner. See [requirements](keyboard_requirements.en.md), [current design](DEVELOPMENT.en.md) and [progress](TODO.en.md). This proposal does not change D1/D2 status.

See [Git handoff](GIT_WORKFLOW.en.md) and [modules](DEVELOPMENT.en.md) for current ownership and interfaces. The following is proposed design.

## D2: offline next-word prediction and optional models (2026-12-31 proposal)

**D2 asks what word is likely to follow a successfully committed word, not whether a large language model (LLM) is built in.** For example, suggest `firmware` after 更新. This differs from composition ranking, R7 within-word continuation and the recent-words panel. This proposal does not change [D2 status](TODO.en.md) or existing key bindings.

- **Mainline: local prediction.** Establish a cold-start baseline with licensed public word-pair statistics, then optionally use recent personal pairs to rerank plausible candidates. Control prediction display separately from recording personal history. Show nothing without a credible suggestion. Current `Recent::predictions` only reweights public candidates; Chinese word suffixes and four demo pairs do not establish general prediction quality.
- **Extension: reserve only a prediction interface.** A self-hosted model could be connected later. No deployment, training, network port or model loading is required. Request asynchronously only after successful commit; never wait in `Provider::query`, key handling or commit. Default off; use only minimal explicitly authorized context and send nothing from private or sensitive fields. Results must pass candidate policy and may neither commit nor write learning records directly. Discard timeouts, failures and stale snapshots without moving visible choices.
- **Acceptance:** On the same machine and held-out Chinese, English and mixed sequences, compare the public baseline, recent-pair adjustment and then the optional model. Report timely top-one and top-five hits, keystrokes saved, P99 key and commit latency, and memory separately. Suggestions arriving after the next input do not count as hits. Typing and local suggestions must still work without the model.

## One core, three ways to use it

| Working name | Enabled scope | Independent checks |
|---|---|---|
| Cangjie IME | Cangjie, Quick or both | Tables, collisions, known roots, personal aliases |
| Fusion Chinese IME | Selected Chinese methods without English | Overlapping paths, Chinese frequency, correction isolation |
| Fusion IME | Chinese, English and eventually other languages | Mixed ranking, cross-language preferences, reservations, selection and commit |

These are configurations of one library, not three engines. Standalone CLIs and the integrated app register the same providers. Fusion should not launch a separate Cangjie CLI. Identical data, settings and provider sets should produce identical results. Adding English may change final positions, but raw evidence must remain traceable.

```mermaid
flowchart TD
    A[Composition and allowed context] --> B[Registry: enablement and triggers]
    B --> C[Chinese: shape or sound]
    C --> D[Cangjie and Quick: independent decoders and correction]
    C --> E[Pinyin and Jyutping: independent decoders and correction]
    D --> F[Shared Chinese vocabulary and context scoring]
    E --> F
    B --> G[English spelling, completion and correction]
    F --> H[Fusion candidate policy]
    G --> H
    H --> I[One candidate bar, selection and commit]
```

These are responsibilities, not required processes or packages. Voice remains independent. Chinese may group evidence, but **must not pre-truncate to five Chinese candidates** or discard other valid paths. Global policy handles enablement, variants, hard filters, calibration, weights, deduplication, pins, top-five reservations, refill and pagination. Consume input and call back only once via the winning path; do not duplicate commit or learning events.

## Classifying Chinese methods

Separate input alphabet, method family and output language. Cangjie, Quick, Pinyin and Jyutping can all use Latin letters, so “pictographic vs Latin” would overlap.

| Family | Examples | Method-specific decisions |
|---|---|---|
| Shape-based | Cangjie 3/5, Quick, Wubi, Array, Boshiamy, Stroke | Decomposition, length, first/last roots, collision order, meaning of `Z` |
| Phonetic | Pinyin, Shuangpin, Jyutping, Yale, Zhuyin | Syllable boundaries, initials, finals, tones, multiple readings, optional fuzzy rules |
| Hybrid (idea) | Retrieve by sound, narrow by known roots | Explicit operation, not implicit guessing across methods |
| Orthographic | English `country` | Spelling, case, completion and spelling distance |

Cangjie and Quick may share raw generation 3/5 tables, glyphs and alias evidence, with separate full-code and first/last indexes. Examples: 明 `ab` → `ab`, 國 `wirm` → `wm`, 面 `mwyl`/`mwsl` → `ml`, 鷄 `bkhaf` → `bf`, 新 `ydhml` → `yl`. These illustrate extraction only. Quick needs independent checks for exceptions, single roots, version differences and expected collision order.

## `anmk`: same keys, different interpretations

1. Cangjie keeps literal 𨳨 and can consider adjacent `n` → `b`, decoding `ab` + `mk` as 明天. A typo is not a permanent alias.
2. Quick may try `an` + `mk` but must validate it independently, not import Cangjie's 明天. Pinyin and Jyutping use their own syllable rules; English checks its lexicon. Independent evidence may still yield the same text.
3. Pinyin `mingtain` → `mingtian` illustrates transposition. Jyutping `n`/`l` is an optional confusion example, not a universal rewrite. Speakers familiar with each method should validate these cases.
4. Splitting codes into roots or syllables belongs to the method. Evaluating 明天 as a word belongs to Chinese resources. A language model scores candidates; it does not invent code mappings.

Share tools for layouts, physical key distance, edit distance, insertion, deletion, substitution, adjacent transposition and search budgets. **Each method decides eligibility, allowed steps, costs, validation and learning scope.** Never rewrite the raw query globally and broadcast the correction. Keep source, actual code, match type, consumed length, raw and calibrated score reasons, variant and callback evidence per path.

## Vocabulary, personal data and overrides

| Scope | Share within scope | Do not infer |
|---|---|---|
| Chinese | Characters and words, frequencies, script mappings, context, Chinese pairs and personal vocabulary | Valid encodings or readings for arbitrary methods |
| Method | Cangjie personal codes, Quick collision order, Pinyin/Jyutping reading preferences, English misspellings | Another method's correction, hide or pin |
| Fusion | Cross-language pairs such as 更新 → firmware, language preferences, recents panel | Any disabled or prohibited candidate |
| Keyboard profile (optional) | Layout and explicitly enabled future physical error statistics | Always changing `n` to `b` or logging raw keys |

If a standalone Cangjie user adds 香港科技大學, 機械人, 韌體 or 感測器, Fusion using the same profile can access the vocabulary. Other methods still need valid codes or readings. Separate vocabulary, personal codes, manual weights, learning records and public data. Isolate tests by default. Sharing profiles across applications requires opt-in, versioning, concurrent-write handling, clearing and private mode. Banning Simplified output or disabling a provider does not delete history.

Current `boost.anmk.明天=100` has no provider identifier. The following is **implemented syntax; absent providers have no effect**:

```ini
boost.cangjie.anmk.明天=100
boost.pinyin.mingtain.明天=100
boost.english.functoin.function=100
hide.cangjie.anmk.明天=true
pin.quick.ab.明=1
```

Provider-scoped hides remove only that path; a global text ban removes all paths. Weights and pins only affect eligible candidates. Old `boost.code.text`, `hide.code.text` and `pin.code.text` still apply across providers. Insert a provider ID before the code to scope a rule. Filter inactive paths, derive variants, then apply hard bans and hides before scoring. A scoped hide removes only matching paths. Global and scoped boosts add once per matching path, never across duplicates. Merge by text using the best surviving path (stable ties). A scoped pin requires that winner; it cannot swap callback identity. Global and scoped pins share declaration order: first available valid placement wins, conflicts and out-of-range positions are ignored. No code-specific rules in recents or predictions.

## Naming, repository and acceptance

`fusion-ime` is a working name, not checked for availability or applied. `cangjie-fusion-ime` is more explicit for a Cangjie-only release. Start with a monorepo; consider a Cargo workspace with `core/`, `languages/chinese/{common,shape,phonetic}/`, `languages/english/`, `platforms/` and `apps/` when useful. Do not scaffold empty modules. After interfaces stabilize, independent maintainers, releases or licenses may justify `fusion-ime-chinese`, `fusion-ime-cangjie` (including Quick), `fusion-ime-pinyin`, `fusion-ime-jyutping`, `fusion-ime-english` and `fusion-ime-voice`. Directory boundaries need not increase resident overhead.

| Proposed case | Expected check, not a pass record |
|---|---|
| F1 | Independently replay Cangjie and Quick, then enable only the same method in Fusion. Compare text, evidence, order and consumed length. |
| F2 | Enable both; change the Cangjie `anmk` preference. Quick's independent scores remain unchanged and 𨳨 survives. |
| F3 | Add a word to a shared profile. Another method retrieves it only with valid codes. Isolated profiles remain unchanged. |
| F4 | Two paths, same text: disabling or hiding one keeps the other; a global ban removes both. Commit and learn once. |
| F5 | Use fixtures to verify phonetic methods never inherit Cangjie corrections. Actual Pinyin/Jyutping users test quality separately. |
