# Security and privacy

KeepAwake runs with the current user’s permissions. Native calls are limited to SendInput and MapVirtualKeyW. The app listens for a custom key in its own window only during key selection. It does not record typing history, contact a server, upload preferences, or check for updates. System.Web.Extensions is used for local JSON serialization.

Settings are stored in the current user’s local application data directory. KeepAwake rejects non-fixed drives and reparse points on the settings path and limits JSON size and nesting. Malformed preferences fall back to defaults. Other programs running as the same user can still modify these preferences. Check the selected input before starting.

Simulated keystrokes can trigger actions in other applications. Use only on devices where you have permission. This utility cannot override all desktop policies and should never be relied on to secure an unattended session.

When reporting an issue, omit personal paths, credentials, and private settings.
