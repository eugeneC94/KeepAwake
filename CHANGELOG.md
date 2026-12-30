# Changelog

## v1.1.0 — Language migration from C# to Rust

- Replaced the C# Windows Forms release with a Rust implementation using Win32 and GDI+. The v1.1.0 number now identifies this migration. The previous published C# version was v1.0.1.
- Removed the visible countdown and periodic countdown refresh. The status area retains the most recent send time or failure time. The first action still waits one full interval.
- Display the interval range as `5~3600s` and limit it to 5–3600 seconds.
- Reworked key, movement, language and appearance dropdowns. A second click on the same field closes the list. Hovering does not select an item. Button drawing is double-buffered.
- Added optional launch at Windows sign-in and **Close to system tray**. Both are off by default. Launching the app never starts simulated input automatically.
- Minimize (–) always uses the Windows taskbar. Close (×) exits unless Close to system tray is enabled. Click the tray icon to restore, or right-click and choose Exit.
- Keep settings in `%LOCALAPPDATA%\KeepAwakeRust\options.txt`. Existing Rust trial settings remain readable. C# preferences are left untouched.

### 繁體中文

- 正式版開發語言由 C# 遷移至 Rust，介面採用 Win32 與 GDI+。
- 移除每秒倒數，執行時只保留上次送出時間或失敗時間。執行間隔顯示為 5~3600s。
- 修正下拉欄重複開合與文字閃爍，滑過只會反白，再點原欄位即可收合。
- 新增「開機後自動啟動」及「關閉視窗時縮至系統匣」，預設均關閉。
- 「－」一律縮至工作列。「×」預設結束程式，啟用系統匣選項後改為隱藏到通知區。點圖示還原，右鍵選「結束」退出。

## v1.0.1 — 2026-12-30

- Corrected the earlier v1.1.0 version label to v1.0.1.
- Click an open dropdown again to dismiss it without changing the selection. Menus now match the width of their controls.
- Added an upper-right Settings button and a dedicated close button.
- Added Japanese and Korean alongside English and both Chinese variants.
- Moved language and appearance into Settings and reduced the main window height.
- Added outlined dropdown controls with arrow-key navigation and a larger taskbar icon featuring a monitor and lightning bolt.
- Published build instructions and isolated tests in English.

## v1.0.0 — 2026-12-30

- Introduced a single Windows executable with configurable keyboard and mouse actions.
- Added a countdown, local preferences, three languages, and system, light, and dark themes.
