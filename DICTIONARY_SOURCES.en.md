# Fusion IME dictionary sources

[繁體中文](DICTIONARY_SOURCES.md) · **English** · 2027-01-01

All seven local files from six upstream projects matched [the manifest](research/sources.tsv). That file is authoritative for download URLs, exact commits and SHA-256. This inventory is not a license grant, a complete notices file or redistribution clearance. The labels below describe upstream projects or file headers; recheck the exact revision before bundling.

## Public inputs

| Local file under `data/` | Upstream file at pinned revision | Role | License signal / provenance |
|---|---|---|---|
| `Cangjie3-Plus_cj3.txt` | [Arthurmcarthur/Cangjie3-Plus · `cj3.txt` · `26a3e71f`](https://github.com/Arthurmcarthur/Cangjie3-Plus/blob/26a3e71f6328ab3aa0505304803bb8d8092ee785/cj3.txt) | Cangjie 3, aliases and symbols | [MIT](https://github.com/Arthurmcarthur/Cangjie3-Plus/blob/26a3e71f6328ab3aa0505304803bb8d8092ee785/LICENSE) |
| `Cangjie5_Cangjie5_HK.txt` | [Jackchows/Cangjie5 · `Cangjie5_HK.txt` · `7c966240`](https://github.com/Jackchows/Cangjie5/blob/7c9662407709050ba4e403a9f689793c5d16b299/Cangjie5_HK.txt) | Cangjie 5, HK glyphs and notes | [MIT](https://github.com/Jackchows/Cangjie5/blob/7c9662407709050ba4e403a9f689793c5d16b299/LICENSE) |
| `SymSpell_frequency_dictionary_en_82_765.txt` | [wolfgarbe/SymSpell · `SymSpell/frequency_dictionary_en_82_765.txt` · `91fe939e`](https://github.com/wolfgarbe/SymSpell/blob/91fe939e9c1259813ee817e95239629c5badf8ec/SymSpell/frequency_dictionary_en_82_765.txt) | English words, counts, completion and correction | Google Books Ngram + SCOWL |
| `rime-essay_essay.txt` | [rime/rime-essay · `essay.txt` · `231c194e`](https://github.com/rime/rime-essay/blob/231c194e114d0cdd33cb8efb436d31faac55b8bc/essay.txt) | Chinese character and phrase weights, phrase index and public continuations | [LGPL (v3 text; version option unresolved)](https://github.com/rime/rime-essay/blob/231c194e114d0cdd33cb8efb436d31faac55b8bc/LICENSE) |
| `rime-cantonese_jyut6ping3.words.dict.yaml` | [rime/rime-cantonese · `jyut6ping3.words.dict.yaml` · `7c38d083`](https://github.com/rime/rime-cantonese/blob/7c38d08310ffafe8d408942cc3d1bd6719e7a9d1/jyut6ping3.words.dict.yaml) | HK vocabulary; surfaces only, no pronunciation-count boost | [CC BY 4.0](https://github.com/rime/rime-cantonese/blob/7c38d08310ffafe8d408942cc3d1bd6719e7a9d1/LICENSE) |
| `OpenCC_STCharacters.txt` | [BYVoid/OpenCC · `data/dictionary/STCharacters.txt` · `a5180266`](https://github.com/BYVoid/OpenCC/blob/a5180266ceec7881fa10e487d4c49f513ba80d9f/data/dictionary/STCharacters.txt) | Simplified to Traditional and filter evidence | [Apache-2.0](https://github.com/BYVoid/OpenCC/blob/a5180266ceec7881fa10e487d4c49f513ba80d9f/LICENSE) |
| `OpenCC_TSCharacters.txt` | [BYVoid/OpenCC · `data/dictionary/TSCharacters.txt` · `a5180266`](https://github.com/BYVoid/OpenCC/blob/a5180266ceec7881fa10e487d4c49f513ba80d9f/data/dictionary/TSCharacters.txt) | Traditional to Simplified and filter evidence | [Apache-2.0](https://github.com/BYVoid/OpenCC/blob/a5180266ceec7881fa10e487d4c49f513ba80d9f/LICENSE) |

## Loading and distribution

- The standard session (`src/session.rs`) loads Cangjie tables (`src/dictionary.rs`), Chinese vocabulary (`src/zh_lexicon.rs`) including Essay and Cantonese, and OpenCC TS. ST is needed for reverse generation or the Simplified ban. Missing English data permits Chinese-only operation. The seven-file installer is stricter than the loader.
- Download.ps1 (`Download.ps1`) fetches upstream files. Ubuntu packaging (`desktop/package.sh`) excludes the full dictionaries; installation (`desktop/install.sh`) copies local files on first setup. The portable build (`.github/workflows/portable.yml`) packages the manifest and downloader. Rust embeds the manifest and a small shared-form fixture (`research/shared.txt`), not the full tables. Regression data (`research/rc1.tsv`) and private history are not public dictionary inputs.
- English (`src/english.rs`) reads 82,834 unique entries (1,332,881 bytes), despite the filename. It uses the frequency data, not SymSpell’s C# library. Linux CLI may use system GNU Aspell and its en_US dictionary; the Ubuntu launcher disables it. Review those separately if shipping them.

[THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES.en.md) · [LICENSING](LICENSING.en.md)
