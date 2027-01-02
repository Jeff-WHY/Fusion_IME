# P1 testing guide: Cangjie + English

[繁體中文](TESTING.md) · **English**

This offline prototype runs in a terminal. It does not replace your system input method. To try it, follow step 1 and type examples at `輸入>`. Use shareable samples only, never passwords or private text.

## 1. P1 x86-64 ZIP

In [GitHub Releases](https://github.com/Jeff-WHY/Fusion_IME/releases), expand **Assets** and choose `keyboard-Linux-x64.zip` or `keyboard-Windows-x64.zip`, not **Source code**.

Extract to a trusted writable local directory. Windows: double-click `Start.cmd`. Linux: `chmod +x keyboard Start.sh && ./Start.sh`. Enter `y` to download missing files (up to 15.32 MiB) or `i` and a local folder to import offline. Enter cancels. Read `THIRD_PARTY_NOTICES.en.md` first. Use `./keyboard dictionaries check` (Windows: `./keyboard.exe`), `import DIR` or explicit `repair [DIR]` instead of `check` for mismatches. Repair keeps backups. No Rust or Linux PowerShell required. Only test packages, not desktop installers.

## 2. Build from source instead (optional)

For Linux use Bash, Git, curl, Rust 1.100 with Cargo and a linker. For Windows use the x64 MSVC Rust toolchain and C++ build tools in PowerShell. First fetch dependencies online. The small tests need no dictionaries.

```bash
# P1 source directory
cargo fetch --locked
cargo test --locked --offline
cargo build --release --locked --offline
```

From the P1 source tree use `packaging/linux.sh` to create the Linux ZIP.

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

`:n` next page, `:p` previous page, `:e` toggle explanations for subsequent queries, `:q` quit. `:convert` toggles Traditional-to-Simplified generation; `:ban` toggles filtering of known Simplified-only forms (unknowns remain). Restart to reload `policy.conf`.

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

ZIP users: include the release tag or workflow run number, OS and test input; Git is not needed. The following is for Bash source builds only. Use `:q` to return to Bash. Substitute your code for `wirm` on the first line. The second command runs the optional full suite (see TODO for current counts).

```bash
./target/release/keyboard query wirm --data data --config policy.conf --explain
D=data cargo test --release --locked --offline -- --include-ignored
git rev-parse --short HEAD
```

Send the maintainer your OS, the revision printed by the last command, any configuration changes, a shareable code or `:keys` sequence, expected text, actual top five and the page containing your target. If using Aspell include `aspell --version` and `aspell dump dicts`. Do not send dictionaries, private history or entire terminal logs.

## Ubuntu desktop only (not the CLI)

Use `./desktop/install.sh memory` for predictions (`memory deferred` for space previews). The installed engine loads **`~/.local/share/keyboard-test/policy.conf`** on startup, not the repo copy. Old files need no changes. Add missing keys or edit existing lines once; malformed or duplicate values are rejected. Remove the three lines to restore defaults, then log out and back in. Before downgrading to d2.5 remove these lines because the older parser rejects them. `all_languages` extends number shortcuts to English; `none` disables number shortcuts only; `false` disables prediction Tab only. In Verified mode try `ab Space Shift+1` → 明天, `mlwkydhml Space Shift+1` → 更新firmware␠, `hello Space Shift+1` → hello!␠ on a compatible US client, and `hello Space Tab` → hello world␠. Choose the shown slot if learning reordered predictions.

```ini
prediction.shortcut_scope=chinese_only
prediction.shortcut=shift
prediction.tab=true
```
