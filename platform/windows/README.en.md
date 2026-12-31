# Windows Alpha 1 · Acceptance status

[繁體中文](README.md) · [User guide](USER_GUIDE.en.md) · [Recovery checks](RECOVERY.en.md) · [Engineering notes](ENGINEERING.en.md)

[Windows laptop handoff](../../WINDOWS_HANDOFF.en.md)

**Not for daily use.** This page tracks `codex/windows-tsf-preview`, not the Linux checkout. Windows evidence below comes from the [e3b4d6d native run](https://github.com/Jeff-WHY/Fusion_IME/actions/runs/52927763767), not physical typing.

| Area | Implemented | Automated checks | Real Windows app | Daily distribution |
|---|---|---|---|---|
| TypingLab.exe | Two dedicated RichEdit fields | Separate endpoint | Windows 11 26300.9457 lab only; Shift tap conflict remains | No |
| DLL, engine, pipe | Yes | Windows Server 2022 direct loading and isolated endpoint passed | Untested | No |
| Shift, composition, selection and candidates | Partial | Key decisions and replay passed | Untested | No |
| D2 | RAM, off, predictions after acknowledgment | Windows public samples and callback tests passed | Untested | No |
| Standalone recovery | Staged files only | Isolated file tests passed | System removal untested | No |
| Signing, install and upgrades | Disabled | No registration executed | Untested | No |

Classic Notepad is a test target only. Packaged Notepad, Chrome, Edge, office and chat fields have not passed. Unknown safety must pass through. No desktop version has been accepted.

Next: reproduce in a separately approved Windows environment and review signing and deployment. Separate authorization is needed for registration, typing, shutdown, standalone removal, relogin and reinstall. Snapshot restoration is not proof of removal.
