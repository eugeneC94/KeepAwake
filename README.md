# KeepAwake v1.1.0

[下載 KeepAwake.exe](https://github.com/eugeneC94/KeepAwake/releases/download/v1.1.0/KeepAwake.exe) · [Release notes](https://github.com/eugeneC94/KeepAwake/releases/tag/v1.1.0) · Windows x64 · Rust + Win32 + GDI+

## 使用方式

把 KeepAwake.exe 放在固定位置，直接開啟即可。調整間隔（5~3600s）、按鍵或滑鼠後按「開始執行」。首次輸入會等待完整間隔，之後顯示上次送出時間。按「測試一次」會立即送出輸入。自訂按鍵時可按 Esc 取消。

- 開機後自動啟動：在目前使用者登入 Windows 時開啟程式，不會自動開始送出輸入。要移動或刪除程式，請先取消勾選。在新位置可重新勾選。
- **關閉視窗時縮至系統匣**：勾選後，按「×」隱藏至通知區，執行中的工作會繼續。點圖示可還原，右鍵選「結束」可完全退出。未勾選時「×」直接結束程式。
- **最小化（－）**：一律縮至 Windows 工作列，點工作列的 KeepAwake 圖示即可還原。
- 兩項均預設關閉。其他偏好沿用 Rust 試用版的設定檔。原 C# 的 JSON 檔不會被改動或自動匯入。

請先確認前景視窗可以接收所選按鍵，僅在獲准的裝置與場合使用。離開裝置時請自行鎖定螢幕。

![Main window](docs/main.png)
![Settings](docs/settings.png)

## Getting started

Open KeepAwake.exe on Windows x64. Choose a key, mouse motion or both, then press Start. The first action follows one full interval. Test once sends immediately. Esc cancels key capture. Settings offers five languages, three themes, optional launch at Windows sign-in and optional **Close to system tray**. Minimize (–) always keeps the window on the taskbar. Close (×) exits by default. With the option enabled, Close hides the window in the notification area and leaves ongoing actions running. Click the tray icon to restore or right-click it and choose Exit to quit. Startup launches the window with input stopped.

## Build and test

Use PowerShell 7 and the x86_64-pc-windows-gnu Rust toolchain (tested with rustc 1.101.0, including rust-mingw and the bundled lld-link). No third-party crates are needed.

~~~powershell
./src/build.ps1
./src/test.ps1
./src/smoke.ps1
./src/ui-test.ps1
./src/startup-test.ps1
~~~

The release binary is built at `v1.1.0/KeepAwake.exe`. The earlier C# sources remain available through `src/build-csharp.ps1` and `src/test-csharp.ps1`.

The build embeds the original icon, logo and version resources. The first two tests replace SendInput with a recorder. The UI test requires a desktop, opens a test window and uses temporary preferences. The startup test redirects the registry code to a unique temporary key outside the Windows startup list.

See [Changelog](CHANGELOG.md), [Security](SECURITY.md) and [MIT license](LICENSE).
