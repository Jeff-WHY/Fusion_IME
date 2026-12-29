# Fusion IME · Windows x64 TSF engineering acceptance guide

[繁體中文](USER_GUIDE.md) · **English**

**No desktop-validated ZIP exists yet. Do not install on a daily machine.** This tests physical keystrokes inside applications, not a terminal. These are proposed acceptance steps, not verified installation instructions. Proceed only after native automation succeeds, the maintainer confirms the build and a disposable VM is explicitly approved.

## Engineering build and prerequisites

- The planned `Fusion-IME-Windows-x64-TSF-ENGINEERING-UNVALIDATED.zip` is not the daily `Fusion-IME-Windows-x64-TSF.zip`. Use only a confirmed build. Verify its ZIP digest, `VERSION.txt` and `SHA256SUMS.txt`. Do not use Code → Download ZIP or mix engines from different builds.
- Use a snapshot-backed, isolated interactive Windows x64 desktop, a standard test account and synthetic text only. Check for the Traditional Chinese (Taiwan) language profile, the original keyboard and classic `%SystemRoot%\System32\notepad.exe`. Packaged Notepad may pass all keys through. Record this as unsupported; never rename a host to bypass checks.
- A prebuilt package should not require Rust, Visual Studio or Python. Extract everything into a new, fixed local directory not shared, synced or writable by other accounts. Do not move it while registered. Stop if unsigned files, scripts or permissions are blocked. Do not elevate, disable protections or change execution policy.

## Approved VM only

1. Open PowerShell in the extraction folder. Run `./profile.exe` without arguments to preview the DLL path, user COM key and language without registration. Save a snapshot and the original keyboard name first.
2. With network access, run `./Download.ps1` to fetch and verify seven public files against `research/sources.tsv`. Stop on any mismatch. Double-click `Start-Engine.cmd` and leave its console open. A second start should fail without disturbing the first engine.
3. **Only with separate registration approval**, run `./profile.exe install --approved-disposable-vm`. Require success. On failure, do not retry or force changes; use rollback below. The helper does not switch the default keyboard.
4. Look for `Fusion TSF (VM preview)` in the Traditional Chinese (Taiwan) keyboard options. If available, enable manually and select with Win+Space. If missing, stop and record it. Open a blank classic Notepad document and test an ordinary text area.
5. **Passthrough is not a pass.** Press `a`, `b`; expect `ab` preedit and candidate 明. Press Space once; only one 明 should remain. Repeat `ab`, then Esc; no extra text. Switch documents without carrying the composition to the second one. Switch away and back to clear candidates. Stop the engine and verify that `ab` passes through without duplication, loss or hangs.

## Physical keys: intended, not yet accepted

| Key | When to use | Expected result | Example |
|---|---|---|---|
| Tab | Accept highlight | Correct English and append a space | `functoin` → Tab → `function ` |
| Enter | Keep spelling | No correction or extra space | `functoin` → Enter → `functoin` |
| Space | Accept highlight | Commit exactly once | `ab` → Space → 明 |
| Esc | Cancel composition | Remove uncommitted text | `ab` → Esc |
| Backspace | Correct code | Remove preceding letter | `ab` → Backspace → `a` |
| 1–5 | Choose on current page | Select that slot | `wirm` → 2 → 国 |
| ↑ / ↓ | Move highlight | Cross a five-item boundary to change pages | `ab` → ↓ five times → 2 |
| Lowercase `z` | One missing root | One-position wildcard | Find 明 with `zb` |
| Plain ASCII punctuation, 0 / 6–9 | Finish raw text then pass the key | No duplication or reordering | `ab` → `,` → `ab,` |

Idle controls, digits and shortcuts should pass through. Shift-tap priority, left/right editing, mouse, smart spacing, prediction and private memory are not enabled. Test only unmodified lowercase Latin input. Passwords, unknown safety, nonempty selections, restricted hosts and browsers are excluded. Never test real passwords. A second everyday application remains a release gate.

## Disable, remove and roll back

1. Switch to the original keyboard and close test hosts. Press Ctrl+C in the console of the engine you started.
2. Only in the same approved VM, directory and account run `./profile.exe remove --approved-disposable-vm`. Verify success, disappearance of the profile and normal original keyboard operation. Never delete or overwrite loaded files.
3. Stop and restore the VM snapshot on failure, residue, inability to switch back, duplicate commits, lost keys or cross-field leakage. Do not delete registry entries manually. Restore or discard the VM even after success.

Anonymous report: commit / run, Windows build, application version, ordinary field type, physical keys, expected / actual result, error code and rollback outcome. Omit private input, paths, accounts, clipboard, full logs and unredacted screenshots.
