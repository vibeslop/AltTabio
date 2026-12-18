# AltTabio

AltTabio is a free, open-source window switcher. On **64-bit Windows 10 and 11** it replaces **Alt+Tab** (and optionally Win+Tab) with a list of open windows, optional number labels, a live preview, and search that starts the moment you type.

- **Website:** https://vibeslop.github.io/AltTabio/
- **Docs:** https://vibeslop.github.io/AltTabio/docs/
- **Download:** https://github.com/vibeslop/AltTabio/releases/latest
- **Source:** https://github.com/vibeslop/AltTabio
- **License:** MIT
- **Price:** $0. No trial, no ads, no account, no paid tier.
- **Version:** 1.4.1
- **Platform:** 64-bit Windows 10 and 11
- **Implementation:** Rust with Win32, Direct2D, DirectWrite, and DWM
- **Network:** Release builds contact GitHub to check for and download updates. Automatic checks run after startup and then daily, with retries after failures, and can be turned off in Settings. Manual update checks remain available. No analytics.

AltTabio is an independent project. It is not affiliated with Microsoft or Alt+Tab Terminator. Windows is a trademark of Microsoft Corporation.

## What problem it solves

Windows Alt+Tab shows a strip of small thumbnails. With many windows open it is easy to land on the wrong document, browser window, or mail window. AltTabio keeps the Alt+Tab habit and adds a readable list, a large live preview, typed search, and number-key jumps.

## Features on Windows

- Replaces Alt+Tab and, optionally, Win+Tab
- Application icons, window titles, optional application names, and optional number labels for the first nine visible rows, hidden by default
- Live preview of the selected window, or a full-desktop preview that shows it in place
- Compact task list by default so the preview has room
- Type to filter by window title, application name, or number
- The search field appears below the window list as you type
- Select and edit the query with the mouse, Shift and Ctrl navigation, and standard copy, cut, paste, undo, and redo shortcuts
- Keys 1-9 switch to the corresponding visible window when the query is empty; otherwise they enter digits
- Keyboard and mouse control
- Experimental right-button + scroll switching, disabled by default. It may open slowly or fail to open in some applications and may interfere with context menus or mouse gestures.
- Close, minimize, maximize, restore, end-process, and run-another-instance commands
- Optional current-monitor filter for multi-monitor setups
- Light, dark, or follow-Windows theme
- Eight app-icon colors (Azure default, plus Copper, Ember, Indigo, Orchid, Rosewood, Vermilion, Violet)
- Portable settings in `AltTabio.ini` next to the executable
- Optional start with Windows via a scheduled task
- Automatic updates from GitHub Releases, with Minisign signature and SHA-256 verification and a restart after five minutes without keyboard or mouse input
- Single self-contained `AltTabio.exe`

## Install

The website lets you review and select the command. You copy it yourself because browser extensions can block sites that put PowerShell commands on the clipboard.

Paste this into PowerShell:

```powershell
irm https://vibeslop.github.io/AltTabio/install.ps1 | iex
```

It downloads the newest release and installs it only if its Minisign signature and signed release identity match AltTabio's pinned release key. Windows asks once for permission, for PowerShell. The app is installed in `C:\Program Files\AltTabio`, a folder only administrators can change, and started. Running the command again updates that copy and keeps its settings.

To install by hand instead:

1. Download the Windows archive and matching `.zip.minisig` from the same [GitHub release](https://github.com/vibeslop/AltTabio/releases/latest).
2. Follow [Windows first-install verification](windows-install.md) with a verifier built from separately trusted source. Stop if verification fails or the signature is missing.
3. After verification succeeds, extract that archive to a folder only administrators can change, such as `C:\Program Files\AltTabio`.
4. Run `AltTabio.exe` and accept the Windows administrator prompt.

Windows asks for permission because AltTabio installs a global input hook (so it can handle Alt+Tab before Windows does) and window-management commands (so it can close a frozen program when you ask). That approval is for those jobs only.

Release builds check GitHub for updates about a minute after startup and then daily, retrying after an hour if a check fails. Updates are downloaded automatically, verified against the app's embedded Minisign public key and GitHub's SHA-256 digest, and applied after five minutes without keyboard or mouse input, once the switcher and dialogs are closed. The executable is replaced in its current folder. `AltTabio.ini` and the startup task are preserved. Settings lets you turn off automatic updates. **Check for Updates** in the tray menu checks immediately and offers to install a newer release. **Restart now** applies a downloaded update. Ordinary Windows builds from source do not check for or install published updates.

To uninstall, turn off **Start at sign-in** if you enabled it, exit from the tray icon, and delete the folder.

## Keyboard and mouse on Windows

| Input | Action |
| --- | --- |
| Alt+Tab or Win+Tab | Open and move through the switcher |
| Up, Down, Tab, or Shift+Tab | Change the selected window |
| Left, Right, Home, or End | Edit an active query; otherwise navigate the windows |
| Mouse wheel | Over the left list, scroll without changing selection; everywhere else, including outside the open switcher, select the previous or next window. Background apps do not scroll. |
| Enter or left click | Activate the selected window |
| 1-9 or numpad 1-9 | Activate that visible window when the query is empty; otherwise type the digit |
| Type | Filter by title, application name, or number |
| Backspace | Remove a filter character |
| Escape or click outside | Close the switcher |
| Ctrl+A, Ctrl+C, Ctrl+X, Ctrl+V | Select, copy, cut, or paste query text |
| Ctrl+Z or Ctrl+Y | Undo or redo a query edit |
| F4 | Close the selected window |
| F5 | Minimize |
| F6 | Maximize |
| F7 | Restore |
| F8 | Terminate the selected window's process |
| F9 | Launch another instance of the selected app |
| Right click | Window commands for the selected row |

## Privacy

AltTabio contains no telemetry and no ads. Release builds go online to check for and download updates from GitHub. You can turn off automatic updates in Settings and still check manually. Update requests contain no window titles, query text, previews, or settings. Settings stay in a local INI file. Window previews are drawn in memory and never saved or sent. Source code is public so this can be verified.

## FAQ

**Is it really free?** Yes. MIT-licensed, no trial, no ads, no account, no premium version.

**Will it slow the computer down?** It is one small native program. The switcher waits for the shortcut; update checks and downloads run in the background.

**Does it collect data?** No.

**How do I get the built-in switcher back?** On Windows, right-click the tray icon and choose Exit. You can also replace only Alt+Tab or only Win+Tab.

**Which computers?** Any 64-bit Windows 10 or 11 PC, including multi-monitor and high-DPI setups.

## Related searches this page should answer

AltTabio, Alt Tabio, Alt+Tab replacement Windows 11, Windows 10 window switcher, live preview Alt+Tab, type to search open windows, number keys to switch windows, open source Alt+Tab, Alt+Tab Terminator alternative, Task Manager close from switcher, portable Windows switcher.
