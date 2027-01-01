# Fusion IME — Third-party notices

[繁體中文](THIRD_PARTY_NOTICES.md) · **English** · 2027-01-01 · [LICENSING](LICENSING.en.md) · [DICTIONARY_SOURCES](DICTIONARY_SOURCES.en.md) · [SHA-256](research/sources.tsv)

This inventory covers external data, linked code and references, not the contents of every package. Original terms control; no endorsement is implied.

## 1. Data fetched by the user from upstream

All seven inputs are unchanged. See [DICTIONARY_SOURCES](DICTIONARY_SOURCES.en.md) for local names, uses, pinned commits and source links. Processing below is local; no mirrors, extracts or indices supplied. Attached notices come from LICENSE or AUTHORS at those revisions. Credits do not establish a complete chain of rights.

### cj3.txt · Cangjie5_HK.txt

- [Cangjie3-Plus README](https://github.com/Arthurmcarthur/Cangjie3-Plus/blob/26a3e71f6328ab3aa0505304803bb8d8092ee785/README.md) · [Cangjie3-Plus-LICENSE](LICENSES/Cangjie3-Plus-LICENSE.txt) · © 2025 朱邦復（發明）/倉頡之友·馬來西亞（修訂）/倉頡三代補完計劃（修訂）
- [Cangjie5 README](https://github.com/Jackchows/Cangjie5/blob/7c9662407709050ba4e403a9f689793c5d16b299/README.md) · [Cangjie5-LICENSE](LICENSES/Cangjie5-LICENSE.txt) · © 2025 朱邦復（發明）/倉頡之友·馬來西亞（修訂）/倉頡五代補完計劃（修訂）

Both projects specify MIT. Merging and deduplicating lookups does not merge the notices. Both adapt 五倉世紀 from [倉頡平台 2012](https://chinesecj.com/forum/forum.php?mod=viewthread&tid=2596). Free use and encouragement to copy do not expressly authorize relicensing modifications. Hold distribution pending evidence for the base table, HK ordering and glyph annotations.

### essay.txt · 八股文

[rime-essay README](https://github.com/rime/rime-essay/blob/231c194e114d0cdd33cb8efb436d31faac55b8bc/README.md) · [rime-essay-AUTHORS](LICENSES/rime-essay-AUTHORS.txt) · [rime-essay-LICENSE](LICENSES/rime-essay-LICENSE.txt) + [GPL-3](LICENSES/GPL-3.txt)

Compiled by Gong Chen, Kunki Chiu and ksqsf. AUTHORS identifies essay.txt as LGPL, derived from Chewing (LGPL), OpenCC and Android Pinyin IME (Apache-2.0), and moedict.tw (CC0 1.0); rime-ice and rime-frost are inspirations. README points to LGPLv3; the data starts with counts, with no explicit only or or-later grant found. Do not infer a suffix or attribute the data to the FSF as license author.

Reading counts is distinct from distributing data. Hold originals, subsets and prebuilt indices until source versions, notices, LGPL application and derivative status are resolved. Where applicable preserve notices and both texts, date and describe changes, and provide appropriately licensed editable corresponding source, generators and rebuild steps, not just an opaque index.

### jyut6ping3.words · 2026.12.28

粵拼詞庫 — 粵語計算語言學基礎建設組 CanCLID、貢獻者 / Cantonese lexicon — CanCLID and contributors · [CanCLID](https://github.com/CanCLID/rime-cantonese-upstream) → [rime-cantonese README](https://github.com/rime/rime-cantonese/blob/7c38d08310ffafe8d408942cc3d1bd6719e7a9d1/README.md) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) · [rime-cantonese-LICENSE](LICENSES/rime-cantonese-LICENSE.txt)

Fusion extracts and deduplicates written forms without weighting pronunciation counts. When sharing, follow §3: retain designated credits, source links, applicable copyright and disclaimer notices, license link and earlier change indications; identify this processing and impose no additional restrictions. The header does not pin the CanCLID source revision; check exceptions separately. No other models included.

### OpenCC · STCharacters.txt / TSCharacters.txt

[OpenCC README](https://github.com/BYVoid/OpenCC/blob/a5180266ceec7881fa10e487d4c49f513ba80d9f/README.md) · Carbo Kuo / [OpenCC-AUTHORS](LICENSES/OpenCC-AUTHORS.txt) · [OpenCC-LICENSE](LICENSES/OpenCC-LICENSE.txt)

Both headers specify Apache-2.0. ST maps simplified to traditional, TS the reverse; also used for classification. Preserve TS rare-form audit notes. No NOTICE found in the pinned [full tree](https://api.github.com/repos/BYVoid/OpenCC/git/trees/a5180266ceec7881fa10e487d4c49f513ba80d9f?recursive=1). Under §4 include the license, preserve applicable notices and prominently mark changed files; carry relevant NOTICE contents if supplied in a new version. No OpenCC engine linked.

### SymSpell · frequency_dictionary_en_82_765.txt

[SymSpell README](https://github.com/wolfgarbe/SymSpell/blob/91fe939e9c1259813ee817e95239629c5badf8ec/README.md) · [SymSpell-LICENSE](LICENSES/SymSpell-LICENSE.txt)

Code LICENSE © 2018 Wolf Garbe; README also lists 2025. No C# code shipped. No data license header. README describes intersecting Google Books Ngram counts with SCOWL vocabulary and links to datasetsv2 without identifying the precise corpus files or SCOWL release.

[Google Books Ngram](https://books.google.com/ngrams/datasets) · [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/legalcode) · [SCOWL v1](https://wordlist.aspell.net/scowl_v1-readme) · [ESDB](https://github.com/en-wl/wordlist/blob/v2/Copyright)

Verify Google release, work, designated credits, links and adaptation notice; obtain matching Kevin Atkinson and constituent word-list credits, permissions and disclaimers. Neither current nor system dictionary terms substitute. Hold counts and derivatives.

## 2. Rust

All ten upstream archives match root Cargo.lock checksums, with no patches. Each offers MIT or Apache-2.0; we select MIT and retain each LICENSE-MIT below with copies. Both x86_64 Linux GNU and Windows MSVC root targets have direct sha2 plus eight indirect crates; libc is locked but absent from both trees. This does not exclude system C libraries.

| Crate | MIT |
|---|---|
| [block-buffer 0.12.3](https://crates.io/crates/block-buffer/0.12.3) | [Copyright (c) 2018-2025 The RustCrypto Project Developers](LICENSES/block-buffer-0.12.3.txt) |
| [cfg-if 1.0.5](https://crates.io/crates/cfg-if/1.0.5) | [Copyright (c) 2014 Alex Crichton](LICENSES/cfg-if-1.0.5.txt) |
| [const-oid 0.10.3](https://crates.io/crates/const-oid/0.10.3) | [Copyright (c) 2020-2026 The RustCrypto Project Developers](LICENSES/const-oid-0.10.3.txt) |
| [cpufeatures 0.3.2](https://crates.io/crates/cpufeatures/0.3.2) | [Copyright (c) 2020-2026 The RustCrypto Project Developers](LICENSES/cpufeatures-0.3.2.txt) |
| [crypto-common 0.2.2](https://crates.io/crates/crypto-common/0.2.2) | [Copyright (c) 2021-2026 RustCrypto Developers](LICENSES/crypto-common-0.2.2.txt) |
| [digest 0.11.3](https://crates.io/crates/digest/0.11.3) | [Copyright (c) 2017-2025 RustCrypto Developers](LICENSES/digest-0.11.3.txt) |
| [hybrid-array 0.4.16](https://crates.io/crates/hybrid-array/0.4.16) | [Copyright (c) 2022-2026 The RustCrypto Project Developers](LICENSES/hybrid-array-0.4.16.txt) |
| [libc 0.2.192](https://crates.io/crates/libc/0.2.192) | [Copyright (c) The Rust Project Developers](LICENSES/libc-0.2.192.txt) |
| [sha2 0.11.3](https://crates.io/crates/sha2/0.11.3) | [Copyright (c) 2016-2026 The RustCrypto Project Developers](LICENSES/sha2-0.11.3.txt) |
| [typenum 1.20.1](https://crates.io/crates/typenum/1.20.1) | [Copyright (c) 2014 Paho Lurie-Gregg](LICENSES/typenum-1.20.1.txt) |

Local rustc 1.100.0 (0ef1bc386) standard library: The Rust Project Developers and contributors. Select [Apache-2.0](LICENSES/Apache-2.0.txt) for dual-licensed portions; see [toolchain notices](LICENSES/Rust-1.100.0-library.html) for exceptions and build dependencies, not an exact link map. Stable moves; verify release toolchain, builtins, startup objects and exception texts.

Supplemental toolchain texts where applicable: [Unicode-3.0](LICENSES/Unicode-3.0.txt) · [LLVM-exception](LICENSES/LLVM-exception.txt) · [GCC-exception-3.1](LICENSES/GCC-exception-3.1.txt)

## 3. Linux · Ubuntu amd64

Both local executables dynamically use glibc (libc, libm, loader; libc6 2.39-0ubuntu8.14) and libgcc_s (libgcc-s1 14.2.0-4ubuntu2~24.04.2). The former is mainly LGPL-2.1+; check the [GCC runtime exception](https://www.gnu.org/licenses/gcc-exception-3.1.html) and its conditions for the latter, not blanket coverage.

Only the IBus engine also uses libibus-1.0-5 1.5.29-2 (Peng Huang, Red Hat, Inc., Takao Fujiwara) and GLib/GObject (libglib2.0-0t64 2.80.0-6ubuntu3.10, multiple authors). These system libraries are unmodified and not bundled; principally [LGPL-2.1](LICENSES/LGPL-2.1.txt) or later. Under §6 give prominent use and license notice, include the text, allow modification for own use and reverse engineering for debugging such modifications; §6(b) requires replaceability with interface-compatible modified libraries. Include library credits and license access if displaying copyrights.

Optional external GNU Aspell 0.60.8.1-1build1 (Kevin Atkinson, mainly LGPL-2.1+) is disabled by the Ubuntu launcher. aspell-en 2020.12.07-0-1 separately cites SCOWL 2016.11.20 and Ispell affixes. Neither is bundled. See each local `/usr/share/doc/<package>/copyright` for authors, exceptions and permissions. Before bundling verify versions, full terms, corresponding source and replacement mechanisms.

## 4. Windows TSF · 639d40a

[Cargo.lock](https://github.com/Jeff-WHY/Fusion_IME/blob/639d40a2dac9ac758de6e963041a5c7adbb472f5/Cargo.lock) · [engine lock](https://github.com/Jeff-WHY/Fusion_IME/blob/639d40a2dac9ac758de6e963041a5c7adbb472f5/platform/windows/Cargo.lock) · [CI](https://github.com/Jeff-WHY/Fusion_IME/blob/639d40a2dac9ac758de6e963041a5c7adbb472f5/.github/workflows/tsf-native.yml) · [native](https://github.com/Jeff-WHY/Fusion_IME/blob/639d40a2dac9ac758de6e963041a5c7adbb472f5/platform/windows/tests/native.cmd) · [package](https://github.com/Jeff-WHY/Fusion_IME/blob/639d40a2dac9ac758de6e963041a5c7adbb472f5/platform/windows/packaging/package.ps1)

Both pinned locks match the external packages above; CI selects Rust 1.100.0. Main includes engine.exe, service.dll, TypingLab.exe and recovery tools; standalone recovery includes only recovery.exe and support files, not the Rust engine. TypingLab and recovery use /MT; DLL imports cannot rule out static runtime code. Verify Microsoft tool versions, SDK samples, CRT and redistribution rights per artifact; exclude unverified components. Actual ZIPs not inspected.
