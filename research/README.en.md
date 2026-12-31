# Personal keyboard research · 2026-12-28

[繁體中文](README.md) · **English**

Historical research, not current deployment status. See [Windows acceptance](../platform/windows/README.en.md).

[Tasks](../TODO.en.md) · [Architecture](../DEVELOPMENT.en.md) · [Requirements](../keyboard_requirements.en.md) · [Results](results.txt) · [Versions and SHA-256](sources.tsv) · [Offline probe](probe.py)

**Recommendation:** build a desktop-independent candidate core, then a thin frontend for existing IBus. Compare Fcitx 5 if finer candidate control is necessary. No framework switch or custom window first. Keep Rime for comparison rather than investing in full Lua configuration. This is design evidence, not a working keyboard.

Local Ubuntu 24.04.5, GNOME, Wayland, IBus 1.5.29. No Fcitx 5 or librime packages observed. Running `table:cangjie3` later confirmed IBus; see [platform notes](runtime.en.md). Package index: Fcitx 5.1.7, librime 1.10.0. Numbers below come from downloaded text, not Gboard comparisons, UI or performance tests. No packages installed or system settings changed.

## 1. Merge Cangjie tables, not forms

Use [Cangjie3-Plus](https://github.com/Arthurmcarthur/Cangjie3-Plus) `cj3.txt` for extended generation 3 and [Cangjie5](https://github.com/Jackchows/Cangjie5) `Cangjie5_HK.txt` for Hong Kong order and form annotations as tie-breakers. Columns are reversed. Keep source, version, order, notes and aliases, deduplicating by code and form. [Rime generation 5](https://github.com/rime/rime-cangjie/blob/master/cangjie5.dict.yaml) builds phrases from partial roots; do not assume full per-character concatenation.

| Measurement | Unique pairs | Distinct single code points | Pairs with literal z |
|---|---:|---:|---:|
| Generation 3 | 116,455 | 102,544 | 524 |
| Generation 5 HK | 132,441 | 103,602 | 1,524 |
| Union | 139,221 | 103,943 | 1,949 |

Generic whitespace splitting lost `zxaa` → ideographic space U+3000 in both tables. Format-specific parsing increased every cell by one without changing wildcard or relaxed counts. 面 is `mwyl` in 3 and `mwsl` in 5.

Lowercase codes and single Unicode code points include symbols, not just Han. Test multi-code-point forms, variation selectors and fonts separately. Adding generation 3 contributes only 341 characters but **6,780 pairs**, mainly compatibility. Both tables include `ab` 明, `mk` 天, `gi` 去, `bkhaf` 鷄, `bkog` 雞, `wirm` 國 and `wmgi` 国. Never rewrite 鷄 as 雞.

### Wildcard costs

Equal length, excluding literal z codes, deduplicated by form. Relaxed includes exact plus at most one different known position, not limited to neighbors. Rank by Rime Essay character frequency, then code point when missing. Not product prediction.

| Query | Exact | Relaxed | Exact observations |
|---|---:|---:|---|
| `zb` | 62 | 1,475 | 有、內、明、冇、肖 |
| `azc` | 7 | 690 | Rare forms make frequency unreliable |
| `bkzzf` | 9 | 424 | 鷄 first, 月大竹日火 (BKHAF) |
| `wirm` | 2 | 19 | 國、㽣; derive 国 separately |
| `wmgi` | 1 | 50 | 国; no reverse 國 by default |
| `abmk` | 0 | 27 | Segment `ab` + `mk` |
| `anmk` | 1 | 49 | 𨳨; exact hits must not stop segmentation or correction |

Ten literal `zb` symbols (ⅰ to ⅹ) are outside the 62. These are branch sets, not final bar lengths. Relaxed counts are research bounds, not required expansion.

Separate literal, wildcard and English paths. Preserve `za` quotes and `izi` 𰒥. Intersect length and positional inverted indices for `=`. Relax known positions one at a time, neighbors first, then fetch other `≈` hits as needed. Show only well-supported approximations on page one without cutting later exact pages. Display full matching roots. `z` never switches languages.

[OpenCC](https://github.com/BYVoid/OpenCC/tree/master/data/dictionary) `STCharacters` and `TSCharacters` supply candidates, not forced sentence conversion. Observed `国→國`, `发→發／髮`, `后→後／后`. Forward only by default. Reverse data here is research; follow [policy](../keyboard_requirements.en.md#candidate-policy-layer). Even forward `儘→尽／侭` is ambiguous. Keep originals; never overwrite with the first entry or expand blindly.

## 2. Separate English retrieval from scoring

| Approach | Benefit | Limitation |
|---|---|---|
| Historical precomputed errors | Easy fixed exceptions | Multiple errors explode; misses short words and edits. Keep only small exception lists |
| [SymSpell](https://github.com/wolfgarbe/SymSpell) deletion index | Shared deletes narrow retrieval without enumerating errors | Memory cost. Start distance 1, expand to 2 for low-confidence long words |
| [Hunspell](https://github.com/hunspell/hunspell) | Inflection, affixes and spelling | Not multilingual ranking. Separate language file licenses |
| [RapidFuzz C++](https://github.com/rapidfuzz/rapidfuzz-cpp) | Distance baseline on shortlists | No English frequency or key preferences. Avoid full scans per key |

**Tested SymSpell's word list, not its engine.** Custom single insertion, deletion, substitution or adjacent swap, descending frequency:

| Input | Static baseline | Implication |
|---|---|---|
| `wirm` | firm, wire, warm, worm, wiry | `wire` plausible, not first or exclusive |
| `wmgi` | None | No forced English |
| `teh`, `functoin`, `algorethm` | the, function, algorithm first respectively | Correct even three keys but limit interference |
| `keybord` | keyword, keyboard | Frequency alone misranks omissions |
| `firmwera` | None | Test two edits or distant swaps, then restore case |

In 1B retrieve exact, prefix and spelling matches separately. Index English prefixes separately from Cangjie. Rerank by key distance, transposition, visual similarity, omission and frequency. Never autocorrect by frequency alone. Enter preserves raw text; only confirmed English appends a space. Do not flood shared tables with variants.

## 3. Establish a history-free language baseline

- [Rime Essay](https://github.com/rime/rime-essay): 明天 58,948, 鷄 513, 雞 5,361. Static weights, not conditional probabilities. Do not transfer 雞's weight to replace 鷄.
- [Cantonese dictionary](https://github.com/rime/rime-cantonese) `jyut6ping3.words.dict.yaml` adds 聽日、返學、唔該 missing from the Essay sample. Use Hong Kong word forms without Jyutping input. Multiple readings do not imply frequency. Lists are not sentence corpora.
- [wordfreq](https://github.com/rspeer/wordfreq) offers independent comparison but redistribution limits rule out extracting a bare frequency list for now. [Octagram](https://github.com/lotem/rime-octagram-data) depends on a Rime plugin. [KenLM](https://github.com/kpu/kenlm) could test compressed sequences with licensed corpora, not ready-made mixed HK data. Defer large models.

**Segmentation:** nodes at input positions, considering character codes, two-to-four-character words and whole English words together. Beam search keeps bounded high-scoring dictionary-supported paths. `anmk` matches a rare character or corrects N/B to `ab|mk`. Avoid precomputing all alias combinations. Pruning must not truncate single-character pages.

**Ranking:** normalize per source by percentile or log score before adding match and context and subtracting error costs. Never compare English counts in millions directly with Chinese weights in thousands. Deduplicate display text, keeping sources and best code. Reserve direct forms, reasonable forward conversions and credible English in the first five, then fill by score. No forced next-word slots. Suppress weak predictions to leave Tab alone.

**Next word:** dictionary prefix → suffix, e.g. 明 → 天, is cheap completion, not cross-word prediction. True cold starts still need licensed word pairs or a model. Test English pairs and colloquial HK independently first. Persist 100 recent words and 200 pairs locally, modest boosts during composition, filtering at panel display. Never read, write or show history in sensitive fields or depend on it for cold-start acceptance.

## 4. Decouple UI and ranking

| Option | Checked capabilities | Cost |
|---|---|---|
| [librime](https://github.com/rime/librime/blob/master/src/rime_api.h) + schema/Lua | Keys, candidate traversal and selection; existing frontends | Verify local version, plugins, paging and prediction without composition. Old Lua traverses all results, risky for relaxed `zb` |
| Custom Rime + [fcitx5-rime](https://github.com/fcitx/fcitx5-rime/blob/master/src/rimestate.cpp) | Rime results in Fcitx bar | Extra state translation. Revisit if Weasel reuse outweighs custom bindings |
| [IBus engine](https://github.com/ibus/ibus/blob/main/src/ibusengine.h) + [LookupTable](https://github.com/ibus/ibus/blob/main/src/ibuslookuptable.h) | Orientation, movement, paging and commits; installed | First GNOME prototype. Test actual horizontal layout, placement and Alt shortcut passthrough |
| [Native Fcitx 5.1.7](https://github.com/fcitx/fcitx5/blob/5.1.7/src/lib/fcitx/inputmethodengine.h) | [Candidate list](https://github.com/fcitx/fcitx5/blob/5.1.7/src/lib/fcitx/candidatelist.h): page size, global cursor and layout hints. [Classic UI](https://github.com/fcitx/fcitx5/blob/5.1.7/src/ui/classic/classicui.h): vertical switch. [Input context](https://github.com/fcitx/fcitx5/blob/5.1.7/src/lib/fcitx/inputcontext.h): full commits | Good C++ navigation control, but absent locally and switching costs extra |

**Boundary:** send actions and allowed context to the core. Return composition, page, highlight and commit string. Replay via CLI first. Frontend translates, renders and commits. Python test scripts only, Rust core with native additions as needed. One Linux frontend at a time. Windows requires adaptation, not a file copy.

**Later frontend acceptance:** hold `↓` through 5→6→7→8 and return with `↑`. `→` edits by default; end shortcut optional. Test Tab, Space, Enter, Alt+digits passthrough and Chinese Shift+digits, horizontal layout, four corners, browser/terminal/editor, dual F13–F20 keyboards and focus. Keycodes need no device identity. Voice uses independent actions and whole commits. Try Fcitx 5 only if IBus fails. Dial does not determine framework.

### AI maintenance and independent English integration

Build a shared core. Evaluate isolated query replay, rank tracing, fixture regressions and avoiding duplicate composition states. 1A Rust offline Chinese, C/C++ as needed. See [runtime](runtime.en.md). Option C in 1B uses English data and existing correction libraries, preferably C/C++, with Rust ranking. Alternative [librime public API](https://github.com/rime/librime/blob/master/src/rime_api.h): select English in an independent session and fetch results. Standard `RimeCandidate` lacks direct score and consumption length; verify and calibrate separately. Never let both engines handle selection or commits. Integration untested.

## 5. Licensing and maintenance

Upstream labels and engineering risks, not clearance for the bundle.

| Asset | Before sharing |
|---|---|
| [Generation 3](https://github.com/Arthurmcarthur/Cangjie3-Plus/blob/master/LICENSE), [generation 5](https://github.com/Jackchows/Cangjie5/blob/master/LICENSE) | MIT each. Retain respective authors and terms. Do not extend to other tables |
| [OpenCC](https://github.com/BYVoid/OpenCC/blob/master/LICENSE) | Both headers Apache-2.0. Preserve license, applicable notices and changes |
| [Rime Cantonese](https://github.com/rime/rime-cantonese/blob/main/LICENSE) | CC BY 4.0. Record CanCLID, source, version, modifications and license link |
| [Essay](https://github.com/rime/rime-essay/blob/master/LICENSE), [Octagram data](https://github.com/lotem/rime-octagram-data/blob/master/LICENSE) | Repositories include LGPL v3. Store separately and assess derived indices and source obligations. Rime generation 5 header says GPL unlike root LGPL. Do not bundle yet |
| [SymSpell](https://github.com/wolfgarbe/SymSpell#license) | MIT code. Google Books Ngram and SCOWL frequency sources need separate attribution and terms checks. Local comparison only for now |
| Frameworks | [librime](https://github.com/rime/librime/blob/master/LICENSE) BSD three-clause. Inspected Fcitx engine headers and fcitx5-rime sources LGPL-2.1-or-later. Recheck actual distribution: system packages, copied source and static links differ |

Keep each original version, license, conversion script and diff report. Never publish an untraceable merged dictionary. Check lost codes, forms, collisions and top-five changes before switching indices. Retain rollback. Separate personal aliases and history. The research workspace includes the probe, manifest and small results, not whole upstream lists.

## Reproduction and next steps

Research comparison only, not keyboard installation. Run Bash from repository root. If all seven pinned files exist, set `D` to their directory and skip downloading. Otherwise use a new temporary directory.

```bash
D=$(mktemp -d) && (
  set -eu
  while IFS=$'\t' read -r file sha url; do
    curl -fLsS "$url" -o "$D/$file"
  done < research/sources.tsv
)
```

```bash
# Same shell, D points to the data. Success means silent diff. Never overwrite expected results.
(
  set -eu -o pipefail
  python3 research/probe.py "${D:?set the data directory first}" | diff -u research/results.txt -
)
```

The script verifies seven SHA-256 digests first. URLs pin upstream commits. This scan implements no segmentation, shared ranking, key events or UI. Its time and memory cannot represent production. See [TODO](../TODO.en.md) for Rust stages, subsets and evidence.
