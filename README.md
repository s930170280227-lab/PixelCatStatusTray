# PixelCatStatus Tray

[![Python](https://img.shields.io/badge/Python-3776AB?logo=python&logoColor=white)](Python.md)
[![Rust](https://img.shields.io/badge/Rust-A53B18?logo=rust&logoColor=white)](Rust/README.md)

在 Windows 系統匣的貓咪圖示上按右鍵，就能切換 USB 小螢幕上的像素貓和狀態文字。螢幕也會顯示日期和時間。

Right-click the cat in the Windows system tray to change the picture and status on your USB display. The date and time appear alongside them.

<p align="center">
  <img src="Rust/previews/lcd.png" width="480" alt="USB 副螢幕預覽，工作中的像素貓、日期與時鐘">
</p>

**[下載 ZIP · Download](https://github.com/s930170280227-lab/PixelCatStatusTray/archive/refs/heads/main.zip)** · [繁體中文](#繁體中文) · [English](#english) · [Ko-fi](https://ko-fi.com/cyu194)

| Python 系統匣版 · Python Tray | Rust 系統匣版 · Rust Tray |
| :---: | :---: |
| ![Python 柔光 Soft UI](.github/soft.png) | ![Rust 浮島 Pulse](Rust/previews/pulse-panel.png) |
| [十一款造型，可自訂配色 · 11 editable themes](Python.md#themes) | [九款內建造型 · Nine built-in themes](Rust/README.md#themes) |
| `Windows/PixelCatStatusTray.exe` | `Rust/Windows/PixelCatRust.exe` |
| [使用說明 · Guide](Python.md) · [原始碼 · Source](Source/) | [使用說明 · Guide](Rust/README.md) · [原始碼 · Source](Rust/Source/) |

## 繁體中文

### 主要功能

- 滑鼠移到系統匣的貓咪圖示，就能看到目前狀態。
- 內建九張像素貓插圖。去開會前點「開會中」，回到座位再切回「工作中」。
- 在「管理狀態」新增或排序常用選項，替每個狀態設定文字和圖片。支援 PNG、JPEG 和動態 GIF。
- 切換面板可選圖片或文字按鈕，支援登入 Windows 時自動啟動。

### 開始使用

適用於 Windows 10／11 和 3.5 吋 Turing Smart Screen（480 × 320）。Python 版對應 `USB35INCHIPSV2`，Rust 版適用於 x64 和 Rev A 螢幕。

1. 接上 USB 副螢幕，下載並解壓縮 ZIP。
2. 從上表選一款執行，保留執行檔旁的資料夾。
3. 在工作列右下角找到貓咪圖示，按右鍵選擇狀態。找不到圖示時，展開隱藏的圖示。

兩款各自儲存設定和圖片。換用另一款前，請先結束目前的程式。

## English

### Features

- Hover over the cat in the system tray to check your current status.
- Choose from nine pixel cat illustrations or use your own PNG, JPEG or animated GIF.
- Add and reorder statuses, customize the text on the display and choose image or text buttons.
- Optionally start the app when you sign in to Windows.

### Getting started

For Windows 10 or 11 and a 3.5-inch Turing Smart Screen (480 × 320). The Python edition targets `USB35INCHIPSV2`. The Rust edition requires x64 Windows and targets Rev A displays. The interface is in Traditional Chinese.

1. Connect the USB display, download the ZIP and extract it.
2. Run one of the executables listed above. Keep the folders beside it.
3. Right-click the cat in the system tray and choose a status. Check the hidden icons if you don’t see it.

Each edition keeps its own settings and images. Quit the current app before switching editions.

---

[Python 視窗版 · Window edition](https://github.com/s930170280227-lab/PixelCatStatus) · [問題回報 · Issues](https://github.com/s930170280227-lab/PixelCatStatusTray/issues) · [GPL-3.0-or-later](LICENSE)
