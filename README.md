# KeepAwake

[Download KeepAwake.exe](https://github.com/eugeneC94/KeepAwake/releases/download/v1.0.1/KeepAwake.exe) · [Release notes](https://github.com/eugeneC94/KeepAwake/releases/tag/v1.0.1)

A small offline Windows utility for keeping a local session active during presentations and other attended tasks. Built with C# and Windows Forms. No installer, administrator privileges, or third-party packages required.

![KeepAwake in English](docs/main.png)
![Settings in dark mode](docs/settings.png)

## Getting started

On Windows 10 or 11 with .NET Framework 4.8, build the project and open `v1.0.1\KeepAwake.exe`. The executable contains its own icons and can be moved on its own.

1. Set an interval from 5 to 3,600 seconds. The default is 30 seconds.
2. Choose a key, mouse movement, or both. Press Esc to cancel custom key selection.
3. Select **Test once** to send input immediately. **Start** waits one full interval before the first action. Use **Stop** to change input options.
4. Click a dropdown again to close it without changing your selection. Open **Settings** in the upper-right corner to choose English, Traditional Chinese, Simplified Chinese, Japanese, or Korean and a light, dark, or system theme.

Input goes to the foreground application. A custom key can trigger a shortcut or submit a form. Choose an unused key such as F15 and test in a safe window. Use only where authorized, respect device policies, and lock your computer when leaving it unattended. Successful input delivery does not guarantee that Windows will stay unlocked.

## Build and test

Run these commands from the project root in Windows PowerShell. The scripts use the 64-bit .NET Framework compiler included with Windows.

~~~powershell

.\src\build.ps1
.\src\test.ps1
~~~

The build embeds the supplied monitor icon. The test script substitutes an in-memory input recorder and a temporary preferences directory. It checks key sequences, mouse movement, language and theme changes, and settings recovery without sending actual input.

## Privacy

Preferences are saved on close to `%LOCALAPPDATA%\KeepAwake\config.json`. There is no telemetry, update service, or network client. See [Security](SECURITY.md) for details.

## License

[MIT](LICENSE) © 2026 eugeneC94.
