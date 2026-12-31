# Alpha 1 · Engineering and standalone recovery packages

[繁體中文](RECOVERY.md) · **No desktop acceptance. Do not install or distribute for daily typing.** Registration has been removed. There is no keyboard to enable. Never use an older profile.exe or regsvr32. Both packages are engineering checks only.

Read [Who can test](USER_GUIDE.en.md) first. On a new laptop stop at preview. No prior VM approval transfers.

## Save recovery first

1. Obtain `Alpha1-Uninstaller-ENGINEERING-UNVALIDATED` first, then `Alpha1-ENGINEERING-UNVALIDATED` from the same run. Save both to trusted offline media rather than relying on seven-day links. Verify external ZIP digests, extract separately, match commit, run and attempt in `VERSION.txt`, and check `SHA256SUMS.txt`. Never mix builds.
2. Double-click `Status.cmd` in recovery. No network, original folder, dictionary or developer tools needed. `Repair.cmd`, `Uninstall.cmd` and `Clean.cmd` are previews only. Scope is the matching file staging area under this account's `%LOCALAPPDATA%\FusionIME-Alpha`. This is not a system uninstaller for previous previews or Stable.
3. Only in a separately approved disposable VM: preview with `./recovery.exe stage` in PowerShell in the main folder, then use `./recovery.exe stage --apply` to stage two verified binaries. No registration, default changes or startup. Restore missing files with `./recovery.exe repair --apply` from the matching main package. Recovery cannot reconstruct missing binaries by itself.
4. To clean up, switch back manually, close test apps normally and stop your own engine with Ctrl+C. Preview first, then run `./recovery.exe remove --apply` from standalone recovery. Clean requires `./recovery.exe clean --confirm-clean-alpha1`. Both currently remove only verified staged EXE, DLL and ownership record; no private data, settings or caches exist. Download and extraction folders are not deleted. Run Status again to check staging is absent and verify the original keyboard is unchanged.
5. For locks close the relevant application and retry without force. Stop and report incompatible versions, missing or corrupt records, registration conflicts, residue or policy blocks. Do not manually delete registry entries, relax permissions or elevate. No in-place upgrade/downgrade. This helper does not remove older registered previews.
