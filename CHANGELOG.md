# Changelog

## How versions work here

Poseidon follows [Semantic Versioning](https://semver.org) with the usual reading of `0.x`:

- **Patch (`0.5.1` → `0.5.2`)**: anything that does not break existing use. Fixes, UI work, new commands, new fields in the JSON.
- **Minor (`0.5.x` → `0.6.0`)**: a break. A command, flag, exit code or JSON field was removed, renamed or changed meaning, or saved state needs migrating.
- **`1.0.0`**: the `--json` contract and the saved state are stable enough to promise.

A version is a release, not a commit. Work collects under **Unreleased** and is tagged once, when it is ready to install.
Commit messages do not carry version numbers.

The version lives in `src/cli.blood` (`VERSION`), `package.blood` and `desktop/Cargo.toml`. `scripts/build.ps1` fails if they differ.

## 0.5.1 (unreleased)

### Added
- The fleet page is a harbor: each boat is a real VM. Orange sails were created by Poseidon, white ones came from elsewhere, stopped VMs are moored.
- New VM dialog that starts from the task, names the VM, previews size, shutdown time and cost, and lists what stays on your machine.
- Visual batch composer, command palette (`Ctrl+K`), and redesigned snapshots, activity and preferences pages.
- A living harbor: waves, clouds, gulls and boats that rock. A new VM leaves the port, a paused one sails back to the quay, a destroyed one leaves over the horizon.
- The sky follows the clock, with dawn, day, dusk and night. At night the windows light up and the lighthouse turns.
- Motion across the app: page entrances, dialogs, figures that count up, and ships that change with the VM size.
- Preferences to turn motion off or keep it always day. Motion follows the Windows animation setting by default.
- Scenery is drawn at 24 frames a second whatever the monitor, and stops when the window is minimized or has been out of focus for 30 seconds.
- Native folder picker and recent repositories.
- Sizes the account cannot start are shown as unavailable.
- The wallet figure shows how long the balance lasts at the current spend.

### Fixed
- "Mais 1 hora" replaced the remaining lifetime with one hour, which could shorten it. It now adds an hour, up to the maximum.
- VMs that were never measured showed 0% usage and an invented chart.
- Changing the form after checking a plan could create the VM with the old plan.
- Refusals from the control plane were hidden behind the open dialog.
- External links open through the default browser handler instead of `cmd /c start`.

## 0.5.0 (2026-12-26)
- Fresco Cicládico design, slide-over VM inspector, matching window chrome.

## 0.4.0 (2026-12-26)
- Native Windows desktop app (Win32 and WebView2).

## 0.3.0 (2026-12-25)
- Local app with an authenticated loopback API and a shortcut installer.

## 0.2.0 (2026-12-25)
- Snapshots, batch scheduler, SSH provider, fleet watch and CI.

## 0.1.0 (2026-12-25)
- First version: isolated remote worktrees on Boat and Docker, driven by a `--json` CLI.

Versions 0.2.0 to 0.5.0 were cut a few hours apart, one per feature, before these rules existed.
