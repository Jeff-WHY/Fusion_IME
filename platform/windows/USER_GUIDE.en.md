# Windows x64 user guide

**You cannot select Fusion as a Windows keyboard yet.** Both ZIPs are engineering checks, not installers. Some Shift, selection and prediction tests pass in automation, but everyday typing is unverified.

[繁體中文](USER_GUIDE.md)

## If you just want to type

Keep your current keyboard and wait for a daily build. Extracting the main archive will not add Fusion to Win+Space. Do not use old registration tools, change security settings or install certificates.

## Planned daily workflow (not available yet)

1. **Prepare:** use a supported Windows x64 desktop and standard account. Save matching offline recovery first, then the main package. Check versions and digests.
2. **Install and switch:** wait for a verified signed installer and final instructions. Keep the original keyboard and choose Fusion manually with Win+Space.
3. **Type:** press physical `a`, `b` in blank Notepad. Expect preedit and 明. One Space should leave only 明. Repeat `ab` then Esc; no extra text should appear.
4. **Stop:** switch back first, then stop your own engine. Never force-close other apps.
5. **Remove and recover:** the future standalone helper should preview and remove that version. After signing in again, verify the original keyboards and defaults. Today's `Uninstaller` only manages engineering staging files. It cannot unregister a keyboard or upgrade/downgrade it.

## Intended physical keys

| State | Key | Expected result |
|---|---|---|
| Composing | Tab or Space | Accept highlight; `functoin` + Tab gives `function` plus one space |
| Composing | Enter / Esc | Enter keeps raw `functoin`; Esc cancels |
| Composing | Backspace / ← → | Delete or undo partial selection / move caret |
| Candidates | ↑ ↓ / 1–5 | Move and page / choose a slot; `wirm` + 2 gives 国 |
| Missing root | Lowercase `z` | Replace one root; `zb` finds 明 |
| Priority | Tap either Shift | Toggle Chinese/EN priority without disabling either; chords do not toggle |
| Predictions visible | Tab / Shift+1–5 | Tab accepts first; Shift selects valid slots after Chinese; `hello` + Space + Tab gives `hello world ` |
| Idle | Tab, digits, arrows, shortcuts | Pass through to the app |

The engineering engine retains up to 100 words and 200 pairs in memory only by default. Stopping it clears them. No persistence. Passwords, unknown safety and unsupported fields should pass through. Use public examples only, never real passwords.

**Report:** build, Windows and app versions, synthetic keys, expected/actual result and whether switching back worked. Omit accounts, paths, personal text and full logs. Engineers: see [recovery checks](RECOVERY.en.md).

## Engineering typing window (not a system keyboard)

Only in an explicitly approved test environment, extract the whole matching main ZIP to a new writable folder. From that folder run `pwsh -NoProfile -File .\Download.ps1` if permitted to download seven verified public files into `data`. Otherwise use previously verified matching data. Do not change execution policy. Launch `TypingLab.cmd`, wait for engine warmup and try the public examples in its two blank fields. Only this application's messages are processed. No registration or interception of other applications. Close the window and press Ctrl+C in its dedicated engine console. This does not validate Notepad or browsers.

If the existing Bopomofo IME takes the keys first, select its English passthrough mode (英 in the taskbar) before trying `ab`. The lab does not replace or disable your existing keyboard. Never enter passwords or personal text here.

In an approved lab, `TypingLab.cmd --isolate` requests keyboard isolation on the two lab text contexts only. It does not change the selected system profile. Verify actual output rather than relying on the status bar.

## Prediction keys

After a confirmed Chinese segment, Shift+1–5 selects an occupied prediction slot. After English or on an empty slot the keyboard layout supplies the symbol. Alt+digits pass through. Tab selects the first prediction by default. Composition numbers are unchanged. Try `ab Space Shift+1` → 明天, `mlwkydhml Space Shift+1` → `更新firmware `, `hello Space Tab` → `hello world `. English punctuation may retain a preceding automatic space. A Shift tap must be under 500 ms. The existing Bopomofo IME can still intercept Shift; `--isolate` did not reliably resolve it.

Restart the engine after editing `prediction.conf` next to the executable. Missing settings use Chinese-only Shift and Tab. `prediction.shortcut_scope=all_languages` includes English, `prediction.shortcut=none` disables number shortcuts, and `prediction.tab=false` disables prediction Tab. Use matched packages only.

## P1 dictionaries (main engineering ZIP only)

From the writable extracted directory run `./Download.ps1` in PowerShell. Enter `y` to fetch only missing files (up to 15.32 MiB), `i` to import a local folder or Enter to cancel. Use `./Download.ps1 check`, `./Download.ps1 import "D:\My Dictionaries"` or `./Download.ps1 repair` (optional local folder). The last command backs up corrupt files; it is not `Repair.cmd`. The wrapper runs `fusion-setup.exe dictionaries` against adjacent `data/`. See `THIRD_PARTY_NOTICES.en.md` before downloading. No registration. The standalone recovery ZIP has no dictionary tool.
