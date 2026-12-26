# PixelCatStatus Tray · Rust

A portable Windows system tray app written in Rust for displaying your status on a 3.5-inch USB screen.

以 Rust 開發的可攜式 Windows 系統匣工具，隨時切換工作與生活狀態，同步顯示於 3.5 吋 USB 副螢幕。

> [返回 Tray 雙版本首頁 · Both Tray editions](../README.md)

**[下載 ZIP · Download](https://github.com/s930170280227-lab/PixelCatStatusTray/archive/refs/heads/main.zip)** · [繁體中文](#繁體中文) · [English](#english) · [更多預覽 · Screenshots](previews/) · [Source](Source/) · [Ko-fi](https://ko-fi.com/cyu194)

| 浮島 Pulse · Image buttons | 浮雕 Neo · Image buttons |
| :---: | :---: |
| ![浮島 Pulse 圖片模式](previews/pulse-panel.png) | ![浮雕 Neo 圖片模式](previews/neo-panel.png) |

## 繁體中文

### 專案介紹

開會、上課或暫時離開座位時，在系統匣的貓咪圖示上按右鍵，就能選擇要顯示在副螢幕上的狀態。

### 主要功能

- 內建九張像素風貓咪插圖，支援 PNG、JPG/JPEG 及動態 GIF。
- 提供[圖片](previews/classic.png)與[文字](previews/classic-text.png)兩種模式，內建經典、麥塊 Minecraft、魔物獵人 荒野、浮島 Pulse、浮雕 Neo 五款造型。
- 可在「[管理狀態](previews/editor.png)」新增、編輯及排序狀態，自訂圖片與螢幕顯示文字。

### 安裝與執行

適用於 Windows 10／11 x64 及 Turing Smart Screen 3.5 吋 Rev A（480 × 320）。下載 ZIP 並解壓縮至可寫入的資料夾，接上副螢幕，進入 [Rust/Windows](Windows/) 執行 `PixelCatRust.exe`。

滑鼠移到貓咪圖示上即可查看狀態。右鍵開啟面板，左鍵點圖示可收起面板，程式仍會常駐系統匣。在「[設定](previews/settings.png)」可切換造型、顯示模式及登入時啟動。

更新時請先結束程式，保留 EXE 同層的 `status_images/` 和 `settings.json`。同一台 USB 螢幕一次只能由一個版本使用。

## English

### Overview

Before a meeting, a class or a break, right-click the cat in the system tray to choose a status for your USB display.

### Features

- Nine pixel-art cat illustrations with support for PNG, JPEG, and animated GIFs.
- Choose image or text buttons and switch between Classic, Minecraft, Wilds, Pulse, and Neo.
- Add, edit, and reorder statuses with your own images and labels.

### Getting started

For Windows 10 or 11 x64 and the 3.5-inch Turing Smart Screen Rev A (480 × 320). Extract the ZIP to a writable folder, connect the display, and run `Rust/Windows/PixelCatRust.exe`. The interface is in Traditional Chinese.

Hover over the tray icon to see your status. Right-click to open the panel. Left-click the icon to hide the panel without quitting. Use **設定** for themes, display mode, and startup options.

Quit the app before updating and keep `status_images/` and `settings.json` beside the EXE. Run only one edition per USB display.

## Build from source / 從原始碼建置

Run in [Rust/Source](Source/) with Rust for Windows x64. 使用 Windows x64 Rust 工具鏈，在 [Rust/Source](Source/) 執行下列指令。

```powershell
cargo test --locked --release
cargo build --locked --release
```

Keep `status_images/` beside the built EXE. 將 `status_images/` 放在建置完成的 EXE 旁即可執行。

## License & credits / 授權與致謝

[GPL-3.0-or-later](../LICENSE) · [Slint](https://github.com/slint-ui/slint) · [tray-icon](https://github.com/tauri-apps/tray-icon) · [rfd](https://github.com/PolyMeilex/rfd)

USB display protocol adapted from [turing-smart-screen-python](https://github.com/mathoudebine/turing-smart-screen-python/) © 2021 Matthieu Houdebine (mathoudebine). USB 螢幕通訊程式碼移植自該專案。

## Support / 支持開發

[GitHub Issues · 問題回報](https://github.com/s930170280227-lab/PixelCatStatusTray/issues) · [Buy me a coffee on Ko-fi · 請我喝杯咖啡](https://ko-fi.com/cyu194)
