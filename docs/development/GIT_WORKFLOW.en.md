# Git ownership and machine handoff

[繁體中文](GIT_WORKFLOW.md) · **English** · [Home](../../README.en.md)

| Branch | Sole writer and scope |
|---|---|
| `main` | Maintainer-reviewed stable work only. Default branch; no direct pushes. |
| `codex/core` | Core owner: `src/`, shared tests, `policy.conf` defaults, public manifests and fixtures. Do not develop inherited `fb77f8e` platform files here. |
| `codex/testing-b2` | Linux owner: `desktop/`, IBus tests and Ubuntu packaging. Keep the name for existing portable CLI CI. |
| `codex/windows-tsf-preview` | Windows lead chat: `platform/windows/`, native tests, engineering packages and branch docs. Stop writes on the previous machine before laptop takeover. |

[PR #1](https://github.com/Jeff-WHY/Fusion_IME/pull/1) made `main` the public Linux and CLI test baseline at `a3dd1dd`, not a stable release. The Windows TSF branch shares P1 (`a5f1cf7`); it does not inherit the Linux desktop. Do not cherry-pick this shared commit again.

## Daily start

Use separate clones. Never have two machines or chats writing the same branch. Inspect the output below. Stop on a wrong branch, unexpected upstream or local changes; preserve the original and clone separately. Only when clean and correctly tracked run `git merge --ff-only @{u}` (single-quote `@{u}` in PowerShell). Never force-push or reset on divergence.

```sh
git fetch --prune origin
git status --short --branch
git branch -vv
```

Stage reviewed paths only and check `git diff --cached`. Exclude dictionaries, private memory, personal settings, transcripts, build output and VMs. Hand over the full SHA, tests and outstanding gates.

## New Windows laptop

```sh
git clone --branch codex/windows-tsf-preview https://github.com/Jeff-WHY/Fusion_IME.git Fusion-Windows
cd Fusion-Windows
git status --short --branch
git log -1 --oneline
```

Read that branch’s `AGENTS.md` and `WINDOWS_HANDOFF.md` / `WINDOWS_HANDOFF.en.md`. If absent, consult the [engineering guide](https://github.com/Jeff-WHY/Fusion_IME/blob/codex/windows-tsf-preview/platform/windows/USER_GUIDE.en.md) and wait for handoff; do not register. The `e3b4d6d` lab is not Notepad, browser or system acceptance. Standalone Shift may still conflict.

## Sync and rollback

From `fb77f8e`, core adds `f52f776` (RAM and deferred ACK from `eb05237`), `92233c4` (prediction policy), then `6c88c16` (append-only R7). Run `cargo fetch --locked`, then `cargo test --locked --offline`. Prepare seven files per the [test guide](../install/TESTING.en.md), run `D=data cargo test --release --locked --offline -- --include-ignored` in Bash and repeat with `KEYBOARD_NO_ASPELL=1`. Push core only after tests pass.

Linux initially fast-forwards the clean baseline to core before adding IBus. Subsequently each platform compares previous and new core SHAs and runs `git cherry-pick -x <SHA>` only for missing core-only commits in order. On conflicts use `git cherry-pick --abort`; never merge platform branches together. Repeat [D1](../history/validation.en.md#d1-isolated-tests) and d2.8 matrices on Linux, native and host checks on Windows. For published mistakes use `git revert <SHA>` in reverse dependency order, retest both and record corresponding SHAs.

**First Windows sync exception:** `e3b4d6d` already includes `eb05237` and the separate Shift implementation in `18d9b9f`. Do not replay ACK or overwrite `session.rs`. Compare in the Windows clone:

```sh
git diff e3b4d6d 6c88c16 -- src tests policy.conf research/r7.tsv
```

Coordinate porting `92233c4` first: replace `configure_prediction` with shared `Config.prediction`, preserving other settings, revision checks and eight permission combinations. Then integrate `6c88c16`. Do not claim R7 without trusted caret context. `microcontroller`, `LEDs`, `MCUs`, `PCBs` and `GPIOs` remain missing; never rewrite existing letters.

## Linux d2.7–d2.8 change boundaries

- Shared Rust: `src/`, `tests/`, `policy.conf`, `research/r7.tsv` match core `6c47995`. No new core commit or Windows port is needed for these Linux fixes.
- `desktop/ibus.c` owns physical key transitions and modifier state. `desktop/bridge.rs` is **Linux adapter Rust**, not shared policy. Change both sides of a dispatch code together.
- Keep `desktop/package.sh`, `desktop/test-install.sh`, `desktop/test_bus.py` and `desktop/test_gtk.py` with their behavior changes. Record the observed version and outstanding physical checks in [TODO](TODO.en.md). Build outputs and profiles stay outside Git.

P1 shares `a5f1cf7` across both platforms, not a full branch merge. The Linux packaging script `packaging/desktop.sh` builds test artifacts; do not commit binaries or `data/`. The TSF engineering wrapper is Windows-specific.

## Prepare a GitHub Release

1. Use one successful [main run](https://github.com/Jeff-WHY/Fusion_IME/actions/workflows/portable.yml?query=branch%3Amain). Record the full commit and download the three ZIP artifacts unchanged. Verify their SHA-256 digests against the run, inspect the unpacked copies and complete the [license checklist](../../LICENSING.en.md). Never upload a test folder after dictionary setup.
2. In [Releases](https://github.com/Jeff-WHY/Fusion_IME/releases), draft a pre-release for that exact commit. Attach `keyboard-Linux-x64.zip`, `keyboard-Windows-x64.zip`, `Fusion-Linux-x64-IBus-test.zip`, the verified `ibus-keyboard-test_amd64.deb` extracted from the IBus ZIP, and `SHA256SUMS` for all four downloads. The IBus ZIP also has its own inner checksums. Include setup steps and unverified platforms. Do not include TSF builds from another branch.
3. Check the draft assets against the digests. Publish only after maintainer approval. Verify all four downloads signed out. Keep README linked to the release list so pre-releases are visible.
