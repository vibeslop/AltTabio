# AltTabio

AltTabio replaces Alt+Tab on 64-bit Windows 10 and 11. See your open windows in a list, preview the selected window, and type to search by title or app.

[Website](https://vibeslop.github.io/AltTabio/) · [Docs](https://vibeslop.github.io/AltTabio/docs/) · [Download for Windows](https://vibeslop.github.io/AltTabio/AltTabioSetup.exe)

![AltTabio on Windows with a compact window list and a live preview of AltTabio.png in Paint](docs/images/hero-switcher.png)

[More Windows screenshots](docs/screenshots.md)

Press 1–9 to jump to a window or right-click a row to close, minimize, maximize, or end a program. You can also use Win+Tab.

AltTabio is free and open source. It has no ads, accounts, or tracking. It only goes online to check for and download updates.

## Install

[Download for Windows](https://vibeslop.github.io/AltTabio/AltTabioSetup.exe). Open **AltTabioSetup.exe**. When AltTabio starts, press **Alt+Tab** to try it.

Setup needs administrator access. Windows may show “Windows protected your PC” or “Unknown publisher” because the installer has no Windows code-signing certificate. Setup verifies the app inside it. You can also [install with PowerShell](https://vibeslop.github.io/AltTabio/docs/#powershell-windows) or [verify the ZIP yourself](docs/windows-install.md).

## Controls

Letting go of Alt switches to the selected window. If you start typing to search, the switcher stays open until you press Enter or click a result.

| Input | Action |
| --- | --- |
| Alt+Tab or Win+Tab | Open and step through windows |
| Up, Down, Tab, Shift+Tab | Move selection |
| Mouse wheel | Scroll over the list, or step through windows elsewhere |
| Type | Filter by title, app name, or number |
| 1–9 | Jump to that row (when not searching; number labels are off by default) |
| Enter or click | Switch to the selected window |
| F4–F9 or right-click | Close, minimize, maximize, restore, end program, or open another window |
| Escape or click outside | Close without switching |

## Settings, updates, and uninstall

Open **Settings** from the tray icon. AltTabio is available in 13 languages (English, German, Spanish, French, Italian, Polish, Brazilian Portuguese, Russian, Ukrainian, Japanese, Korean, Simplified Chinese, and Traditional Chinese). See the [Docs](https://vibeslop.github.io/AltTabio/docs/) for every shortcut, setting, and permission detail.

AltTabio checks for updates daily and updates itself while your computer is idle, keeping your settings. You can turn off automatic updates in Settings and check manually from the tray icon. For technical details on Windows updates, see [docs/windows-updater.md](docs/windows-updater.md).

To uninstall, turn off **Start at sign-in** if enabled, exit from the tray icon, and delete `C:\Program Files\AltTabio`.

## Building and license

For building from source and contributing, see [CONTRIBUTING.md](CONTRIBUTING.md#building) and [AGENTS.md](AGENTS.md).

AltTabio is licensed under the [MIT License](LICENSE). Third-party licenses are listed in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
