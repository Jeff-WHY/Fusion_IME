# Fusion IME: basic dictionaries and installation

[繁體中文](DICTIONARY_INSTALLATION.md) · **English** · 2027-01-01 · Local P1 test build; sections 3–4 are design history, not release or legal approval

**First release: ship the engine, license materials and downloader, not the seven full third-party files.** One “Install and download” action should fetch the standard set from its original sources, verify it and enable offline typing. Without a network, import the user's lawfully obtained matching files. Do not remove Essay or sacrifice ranking quality just because the code is MIT.

“Bundle” includes Git, releases, ZIPs, `.deb` files, installer resources, project mirrors and prebuilt indexes. “Download” means users retrieve directly from pinned upstream locations, not Fusion-hosted copies. **Permission to redistribute is distinct from a runtime dependency.** This is a conservative release policy, not a finding that particular licenses forbid distribution. Evidence: [manifest](research/sources.tsv), [source inventory](DICTIONARY_SOURCES.en.md), [third-party evidence](THIRD_PARTY_NOTICES.en.md), [release checklist](LICENSING.en.md).

## 1. What belongs in Basic?

| Data | Recommendation | Rationale and release conditions |
|---|---|---|
| Independently authored terms, examples, engineering vocabulary, acronyms and weights | **First choice** | Establish rights, authorship, provenance and a data license. Consider CC0 or CC BY 4.0 where authorized; the engine's MIT does not automatically apply. Renaming, extracting frequent entries or sorting someone else's list does not establish independent authorship. |
| External data with an explicit CC0 dedication or verified public-domain status | **Candidate** | Check actual version, compilation and database rights; keep evidence. This is a future selection criterion, not a label for any of the seven files. |
| OpenCC `TSCharacters.txt` and `STCharacters.txt` | **First two existing files to consider** | Both identify Apache-2.0. Include the [license](LICENSES/OpenCC-LICENSE.txt), headers, applicable notices and [author information](LICENSES/OpenCC-AUTHORS.txt); mark changes. No `NOTICE` found in the pinned review; recheck on upgrades. These are script mappings, not a working Cangjie engine on their own. |
| CanCLID `jyut6ping3.words.dict.yaml` | **Conditional; download initially** | CC BY 4.0 is not a distribution ban. Supply requested credits, title, source, [license](LICENSES/rime-cantonese-LICENSE.txt), changes and applicable disclaimers. Check the original revision and exceptions. A future HK vocabulary pack, currently required by the loader. |
| `Cangjie3-Plus/cj3.txt` | **Download initially; review** | [Generation 3 MIT](LICENSES/Cangjie3-Plus-LICENSE.txt) is favorable evidence; check earlier 五倉世紀 source rights for modification and redistribution. |
| `Cangjie5/Cangjie5_HK.txt` | **Download initially; review** | Retain [generation 5 MIT](LICENSES/Cangjie5-LICENSE.txt) separately. Check base data, HK ordering and annotations. Generation 3 permission is not a substitute. Both tables are needed for the current basic Cangjie functionality. |
| Rime Essay `essay.txt` | **Keep; download initially** | [AUTHORS](LICENSES/rime-essay-AUTHORS.txt) identifies multiple sources; [LGPL v3](LICENSES/rime-essay-LICENSE.txt) is included. LGPL is not a ban. Before shipping original files or derived indexes, verify versions, notices, change markings, applicable source and rebuild obligations. Used for Chinese ranking, phrases and the memory pilot. |
| SymSpell `frequency_dictionary_en_82_765.txt` | **Keep; download initially** | Data, not the C# engine. Resolve Google Books Ngram and SCOWL versions and constituent notices; the code's MIT alone is insufficient. Do not mirror, bundle frequency extracts or ship merged tables until resolved. |
| Unauthorized commercial dictionaries, restricted scraped data, private history and personal settings | **Exclude** | Review each source. Never distribute private counts, recents or keystrokes. Also exclude noncommercial-only data from a commercially usable Basic pack. |

A **genuinely offline Basic** needs cleared generation 3/5 tables, independent Chinese word and character weights, Chinese phrases, English frequencies and any required script mappings. Original engineering entries such as `printf`, `microcontroller` and `GPIOs` can supplement these. No complete cleared replacement for all seven exists here yet. A small engineering list cannot replace general English frequencies. Recalibrate English confidence and Chinese ranking if the frequency source changes.

## 2. P1 operation (local x86-64 test builds)

Seven files total **16,067,705 bytes (15.32 MiB)**. Use a trusted package: an embedded manifest detects changes to the external list, not replacement of the entire package. Use a private writable local folder, not a network drive or links. Enter `y` to fetch missing files from pinned sources, `i` for a directory of matching originals you may use, or Enter to cancel. Read [notices](THIRD_PARTY_NOTICES.en.md) first. Preserve names from column one and original line endings.

| Entry | Start | Management examples |
|---|---|---|
| Windows portable CLI | Extract and double-click `Start.cmd` | `./keyboard.exe dictionaries check`, `./Download.ps1 import "D:\字庫 備份"` |
| Linux portable CLI | `chmod +x keyboard Start.sh && ./Start.sh` | `./Start.sh check`, `./Start.sh import "/local/my dictionaries"` |
| Ubuntu / Arch IBus | Run `fusion-setup` as a normal user after package installation | `fusion-setup check`, `fusion-setup repair /local/dictionaries` |

`check` is read-only. `setup` checks first and prompts only when incomplete. `import DIR` never downloads. A mismatch requires explicit `repair` (prompts) or `repair DIR` (offline); originals stay in `dictionary-backup-*`. Use `setup --yes` or `repair --yes` only with prior explicit approval, e.g. CI. Linux downloads use curl, Windows uses system PowerShell. The [ZIP wrapper](packaging/Download.ps1) differs from the TSF engineering wrapper. The CLI is not a desktop IME.

Keep portable `data/` and IBus `~/.local/share/keyboard-test/data/`. Setup preserves existing settings and does not read personal history. A writer lock guards same-volume staging, per-file verification and an `anmk` load test. First install renames the directory; existing installs publish only missing or explicitly repaired files with reverse rollback on errors. The latter is not a directory-wide atomic swap and needs hard links. After forced interruption rerun `check`, then complete setup or repair. `.stage-*` is never active. Do not enable a failed installation.

### Arch: one local PKGBUILD, two desktop checks

**Downloaded Arch kit**: extract the inner `.tar.gz`, review `PKGBUILD` and `fusion-src.tar`, then run `makepkg` in the same directory with the build dependencies installed. No checkout or `arch/prepare.sh` needed. The next preparation command is for a full checkout only.


On Arch x86-64 with build dependencies ready, run `out=$(./arch/prepare.sh) && cd "$out" && makepkg` as a normal user. This snapshots listed inputs and inserts the local SHA-256; do not build the template directly. Build-time `cargo fetch --locked` needs network or a populated cache, separately from dictionary setup. Inspect `pacman -Qlp ./*.pkg.tar.zst`, then if approved use `sudo pacman -U ./*.pkg.tar.zst` and run `fusion-setup` unprivileged. Switch back and remove the input source before `sudo pacman -R ibus-keyboard-test`; home data stays.

- **KDE Plasma + IBus (unverified)**: confirm IBus is active first. Add `Keyboard Test (倉頡 3/5 + English)` in `ibus-setup` under Input Method and use the existing IBus shortcut. If inactive record the session before changing global settings.
- **GNOME + IBus (unverified)**: log in again, add the engine under Settings → Keyboard → Input Sources, then test desktop switching. Ubuntu GNOME retains this path.
- Record `echo "$XDG_SESSION_TYPE"`, engine discovery, candidate window, `anmk`, Shift, `think I am`, focus and removal separately. Wayland/X11 remain unconfirmed.

## 3. Proposed setup screen and flow (not implemented)

```text
Fusion IME — Dictionary setup
● Standard Chinese + English (recommended): 7 missing, about 15.32 MiB
○ Import from a local folder: choose existing originals
[Sources, credits and licenses]  [Check files]  [Install and download]  [Cancel]
```

1. **Inspect before connecting.** Start with a manifest from the trusted release. Check the destination and any user-selected local files. Show purpose, upstream host, revision, size, license and status per file. When complete, offer “Enable offline” without making network requests.
2. **Fetch only missing data.** With confirmation and ordinary user permissions, use HTTPS and allowlisted pinned origins. Reject arbitrary names, path escapes, symlinks and unapproved redirects. Bound file size, time and retries. Never execute downloaded data. No hidden networking in offline mode.
3. **Stage a complete set.** Verify each SHA-256 and run format checks and a smoke query with the matching engine. Trust hashes supplied by the verified installer, not just new hashes from the download host. The [Rust loader](src/dictionary.rs) also pins expected values, so initially pair data revisions with the engine.
4. **Activate only after success.** Stage a versioned directory on the same filesystem and switch once after all dependencies pass. Cancellation, disk failure, bad hashes or missing offline files must preserve the last working version. For incomplete fresh installs, identify missing files and offer retry/import without making a broken keyboard the default.
5. **Platform responsibilities.** Keep PowerShell for portable Windows, with shared status and repair logic. For installed Windows, use writable per-user storage, not `Program Files`. On Linux add a user-level first-run tool, not a download in a root `.deb` installation hook. Separate OS installation from per-account setup.
6. **Offline typing after setup.** No network calls in the key path. Offer check, repair, update, rollback, import and removal. Explain affected features before removal; protect active dependencies. Preserve settings, personal entries and history unless the user explicitly clears them. Report filenames and failures only, never transmit input or history.

## 4. Making additional packs genuinely optional

| Stage | Work and exit criteria |
|---|---|
| P1: preserve quality | Keep the seven pinned originals, scores and verification. Package [MIT](LICENSE), [notices](THIRD_PARTY_NOTICES.en.md) and applicable texts. Add Linux retrieval, shared source definitions and Windows offline import. **No decoder rewrite required.** |
| P2: independent language packs | Add versioned metadata: `id`, `version`, `files`, `requires`, `features`, `bytes`, `license_ref`, `delivery`, `engine_compat`. Keep the TSV authoritative for files. Reject unknown/incompatible packs. Change the mandatory seven-file checks, [Chinese loader](src/zh_lexicon.rs), Session and memory initialization. Load by selected feature; provide replacement weights or explicit degradation without Essay. |
| P3: offline Basic | Only bundle approved data after rights and quality review. Prioritize engineering vocabulary extensions. Advertise “offline Basic” only when queries actually work without a network. Never overwrite personal entries or blindly sum duplicate frequencies. |

**Acceptance checklist**: clean install; zero downloads when complete; one missing file retrieves only one; explicit repair without silently overwriting corrupt data; rollback on interruption or failed verification; network-free import; paths with spaces and Chinese; private files unchanged; inspect ZIP, `.deb` and CI artifacts for excluded data and readable offline notices. P1 preserves [RC1 ranking](research/rc1.tsv) and cases such as `my`, `anmk`, `zb`, `functoin`. P2 adds partial language installs and dependency removal. Continuous integration (CI) can use fixtures first and fetch full data upstream for integration tests without publishing the populated working directory.
