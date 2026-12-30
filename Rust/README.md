# PixelCatStatus Tray · Rust

A portable Windows system tray app written in Rust for displaying your status on a 3.5-inch USB screen.

以 Rust 開發的可攜式 Windows 系統匣工具，隨時切換工作與生活狀態，同步顯示於 3.5 吋 USB 副螢幕。

> [返回 Tray 雙版本首頁 · Both Tray editions](../README.md)

**[下載 ZIP · Download](https://github.com/s930170280227-lab/PixelCatStatusTray/archive/refs/heads/main.zip)** · [繁體中文](#繁體中文) · [English](#english) · [更多預覽 · Screenshots](previews/) · [Source](Source/) · [Ko-fi](https://ko-fi.com/cyu194)

| 浮島 Pulse · Image buttons | 夜暈 Halo · Image buttons |
| :---: | :---: |
| ![浮島 Pulse 圖片模式](previews/pulse-panel.png) | ![夜暈 Halo 圖片模式](previews/halo.png) |

## 繁體中文

### 專案介紹

開會、上課或暫時離開座位時，在系統匣的貓咪圖示上按右鍵，就能選擇要顯示在副螢幕上的狀態。

### 主要功能

- 內建九張像素風貓咪插圖，支援 PNG、JPG/JPEG 及動態 GIF。
- [九款造型](#themes)都能切換圖片或文字按鈕，打勾的是目前狀態。
- 可在「[管理狀態](previews/editor.png)」新增、編輯及排序狀態，自訂圖片與螢幕顯示文字。

### 安裝與執行

適用於 Windows 10／11 x64 及 Turing Smart Screen 3.5 吋 Rev A（480 × 320）。Python 和 Rust 版共用同一個 ZIP。解壓縮到可寫入的資料夾，接上副螢幕，執行 [`Rust/Windows/PixelCatRust.exe`](Windows/)。同一台副螢幕一次只能用一個版本。

滑鼠移到貓咪圖示上即可查看狀態。右鍵開啟面板，左鍵點圖示可收起面板，程式仍會常駐系統匣。在「[設定](previews/settings.png)」可切換造型、顯示模式及登入時啟動。

### 從獨立 Rust 版更新

結束舊版，先備份原資料夾。從解壓縮後的 `Rust/Windows/` **只複製 `PixelCatRust.exe`** 到原資料夾，取代舊執行檔。保留原本的 `settings.json`、`status_images/` 和自訂背景。舊造型若已停用，程式會改用「經典」。

## English

### Overview

Before a meeting, a class or a break, right-click the cat in the system tray to choose a status for your USB display.

### Features

- Nine pixel-art cat illustrations with support for PNG, JPEG, and animated GIFs.
- Choose image or text buttons in any of the [nine themes](#themes). A check mark shows the current status.
- Add, edit, and reorder statuses with your own images and labels.

### Getting started

For Windows 10 or 11 x64 and the 3.5-inch Turing Smart Screen Rev A (480 × 320). The ZIP contains both Python and Rust editions. Extract it to a writable folder, connect the display, and run [`Rust/Windows/PixelCatRust.exe`](Windows/). Use one edition per display. The interface is in Traditional Chinese.

Hover over the tray icon to see your status. Right-click to open the panel. Left-click the icon to hide the panel without quitting. Use **設定** for themes, display mode, and startup options.

### Updating from standalone PixelCatRust

Quit the old app and back up its folder. From the extracted `Rust/Windows/` folder, copy **only `PixelCatRust.exe`** over the old executable. Keep your existing `settings.json`, `status_images/`, and custom backgrounds. If your previous theme is no longer available, the app uses Classic.

<a id="themes"></a>

## 造型預覽 · Themes

| 未按下 · Idle | 按住 · Pressed | 已選取 · Selected |
| :---: | :---: | :---: |
| ![Liquid Glass，中央的外出中按鈕尚未選取](previews/glass-idle.png) | ![按住外出中，按鈕向內凹](previews/glass-pressed.png) | ![放開後切換到外出中，按鈕保持凹下並顯示勾號](previews/glass-text.png) |

在「設定」開啟[造型選單](previews/theme-menu.png)。Open **設定 → 造型** to switch themes.

| 造型 · Theme | 圖片／文字 · Image / Text | 設定／管理狀態 · Settings / Editor |
| --- | --- | --- |
| 經典 Classic | [圖片](previews/classic.png) · [文字](previews/classic-text.png) | [設定](previews/classic-settings.png) · [管理狀態](previews/editor.png) |
| 麥塊 Minecraft | [圖片](previews/minecraft.png) · [文字](previews/minecraft-text.png) | [設定](previews/minecraft-settings.png) · [管理狀態](previews/minecraft-editor.png) |
| 魔物獵人 荒野 Wilds | [圖片](previews/wilds.png) · [文字](previews/wilds-text.png) | [設定](previews/wilds-settings.png) · [管理狀態](previews/wilds-editor.png) |
| 浮島 Pulse | [圖片](previews/pulse-panel.png) · [文字](previews/pulse.png) | [設定](previews/pulse-settings.png) · [管理狀態](previews/pulse-editor.png) |
| 夜暈 Halo | [圖片](previews/halo.png) · [文字](previews/halo-text.png) | [設定](previews/halo-settings.png) · [管理狀態](previews/halo-editor.png) |
| 星空 Cosmos | [圖片](previews/cosmos.png) · [文字](previews/cosmos-text.png) | [設定](previews/cosmos-settings.png) · [管理狀態](previews/cosmos-editor.png) |
| 競速 Racing | [圖片](previews/racing.png) · [文字](previews/racing-text.png) | [設定](previews/racing-settings.png) · [管理狀態](previews/racing-editor.png) |
| Liquid Glass | [圖片](previews/glass.png) · [文字](previews/glass-text.png) | [設定](previews/glass-settings.png) · [管理狀態](previews/glass-editor.png) |
| 復古掌機 Retro | [圖片](previews/retro.png) · [文字](previews/retro-text.png) | [設定](previews/retro-settings.png) · [管理狀態](previews/retro-editor.png) |

麥塊、荒野和星空可自訂背景。將自己的 JPG 分別命名為 `minecraft.jpg`、`wilds.jpg` 或 `cosmos.jpg`，放在執行檔所在的資料夾，再重新啟動程式。移走圖片即可恢復內建背景。

For a custom background in Minecraft, Wilds, or Cosmos, put your own `minecraft.jpg`, `wilds.jpg`, or `cosmos.jpg` beside the EXE and restart. Remove the file to restore the built-in background.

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
