# CLI testing guide: Cangjie + English

[繁體中文](TESTING.md) · **English** · [Project overview](https://github.com/Jeff-WHY/Fusion_IME/blob/codex/testing-b2/README.en.md)

This offline prototype runs in a terminal. It does not replace your system input method. To try it, follow step 1 and type examples at `輸入>`. Use shareable samples only, never passwords or private text.

Artifacts expire; use section 2 if unavailable. The CLI does not test desktop predictions or R7 field context.

## 1. Download a prebuilt ZIP (no Rust required)

Sign in to GitHub. Open the [B2.1 workflow](https://github.com/Jeff-WHY/Fusion_IME/actions/workflows/portable.yml?query=branch%3Acodex%2Ftesting-b2), choose a **successful** run for `codex/testing-b2` and scroll to **Artifacts**. Download `keyboard-Windows-x64` or `keyboard-Linux-x64`. These are test builds retained for up to 30 days. **Code → Download ZIP** contains source, not the executable.

### Windows x64

1. Extract **all** files into a writable folder. Keep `policy.conf`, `Download.ps1`, `research/sources.tsv` and `keyboard.exe` together in the extracted layout.
2. Double-click `Start.cmd`. Windows PowerShell 5.1 downloads missing public files (~16 MB) and verifies all seven SHA-256 digests. Wait for `輸入>`. To prepare separately, open PowerShell in this folder and run `./Download.ps1` then `./keyboard.exe`.
3. On later runs double-click `keyboard.exe` directly. No installation, administrator access, Aspell, Python or keyboard switching. Windows uses the built-in spelling fallback. If script policy blocks setup, do not change machine policy; use an approved environment to prepare the same `data` folder and copy it alongside the executable. The test binary is unsigned. Only run a trusted build.

### Linux x64

Extract the ZIP. In the extracted folder use the Bash download block below, then run `chmod +x keyboard` and `./keyboard`. Alternatively use `pwsh -File ./Download.ps1` for downloads. Linux can use installed GNU Aspell with en_US; `KEYBOARD_NO_ASPELL=1 ./keyboard` selects the same fallback as Windows.

## 2. Build from source instead (optional)

For Linux use Bash, Git, curl, Rust 1.100 with Cargo and a linker. For Windows use the x64 MSVC Rust toolchain and C++ build tools in PowerShell. First fetch dependencies online. The small tests need no dictionaries.

```bash
git clone --branch codex/testing-b2 --single-branch https://github.com/Jeff-WHY/Fusion_IME.git keyboard-b2
cd keyboard-b2
cargo fetch --locked
cargo test --locked --offline
cargo build --release --locked --offline
```

**Windows source checkout:** run `./Download.ps1`, then `./target/release/keyboard.exe interactive --data data --config policy.conf`.

**Linux Bash download** (source or extracted ZIP):

```bash
(
  set -eu
  mkdir -p data
  while IFS=$'\t' read -r name sha url; do
    if [[ ! -f "data/$name" ]]; then
      curl -fLsS --retry 2 "$url" -o "data/$name.part"
      mv "data/$name.part" "data/$name"
    fi
  done < research/sources.tsv
)
```

For a Linux source checkout run `./target/release/keyboard interactive --data data --config policy.conf`. The CLI verifies the exact bytes it uses against the [manifest](research/sources.tsv) with Rust SHA-256 on both platforms. If a digest fails, move the affected file aside and repeat setup. Do not change the expected hashes. Without English data the CLI still supports Chinese. The built-in spelling fallback checks short typos and longer corrections; suggestions may differ from Aspell.

## 3. Try a query

Type one example at a time, then press Enter to run the query. This submits a command, not text to another application.

| Input | What to check with default settings |
|---|---|
| `mwyl`, `mwsl` | Both generations find 面 |
| `wirm`, `wmgi` | First includes 國 and 国; second ranks 国 first without adding 國 |
| `zb`, `bkzzf` | Each `z` stands for one unknown root. Look for `= 明 日月 (AB)` and `= 鷄 月大竹日火 (BKHAF)` in the first five |
| `abmk`, `anmk` | RC-v1: 明天 for `abmk`; 𨳨 then 明天 for `anmk` (B2.1: 明天 first) |
| `abmkgi` | 明天去 and 明天 available; no single Cangjie characters above five letters |
| `neccessay`, `neccessary`, `funciotnal` | First two rank `necessary` first; third ranks `functional` first |

`:n` next page, `:p` previous page, `:e` toggle explanations for subsequent queries, `:q` quit. `:convert` toggles Traditional-to-Simplified generation; `:ban` toggles filtering of known Simplified-only forms (unknowns remain). Restart to reload [policy.conf](policy.conf).

In the new CLI, type `:help` for commands. Use lowercase `z` for wildcards; uppercase `Z` requests English. `1`–`5` select by page, not global rank. After `:shift` and policy changes check the refreshed page. Key names in `:keys` are case-sensitive (`Down`, not `down`). An invalid token rejects the whole line. `Enter` preserves identifiers like `printf` that may not be in the dictionary.

## 4. Simulate keys (optional)

Paste one line at a time at `輸入>`. **Type the names like `Tab` literally; do not press the physical Tab key.** `Esc` clears the previous composition. Ignore `commit: ""` events; they produce no text. `commit` is simulated output. `learn` indicates eligibility only; no history is saved.

```text
:keys Esc abmk Tab gi Space
:keys Esc hello Tab world Space
:keys Esc functoin Tab
:keys Esc functoin Enter
:keys Esc zb Down Down Tab
```

Expect 明天去, `hello world `, `function `, unchanged `functoin`, then 明. Each of the first two lines emits two commits. Confirmed English words include a trailing space.

## 5. Report a problem

ZIP users: include the workflow run number, OS and test input; Git is not needed. The following is for Bash source builds only. Use `:q` to return to Bash. Substitute your code for `wirm` on the first line. The second command runs the optional full suite (see TODO for current counts).

```bash
./target/release/keyboard query wirm --data data --config policy.conf --explain
D=data cargo test --release --locked --offline -- --include-ignored
git rev-parse --short HEAD
```

Send the maintainer your OS, the revision printed by the last command, any configuration changes, a shareable code or `:keys` sequence, expected text, actual top five and the page containing your target. If using Aspell include `aspell --version` and `aspell dump dicts`. Do not send dictionaries, private history or entire terminal logs.
