# Fusion IME licensing and attribution guide

[繁體中文](LICENSING.md) · **English** · 2027-01-01 · Release checklist, not a license grant or legal advice

**Decision: MIT for project-owned code; keep the existing dictionaries.** MIT applies only to material the project has authority to license. Dictionaries, dependencies and quoted material keep their own terms. Attribution identifies who supplied what; it does not imply endorsement of Fusion. There is no plan to show license text for every character or selection.

This page maps notices to locations. [Dictionary sources](DICTIONARY_SOURCES.en.md) lists the files and pinned revisions; the [download manifest](research/sources.tsv) records URLs and SHA-256 digests. This is a review checklist, **not proof of clearance or completed packaging**. It describes the local working tree, not every remote branch.

## 1. Where MIT belongs

| Component | Location and action |
|---|---|
| Rust core, original providers, CLI, Linux frontend, original tools and tests | Root `LICENSE`: [standard MIT text](https://opensource.org/license/mit) with confirmed year, holder and disclaimer. Optional `SPDX-License-Identifier: MIT` in original files does not replace the full notice. Exclude copied code, third-party assets and contributions without adequate permission. |
| Documentation, examples, configuration, research and test data | State scope, third-party exclusions and notice links in `README.md` and `README.en.md`. Clarify whether original docs are MIT. Check external excerpts, screenshots and dictionary samples separately. Do not assume archived examples are original code. |
| Rust packages | `license = "MIT"` under `[package]` in `Cargo.toml`. `publish = false` is not licensing. Check each workspace member; do not put dictionary licenses in the project's code SPDX expression. |
| Windows TSF frontend and engineering package | The same policy can cover original code. Check the actual shipping branch, SDK examples, runtime and DLLs. Root notices do not automatically enter separate ZIPs. Do not assume untracked local Windows files are on the release branch. |
| Third parties | Bilingual `THIRD_PARTY_NOTICES.md` and `THIRD_PARTY_NOTICES.en.md`: component, version, author, source, modifications, inclusion and text location. `LICENSES/` for upstream texts and applicable `NOTICE` by component. Fusion's own MIT notice does not replace other authors' notices. |

MIT permits commercial use, modification and closed redistribution without requiring publication of changes. Retain copyright and permission notices with copies or substantial portions.

[LICENSE](LICENSE) · `Copyright (c) 2026-2027 Fusion IME contributors`

This grant covers only original code the project can license. For third-party terms, see [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES.en.md).

## 2. Delivery checklist

**Terms:** retain each MIT copyright, permission and disclaimer with copies or substantial portions. Rust binaries also need standard library terms, applicable exceptions and required linked-library notices and texts. **Project practice:** paths, bilingual copies and including all of `LICENSES/` for reference are recommendations, not universal license formats. Make each package self-contained; prepare a bundle-specific index with working links when source is absent.

| Artifact | Required contents and suggested placement |
|---|---|
| Source | Root MIT, bilingual README, notices, sources and referenced texts. Referencing unbundled dependencies is distinct from shipping them. Audit contributions and samples. |
| CLI ZIP (`.github/workflows/portable.yml`) | At ZIP root add MIT, notices, Rust and target runtime texts, including LGPL 2.1 on Linux. Keep download instructions and manifest. Included in P1 packaging. |
| Ubuntu deb (`desktop/package.sh`) | Put MIT and linked-library notices in `/usr/share/doc/ibus-keyboard-test/copyright`, with notices, Rust, LGPL 2.1 and other applicable texts alongside. Included in P1 packaging. Verify library replacement. |
| Windows TSF | Main ZIP root: MIT, Rust and native notices and required texts. Standalone recovery: own MIT copy and applicable native notices. Update both allowlists and hashes. Reassess any installer separately. |
| User download (`Download.ps1`) | Recommend showing sources, terms and processing before download. Preserve headers. Ubuntu setup (`desktop/install.sh`) copies prepared local inputs. Downloading grants no automatic redistribution rights. |
| Offline bundle | Not planned. Clear each item against the notices. Include texts, applicable notices, change dates, sources and required rebuild materials under `licenses/`. Exclude unresolved inputs, extracts, caches and merged indices. |

## 3. Evidence and remaining release checks

- Checked: seven hashes, six pinned projects, ten crate archives, two root target trees, local Linux dynamic dependencies, pinned Windows locks and packaging lists. P1 Linux test packages rebuilt locally; not published.
- policy.rs (`src/policy.rs`) embeds 明 from shared.txt (`research/shared.txt`); dictionary.rs (`src/dictionary.rs`) embeds the manifest. Probe output (`research/results.txt`) contains table and ranking extracts. Review `research/{b2,rc1,r7}.tsv`, tests, examples, historical guides, quotations and icons individually. Exclude unverified material and private data.
- P1 updates Cargo metadata, packaging and CI; Windows CLI native CI passed; daily TSF desktop testing remains open. Before release, unpack each artifact and verify files, relative links, text hashes and actual linkage. Supply missing exceptions or hold delivery.

```sh
awk '{print $2 "  data/" $1}' research/sources.tsv | sha256sum -c -
for t in x86_64-unknown-linux-gnu x86_64-pc-windows-msvc; do cargo tree --offline --locked --target "$t"; done
rustc -Vv
readelf -d target/release/keyboard target/release/keyboard-ibus | grep NEEDED
```
