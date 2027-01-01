# Windows 11 x64 laptop handoff

[繁體中文](WINDOWS_HANDOFF.md) · **English** · [Home](README.en.md) · [Acceptance matrix](platform/windows/README.en.md)

**P1**: The main engineering ZIP now ships a [setup wrapper](platform/windows/packaging/Download.ps1) and `fusion-setup.exe` built from the shared Rust CLI. The legacy repository-root `Download.ps1` below is for source checkout only. Keep the seven pinned files local; never commit `data/`. No IPC or registration changes.

**Registration-free testing only. You cannot select Fusion with Win+Space.** The new laptop is the sole daily writer for the Windows frontend. Ubuntu owns shared core, Linux and approved isolated VM regressions, not parallel TSF edits. No previous chats, temporary files or permissions are assumed.

## 1. Get the right branch

Use native Windows **x64 Native Tools Command Prompt for VS 2022** (cmd throughout, not WSL). Substitute a writable local location for `C:\Dev`; no administrator rights. If the checkout exists, skip cloning and inspect it first. Stop at any error.

```bat
if not exist C:\Dev mkdir C:\Dev
cd /d C:\Dev
git clone --branch codex/windows-tsf-preview https://github.com/Jeff-WHY/Fusion_IME.git Fusion-TSF
cd /d C:\Dev\Fusion-TSF
git status --short --branch
git remote -v
git branch --show-current
git rev-parse HEAD
git rev-parse origin/codex/windows-tsf-preview
git ls-remote --heads origin main codex/core codex/testing-b2 codex/windows-tsf-preview
git merge-base --is-ancestor e3b4d6d971681412a6f0f2f26fb0313400a7c823 HEAD && echo BASE_OK
```

Verify both remotes are `Jeff-WHY/Fusion_IME`, the branch is correct and `BASE_OK` appears. HEAD may include newer docs. For wrong branch, divergence, local commits or dirty files, inspect `git diff`, `git diff --cached`, `git status -uall`, preserve untracked files and clone separately. No reset, clean, stash, force push or automatic merge. Daily sync only on the correct clean branch:

```bat
git fetch origin
git log --oneline --left-right HEAD...origin/codex/windows-tsf-preview
git rev-list --left-right --count HEAD...origin/codex/windows-tsf-preview
rem Only proceed if the first count is 0 and the tree is clean.
git merge --ff-only origin/codex/windows-tsf-preview
git status --short --branch
```

`<` indicates local commits: stop first. For safe historical reproduction use `git switch --detach e3b4d6d` in a separate clean clone, then `git switch codex/windows-tsf-preview`. For published mistakes obtain permission for `git revert <SHA>` and retest; never rewrite history. Do not import another computer’s uncommitted files.

## 2. Toolchain and minimum tests

Check Git, VS 2022 Desktop development with C++ (x64 MSVC, Windows SDK), rustup and Rust 1.100.0 MSVC, Python 3.12, Windows PowerShell 5.1 and PowerShell 7. Ask before installing missing prerequisites. Run at repo root; `set` is shell-local.

```bat
git --version
where cl link dumpbin rc python pwsh powershell cargo
if exist "%WindowsSdkDir%Include\%WindowsSDKVersion%um\msctf.h" echo TSF_SDK_OK
set VSCMD_ARG_TGT_ARCH
set WindowsSDKVersion
rustup toolchain list
python --version
powershell -NoProfile -Command "$PSVersionTable.PSVersion"
pwsh -NoProfile -Command "$PSVersionTable.PSVersion"
set "RUSTUP_TOOLCHAIN=1.100.0-x86_64-pc-windows-msvc"
set "KEYBOARD_NO_ASPELL=1"
set "PYTHONUTF8=1"
rustc -vV
cargo -V
if defined CARGO_TARGET_DIR echo STOP: custom CARGO_TARGET_DIR
```

Require x64 and `host: x86_64-pc-windows-msvc`. Expect `TSF_SDK_OK` and no output from the final check. If output is overridden, use a clean shell; do not share target directories. `rust-toolchain.toml` specifies stable; this override matches CI. Fetch both locked dependency sets only with network permission. Skip the first two commands if cached. Fixtures need no dictionaries.

```bat
cargo fetch --locked
cargo fetch --locked --manifest-path platform\windows\Cargo.toml
cargo test --locked --offline
cd platform\windows
cargo test --locked --offline
cargo build --release --locked --offline
python tests\replay.py
call tests\native.cmd
call tests\pipe.cmd
cd ..\..
```

Expect exit 0 throughout. `native.cmd` builds and directly loads the DLL for COM, UTF-16 and key tests. `pipe.cmd` builds the static-runtime engine first, then tests a separate CI endpoint including a 31-second pause, stopping only its own child. Never package `target\ci`. A plain Cargo build is for replay and cannot replace the final pipe build.

## 3. Public data and paired engineering packages

Only in an approved environment that permits unsigned engineering tests. Run from a clean clone root. The downloader checks all seven public files against the [SHA-256 manifest](research/sources.tsv). Stop on policy denial or mismatch, preserving files. Do not change policy or expected digests.

```bat
pwsh -NoProfile -File .\Download.ps1
set "D=%CD%\data"
cargo test --locked --offline --release -- --include-ignored
cd platform\windows
python tests\replay.py --public --bench --idle
git status --short
pwsh -NoProfile -File packaging\package.ps1
```

Finish section 2 first and require empty `git status --short` before packaging. Replay includes 61 seconds idle. Compare [CI](.github/workflows/tsf-native.yml): the [one-shot script](platform/windows/packaging/package.ps1) downloads and checks data again in a clean extraction, validating x64 PE files, dependencies, guides, hashes, recovery preview and full regressions. If outputs exist use a new clone. Do not overwrite or delete unknown files. Do not invent CI IDs; local version run fields may be blank.

- Local outputs: `platform/windows/target/engineering.zip` and adjacent `recovery.zip`. Use `engineering-extracted` for lab tests; `recovery-extracted` must preview independently. CI uploads pristine directories, **not** extractions containing dictionaries. ZIP hashes differ; compare their internal version and common files. From `platform/windows`:

```bat
fc /b target\engineering-extracted\VERSION.txt target\recovery-extracted\VERSION.txt
fc /b target\engineering-extracted\recovery.exe target\recovery-extracted\recovery.exe
pwsh -NoProfile -Command "Get-FileHash target\*.zip"
python tests\guides.py target\engineering-extracted
python tests\guides.py target\recovery-extracted
```

`package.ps1` may leave `profile.obj` under `platform/windows`. Never add it, `target/`, dictionaries, logs, certificates, VM files or account data. Use an explicit file list and inspect `git diff --cached` before any separately authorized commit or push. The bootstrapping workflow is not a release.

## 4. Lab and diagnosis

Read the [user guide](platform/windows/USER_GUIDE.en.md) and [recovery limits](platform/windows/RECOVERY.en.md). Once approved, use one mode at a time from `platform/windows`.

```bat
cd target\engineering-extracted
TypingLab.cmd
```

Wait for warmup. Use English passthrough and physical keys in a blank field, not `:keys`. Close the lab window, then Ctrl+C in its dedicated engine console. Separately test `TypingLab.cmd --isolate`. To start only the production endpoint use `Start-Engine.cmd` or `Start-Engine.cmd --memory-off`; stop likewise. It does not enable a keyboard. `recovery.exe verify` should return 11 (unsigned) here, not permission to install. Never invoke `--apply` on the laptop.

- Minimal repro: `ab` shows 明 → wait 33 seconds → Space commits once; retry with Esc for no extra text. `wirm 2` → 国; ↓↑ across 5↔6; ←→ edit, Backspace delete. `functoin` + Tab → `function `, Enter → `functoin`.
- Predictions: valid Shift+1–5 after Chinese. `ab Space Shift+1` → 明天, `mlwkydhml Space Shift+1` → `更新firmware `. After English, `hello Space Shift+1` and `firmware Space Shift+2` must preserve layout symbols. Alt+digits, empty slots and idle Tab pass through. `hello Space Tab` → `hello world `. A space before English punctuation may remain.
- Test both Shift taps (under 500 ms), holds, chords, repeats, `my Down Shift Shift Space`, `STM32 GPIO_PIN`, focus loss, paste and engine exit. No lost, repeated or cross-field input. Bopomofo can intercept Shift even with `--isolate`. Record build, layout, commit, field, synthetic keys and expected/actual behavior, never private text.
- Diagnose startup with `dumpbin /dependents engine.exe`, seven files and matching versions. For missing candidates inspect focus in `lab/typing.cpp`, `eligible` in `tsf/service.cpp`, range and both HRESULTs in `tsf/edit.h`. Check `prediction.conf`, `tsf/client.h`, `engine/src/main.rs`, `shift-v2`, snapshot and ACK for incorrect picks. Do not relax sensitive-field checks.

## 5. Evidence and next step

- [e3b4d6d native CI](https://github.com/Jeff-WHY/Fusion_IME/actions/runs/52927763767): Windows Server 2022 build, direct loading, isolated pipe, eight prediction configurations, extraction and paired artifacts. Clean Linux clone: 49 offline, 60 full, 2 adapter tests and 11 replay tests. Not evidence from the new laptop. Engineering artifacts last seven days. Match commit and run/attempt, keep trusted copies offline and rebuild expired artifacts from source. Do not substitute a CLI archive.
- The Windows 11 Home 26300.9457 VM used QEMU keyboard events and TSF edit sessions in the RichEdit lab. With English passthrough we observed 明天, 明顯, 明白, 明確, 明星, `更新firmware `, `hello !`, `firmware @`, `hello world `, empty-slot `%`, `wirm 2`, capitals and a 33-second pause. **Open:** first rapid `ab` once reordered; Bopomofo intercepted `my` and Shift lost composition even with `--isolate`. Reproduce both first; record left/right Shift and original keyboard state separately.
- [Engineering log](platform/windows/ENGINEERING.en.md): trusted signing, reversible install, Win+Space, real DLL/engine communication, classic and packaged Notepad (VM package 11.2609.11.0), ordinary Edge/Chrome fields, a daily editor, Persistent, S01–S17, hardware performance and true independent removal remain open. `Uninstaller` only covers staged files. Do not relax allowlists or assume unknown fields are safe.

## 6. Shared core and rollback

`main` is the stable entry, `codex/core` shared validation, `codex/testing-b2` Ubuntu/IBus and `codex/windows-tsf-preview` Windows. `codex/windows-cli` is retired; do not rely on its existence. Ubuntu's `platform/windows` may not match this branch. Windows pins `fb77f8e` + `eb05237` (RAM/ACK) + `18d9b9f` (Shift); no cross-branch files required.

Compared core snapshot `2e8457d`: `f52f776` and `eb05237` have identical src/tests. `92233c4` parses prediction settings in Config, whereas the Windows engine calls `Session::configure_prediction`. Its patch conflicts at `src/session.rs:26`; **not synchronized**. Do not apply ACK twice or bring in R7 (`6c88c16`) or IBus. After approval inspect from another clean clone root:

```bat
git fetch origin refs/heads/codex/core
git log --oneline fb77f8e..FETCH_HEAD
git diff eb05237 f52f776 -- src tests
git diff 92233c4 HEAD -- src/session.rs src/policy.rs tests/intent.rs
git diff f52f776 92233c4 --binary | git apply --check -
```

The final check should fail without writing. Agree a pure core SHA first, adapt `prediction.conf` to shared Config separately, retain `shift-v2`, ACK and all eight combinations, then repeat sections 2–4. No whole-branch merge or file overwrite. For a future conflicting cherry-pick use `git cherry-pick --abort` in that isolated clone. Revert published changes as in section 1.

## 7. Paste into Codex on the new laptop

> Reply in Traditional Chinese. This Windows 11 x64 laptop is the only daily TSF writer. Read AGENTS.en.md, WINDOWS_HANDOFF.en.md, the Windows entry in TODO.en.md, keyboard_requirements.en.md, then README.en.md, USER_GUIDE.en.md, ENGINEERING.en.md and RECOVERY.en.md under platform/windows. Verify branch, remote, SHA, worktree, tools and CI. Report missing prerequisites first; if available run registration-free offline regressions. Separate expected, observed and untested results. Ask before downloads, dependency installation, launching the lab, shared API edits, pushing or any system change. No inherited permission for registration/removal, default keyboard changes, security policy changes, trust roots, private history, VM access or publication. Use public fixtures only. First isolate rapid ab reordering and Bopomofo Shift conflicts. Do not treat lab typing as a system IME. Do not rely on other chats.
