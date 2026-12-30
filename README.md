<h1 align="center"><img src=".github/pixelcat.png" width="38" height="38" alt=""> PixelCatStatus Tray</h1>

<p align="center">
  <strong>要去開會了？在 Windows 系統匣的貓咪圖示按右鍵，選「開會中」，桌上的 USB 小螢幕就會跟著換圖。</strong><br>
  Right-click the cat in the Windows system tray to change the picture and message on your USB display.
</p>

<p align="center">
  <strong><a href="https://github.com/s930170280227-lab/PixelCatStatusTray/archive/refs/heads/main.zip">下載 ZIP · Python + Rust for Windows</a></strong>
  · <a href="https://github.com/s930170280227-lab/PixelCatStatus">看視窗版 · Window edition</a>
</p>

<p align="center">
  <img src="Rust/previews/lcd.png" width="400" alt="USB 副螢幕顯示工作中的像素貓、狀態文字、日期和時間">
</p>

## 選一款面板 · Choose your panel

同一個 ZIP 包含兩款系統匣版。下面是電腦上的切換面板，換造型不會改變 USB 螢幕上的圖片。

Both editions are in the ZIP. Themes only affect the Windows panel. The picture on your USB display stays the same.

| Python · 柔光 Soft UI | Rust · 浮島 Pulse |
| :---: | :---: |
| <img src=".github/soft.png" height="300" alt="Python 柔光面板"> | <img src="Rust/previews/pulse-panel.png" height="300" alt="Rust 浮島面板"> |
| [11 款造型，可自訂 · 11 customizable themes](Python.md#themes) | [9 款內建造型 · 9 built-in themes](Rust/README.md#themes) |
| Windows 10 / 11 · `USB35INCHIPSV2` | Windows 10 / 11 x64 · Rev A |
| `Windows/PixelCatStatusTray.exe` | `Rust/Windows/PixelCatRust.exe` |
| [使用說明 · Guide](Python.md) · [原始碼 · Source](Source/) | [使用說明 · Guide](Rust/README.md) · [原始碼 · Source](Rust/Source/) |

## 開始使用 · Quick start

1. 接上 **3.5 吋 Turing Smart Screen（480 × 320）**，將 ZIP 解壓縮到可寫入的資料夾。
2. 從上表選一個 EXE 執行，保留旁邊的 `status_images/`。Python 版也要保留 `themes/`。
3. 到工作列右下角找貓咪圖示，若沒看到就按 **∧**。滑鼠移上去可查看目前狀態，按右鍵開啟面板，再點選想顯示的狀態。

內建九張像素貓插圖。在 **管理狀態** 可更換文字和圖片，支援 PNG、JPEG 和動態 GIF。在 **設定** 可切換圖片或文字按鈕，也能設定登入 Windows 時自動啟動。

Connect a **3.5-inch Turing Smart Screen (480 × 320)**, extract the ZIP to a writable folder, and run one EXE from the table. Keep `status_images/` beside it, plus `themes/` for Python.

Hover over the tray icon to check your status. Right-click to pick one of nine pixel cats. Open **管理狀態** to add your own text, PNG, JPEG, or animated GIF. Use **設定** to switch between image and text buttons or start the app at sign-in. The interface is in Traditional Chinese.

> [!NOTE]
> 兩款各自儲存設定和圖片。換用另一款前，請先結束目前的程式，讓出 USB 螢幕。<br>
> Each edition keeps its own settings and images. Quit one before opening the other so it can use the USB display.

---

[問題回報 · Issues](https://github.com/s930170280227-lab/PixelCatStatusTray/issues) · [GPL-3.0-or-later](LICENSE) · [請我喝杯咖啡 · Ko-fi](https://ko-fi.com/cyu194)
