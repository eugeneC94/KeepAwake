# Security and privacy

KeepAwake runs as the current user. It simulates keyboard and mouse activity using Windows SendInput. Custom key selection is limited to the app while key capture is active. The program does not collect typing history, connect to a network or request administrator privileges.

The Rust app stores local options in `%LOCALAPPDATA%\KeepAwakeRust\options.txt`. It checks the local drive and rejects reparse points along the settings path. Input is limited to 4096 bytes. Other applications running as the same user may change preferences. Verify the selected action before starting.

Launch at sign-in is opt-in and writes the quoted executable path to the KeepAwakeRust value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. Uncheck it before moving or deleting the executable. To remove a stale entry, use Windows startup management or remove only this value. Launching does not start simulated input. Close to system tray is independent. Minimizing to the taskbar or hiding in the tray does not stop ongoing actions. Select Stop or exit the program to stop sending input.

Inputs may trigger shortcuts or submit data in foreground applications. Respect device policies, use only on authorized devices, and lock your session before leaving it unattended. This utility cannot guarantee an unlocked session.
