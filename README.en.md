# Personal Cangjie + English input method

[繁體中文](README.md) · **English**

The goal is to type Chinese and English without switching modes. Cangjie 3 and 5 share a candidate bar with English. Use `Z` for a forgotten root. This is a target design, not an installed keyboard. The Python probe only validates pinned data.

| Question | Read |
|---|---|
| How should an agent start and report? | [Agent instructions](AGENTS.en.md) |
| What is next, how do I test it and where do I stop? | [Progress and acceptance](TODO.en.md) |
| What should the keyboard do? | [Requirements](keyboard_requirements.en.md) · [Policy](keyboard_requirements.en.md#candidate-policy-layer) · [Tests](TODO.en.md#policy-matrix) |
| How do modules and events interact? | This page |
| Why these tools and datasets? | [Evidence and licenses](research/README.en.md) · [Deployment and performance](research/runtime.en.md) |

## 1. Build the index before offline queries

```text
Pinned public data → verify source and SHA-256 → parse per format → merge and check → read-only index
  ├─ code → form, source, original order, notes
  ├─ form → full codes by generation
  ├─ length and position → wildcard search
  └─ public character/word frequencies and Traditional-to-Simplified mappings
```

- Rust builds the production index using only inputs needed at that stage. Separate acquisition from lookup. Default tests use fixed fixtures, not the network, old `/tmp` data or user settings. Verify full runs separately against the [manifest](research/sources.tsv); never silently substitute newer data.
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
    P -->|Tab or Alt plus digit| T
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

Tests and CLI call Rust without IBus. Start with Linux IBus; compare in-process C ABI and separate-process IPC independently of calling C/C++ for English. Consider Fcitx5 only if IBus falls short. Defer Windows. See [runtime](research/runtime.en.md).

## 4. Open decisions

These do not block 1A.1. Confirm or explicitly mark provisional before writing stage tests:

- **1A.2:** contextual choice among ambiguous variants and reservations for wildcard-derived Simplified forms. 1A.1 only adds unambiguous counterparts of direct codes.
- **1B:** Tab/Space with no candidates, digits for empty slots and Enter/Esc after partial selection. Never silently lose or duplicate text.
- **Desktop:** prediction confidence for taking Tab, pending composition on panel confirmation and voice cancellation when the cursor moves within the same focus. Test simulated events before real desktops.
