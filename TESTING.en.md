# B2 testing guide: Cangjie + English

[繁體中文](TESTING.md) · **English** · [Project overview](README.en.md)

This offline prototype runs in a terminal. It does not replace your system input method. To try it, follow steps 1–3 and type examples at `輸入>`. Use shareable samples only, never passwords or private text.

## 1. Get the testing branch

These instructions use Bash on Ubuntu 24.04. You need Git, curl, `sha256sum`, Rust 1.100 with Cargo, and a system linker such as `cc`. To reproduce spelling results, also use GNU Aspell with the US English dictionary (Ubuntu packages `aspell` and `aspell-en`). No Rime, IBus configuration or Python required.

```bash
git clone --branch codex/testing-b2 --single-branch https://github.com/Jeff-WHY/keyboard_Engine.git keyboard-b2
cd keyboard-b2
rustc --version
cargo test --locked --offline
```

Expect 14 tests to pass and 7 full-data tests to be ignored. Run all remaining commands inside `keyboard-b2`. Skip cloning if you already have a separate checkout of this testing branch.

## 2. Download the seven public dictionaries once

Full datasets are not in Git. Paste this entire block into Bash to download about 16 MB from the [pinned manifest](research/sources.tsv) and verify SHA-256 checksums. Only initial setup needs the network. Existing files are checked, not overwritten.

```bash
(
  set -euo pipefail
  mkdir -p data
  while IFS=$'\t' read -r name sha url; do
    if [[ ! -f "data/$name" ]]; then
      curl -fLsS --retry 2 "$url" -o "data/$name.part"
      printf '%s  %s\n' "$sha" "data/$name.part" | sha256sum -c -
      mv "data/$name.part" "data/$name"
    else
      printf '%s  %s\n' "$sha" "data/$name" | sha256sum -c -
    fi
  done < research/sources.tsv
)
```

Continue only after seven `OK` results. Retry the block after download errors. If a checksum fails, move the affected file out of `data/` as a backup and retry; do not edit the manifest. Without the English frequency file you get Chinese only. Without Aspell, spelling correction is limited and rankings may differ.

## 3. Start the CLI and try a query

```bash
cargo build --release --locked --offline
./target/release/keyboard interactive --data data --config policy.conf
```

Type one example at a time, then press Enter to run the query. This submits a command, not text to another application.

| Input | What to check with default settings |
|---|---|
| `mwyl`, `mwsl` | Both generations find 面 |
| `wirm`, `wmgi` | First includes 國 and 国; second ranks 国 first without adding 國 |
| `zb`, `bkzzf` | Each `z` stands for one unknown root. Look for `= 明 日月 (AB)` and `= 鷄 月大竹日火 (BKHAF)` in the first five |
| `abmk`, `anmk` | 明天 first; the second still includes 𨳨 |
| `abmkgi` | 明天去 and 明天 available; no single Cangjie characters above five letters |
| `neccessay`, `neccessary`, `funciotnal` | First two rank `necessary` first; third ranks `functional` first |

`:n` next page, `:p` previous page, `:e` toggle explanations for subsequent queries, `:q` quit. `:convert` toggles Traditional-to-Simplified generation; `:ban` toggles filtering of known Simplified-only forms (unknowns remain). Restart to reload [policy.conf](policy.conf).

## 4. Simulate keys (optional)

Paste one line at a time at `輸入>`. **Type the names like `Tab` literally; do not press the physical Tab key.** `Esc` clears the previous composition. Ignore `commit: ""` events; they produce no text. `commit` is simulated output. `learn` indicates eligibility only; no history is saved.

```text
:keys Esc anmk Tab gi Space
:keys Esc hello Tab world Space
:keys Esc functoin Tab
:keys Esc functoin Enter
:keys Esc zb Down Down Tab
```

Expect 明天去, `hello world `, `function `, unchanged `functoin`, then 明. Each of the first two lines emits two commits. Confirmed English words include a trailing space.

## 5. Report a problem

Use `:q` to return to Bash. Substitute your code for `wirm` on the first line. The second command runs the optional full suite (21 tests on the reference machine).

```bash
./target/release/keyboard query wirm --data data --config policy.conf --explain
D=data cargo test --release --locked --offline -- --include-ignored
git rev-parse --short HEAD
```

Send the maintainer your OS, the revision printed by the last command, any configuration changes, a shareable code or `:keys` sequence, expected text, actual top five and the page containing your target. For English issues include `aspell --version` and `aspell dump dicts`. Do not send dictionaries, private history or entire terminal logs.
