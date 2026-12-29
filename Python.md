# PixelCatStatus Tray · Python

[返回首頁 · Both editions](README.md) · [繁體中文](#繁體中文) · [English](#english) · [造型預覽 · Themes](#themes) · [下載 ZIP · Download](https://github.com/s930170280227-lab/PixelCatStatusTray/archive/refs/heads/main.zip)

| 暮窗 Nix | 麥塊 Minecraft |
| :---: | :---: |
| ![暮窗 Nix 圖片模式](.github/python/island.png) | ![麥塊 Minecraft 圖片模式](.github/python/minecraft.png) |

## 繁體中文

### 專案介紹

PixelCatStatus Tray 是一款輕量化桌面狀態管理工具，適用於個人工作桌、辦公室及實驗室。程式啟動後常駐於 Windows 系統匣。使用者可透過右鍵面板切換狀態，並將對應圖片、動畫、狀態文字及即時時鐘同步顯示於 USB 副螢幕。

### 主要功能

- 按一下即可切換狀態，USB 副螢幕也會即時更新。
- 內建九張像素風貓咪狀態圖片。
- 提供圖片及文字兩種顯示模式，支援十一款內建造型及自訂造型。
- 支援新增、刪除、重新命名及排序狀態，自訂顯示文字。
- 支援 PNG、JPG/JPEG 及動態 GIF，可直接由 Windows 檔案總管拖曳匯入。
- 即時圖片預覽及自動等比例縮放。
- 每個狀態各有一張圖片，檔名與狀態名稱相同。
- 可從系統匣快速切換狀態，也可設定開機時自動啟動（限執行檔版本）。
- 局部畫面更新，降低 USB 資料傳輸量。
- 可攜式設計，設定及圖片皆儲存於程式所在目錄。

### 系統需求

- Windows 10 或 Windows 11。
- Turing Smart Screen 3.5 吋 USB 副螢幕，橫向解析度 480 × 320（`USB35INCHIPSV2`）。其他螢幕型號尚未驗證。
- 從原始碼執行時，需 Python 3.11 及 Tkinter。

### 安裝與執行

#### 使用執行檔

下載 ZIP 並解壓縮至可寫入的資料夾。接上 USB 副螢幕後，開啟 [Windows](Windows/) 資料夾，按兩下 `PixelCatStatusTray.exe` 即可使用，無須安裝 Python。請保留與執行檔同層的 `status_images/` 及 `themes/` 資料夾。

### 使用方式

將滑鼠移至系統匣的貓咪圖示即可查看目前狀態，按右鍵開啟切換面板。若未顯示圖示，請展開工作列右下角的隱藏圖示。

| 功能 | 操作方式 |
| --- | --- |
| 連續切換狀態 | 點選狀態後面板會保持開啟。按 Esc 或點面板外即可收起。 |
| 預覽動畫 | 在「設定 → 顯示模式」選「圖片」，滑鼠移到 GIF 上即可播放，點一下才切換。選「文字」可縮小面板。 |
| 自訂狀態 | 開啟「管理狀態」，新增、改名、排序或修改顯示文字。可拖入 PNG、JPG、JPEG、GIF，確認預覽後按「儲存並套用」。 |
| 檢查連線 | 已連線時只顯示狀態。未連線或連線異常時，可點上方 USB 狀態查看詳情，或按「連接 USB」重試。 |
| 開機啟動或離開 | 在「設定 → 開機自動啟動」選擇「關閉」或「開啟」（限 EXE）。打勾的選項為目前設定。如需離開，請點選首頁右下角的「結束程式」。 |

**更新舊版**　先結束程式，備份 `settings.json`、`status_images/` 和 `themes/`。換上新版 EXE 和隨附造型，保留自己的設定、圖片和自訂造型。兩個版本共用同一個開機啟動項目，請一次只執行一版。

### 自訂造型

在「設定 → 介面造型」可選擇柔光 Soft UI、柔光 霓虹夜、暮窗 Nix、麥塊 Minecraft、經典、魔物獵人 荒野、NVIDIA、AMD、ROG、SAMSUNG 或 SAMSUNG 深色。程式會自動儲存造型及顯示模式。切換造型時，面板尺寸及按鈕位置維持不變，也不影響 USB 副螢幕的顯示內容。

每款造型下方都有秒數條，每分鐘歸零。麥塊是經驗條。暮窗 Nix 裡有隻看晚霞的黑貓。把滑鼠移到上方的紫色小臉，就能看到目前狀態。柔光 Soft UI 以浮雕光影呈現按鈕的按壓及回彈效果。SAMSUNG 深色採用深灰色圓角卡片及淺藍色選取按鈕，無須啟用 Windows 透明效果。

[十一款內建造型](Windows/themes/) 皆可編輯。品牌及遊戲造型為非官方設計。

**自訂柔光 Soft UI 配色**

1. 在系統匣的貓咪圖示按右鍵，開啟 **設定 → 介面造型**，選「柔光 Soft UI」就能直接試用。
2. 點 **資料夾**，在同一個資料夾裡複製 [soft.json](Windows/themes/soft.json)，將副本改名為 `peach.json`。執行 EXE 時使用 `Windows/themes/`，執行 Python 時使用 `Source/themes/`。
3. 用記事本開啟副本，把 `name` 改成「蜜桃」，把 `accent` 改成蜜桃色 `#FFB48C`，以 UTF-8 儲存。
4. 回到設定，按「**重載**」即可重新載入造型。接著從「**介面造型**」選擇「蜜桃」。日後修改這款造型時，請保留原檔名，儲存後再按一次「重載」即可。

只有 `name` 必填，其他欄位可以省略，程式會沿用基底的預設值。

| 欄位 | 用途 |
| --- | --- |
| `name`、`base` | 選單名稱不可重複，長度為 1–24 個可顯示字元。基底可選 `glass`（預設，圓角漸層）或 `classic`（方角純色）。 |
| `background`、`panel`、`border` | 視窗底色、卡片底色、邊框 |
| `text`、`muted`、`ink` | 主要文字、次要文字、亮色按鈕上的文字與圖示 |
| `accent`、`secondary` | 強調色與滑鼠移入時的輔助色 |
| `button`、`button_end`、`selected`、`selected_end` | 一般和選取狀態的按鈕配色，漸層終點用於玻璃基底 |
| `gradient_start`、`gradient_end` | 玻璃基底的主要按鈕漸層起點與終點 |
| `radius`、`opacity` | 玻璃圓角半徑為 0–18 的整數，面板不透明度為 0.8–1 |
| `ornament` | `none` 無裝飾、`wilds` 黃銅角飾、`circuit` 側邊線、`slash` 底線、`orbit` 星點、`oneui` 圓角、`oneui_dark` 深色圓角、`rog` 切角、`frosted` 霧面、`soft` 浮雕、`lofi` 暮色、`island` 暮窗、`blocks` 方塊 |

**重新載入後找不到造型？** 先確認檔名沒有變成 `peach.json.txt`，再檢查名稱是否重複、欄位是否拼錯、最後一行是否多了逗號。顏色請用 `#RRGGBB`，每份檔案最多 32 KiB。若 `classic.json` 遺失或格式有誤，程式會使用內建配色。

### 檔案與備份

每個狀態皆對應 `status_images/` 中的獨立圖片。新增狀態時若未選擇圖片，程式會複製目前選取狀態的圖片並建立同名的新檔案。修改狀態名稱會同步修改圖片檔名。刪除狀態會移除對應圖片。取消編輯則不變更正式檔案。

首次啟動會自動建立 `settings.json`。狀態設定和圖片都會儲存在程式所在的資料夾，因此你需要有該資料夾的寫入權限。USB 驅動程式的診斷記錄檔則儲存於 `%APPDATA%/PixelCatStatus/logs/`。

建置或分享程式前，請確認 `status_images/` 內沒有私人照片，並避免上傳個人使用的 `settings.json`。建置時會直接複製目前使用的狀態圖片。

### 使用 Python 執行

下載或複製本專案後，在「Source」資料夾開啟終端機，執行下列指令。

```powershell
python -m pip install -r requirements.txt
python app.py
```

若使用 Conda，可先建立環境。

```powershell
conda create -n catstatus python=3.11 tk -y
conda activate catstatus
python -m pip install -r requirements.txt
python app.py
```

也可在已有 `catstatus` Conda 環境的情況下執行 `run_python.bat`。

### 自行建置執行檔

在「Source」資料夾開啟終端機，啟用 Python 環境後執行下列指令。

```powershell
python -m pip install -r requirements.txt "pyinstaller>=6,<7"
python -m PyInstaller --noconfirm --clean PixelCatStatus.spec
```

若已建立 `catstatus` Conda 環境，也可以直接執行 `build_exe.bat`。

建置完成後，`Source/dist/` 內會有 `PixelCatStatusTray.exe`、`status_images/` 和 `themes/`。重新建置前，請先備份上次建置的檔案。發布前請檢查範例圖，再將執行檔、造型與圖片複製到 `Windows/`。

## English

### Overview

PixelCatStatus Tray lets you switch statuses from the Windows system tray and display a corresponding image or animation, status label, and clock on a USB secondary screen. It is designed for desks, offices, and laboratories.

### Features

- One-click status switching and USB screen synchronization.
- Nine built-in pixel-art cat illustrations.
- Image and text buttons, eleven bundled themes and support for custom themes.
- Add, delete, rename, reorder, and customize statuses and display text.
- Import PNG, JPG/JPEG, and animated GIF files, including drag-and-drop from Windows Explorer.
- Live image preview and automatic aspect-ratio-preserving scaling.
- One independent image file per status, named after the status.
- System tray controls and optional Windows startup (packaged EXE only).
- Partial screen updates to reduce USB data transfer.
- Portable settings and images stored next to the application.

### System requirements

- Windows 10 or 11.
- Turing Smart Screen 3.5-inch, 480 × 320 in landscape orientation (`USB35INCHIPSV2`). Other screen models are not verified.
- Python 3.11 and Tkinter when running from source.

The current application interface is in Traditional Chinese.

### Getting started

#### Run the packaged application

Choose **Code → Download ZIP** on GitHub and extract the archive to a writable folder. Connect the USB display and run `Windows/PixelCatStatusTray.exe`. Keep both `status_images/` and `themes/` beside the EXE. No Python installation is needed.

### Usage

Hover over the cat icon in the Windows notification area to view the current status. Right-click to open the panel. If the icon is hidden, expand the notification area.

| Task | Controls |
| --- | --- |
| Switch statuses | Click as many statuses as you like. Press Esc or click outside to dismiss the panel. |
| Preview GIFs | In **設定 → 顯示模式**, choose **圖片** for image buttons. Hover to play a GIF and click to select it. Choose **文字** for a smaller text panel. |
| Edit statuses | Open **管理狀態** to add, rename, reorder or edit labels. Drag in PNG, JPG, JPEG or GIF files, check the preview and click **儲存並套用** to save. |
| Check the display | The USB indicator is read-only when connected. If disconnected, click it for details or use **連接 USB** to reconnect. |
| Startup and exit | Under **設定 → 開機自動啟動**, select **關閉** (Off) or **開啟** (On). The check mark shows the current setting (EXE only). Select **結束程式** at the bottom right of the main panel to quit. |

**Upgrading** — Quit the app and back up `settings.json`, `status_images/` and `themes/`. Replace the EXE and bundled themes while keeping your settings, artwork and custom themes. Run one edition at a time because both share the Windows startup entry.

### Custom themes

Use **設定 → 介面造型** to change themes. The app remembers your theme and display mode.

The [eleven bundled themes](Windows/themes/) are Soft UI, Soft Neon Night (柔光 霓虹夜), Nix, Minecraft, Classic, Wilds, NVIDIA, AMD, ROG, SAMSUNG and SAMSUNG 深色 (dark). Changing themes preserves the panel size and button positions. The game and brand themes are unofficial. Themes change the desktop interface only. Your USB display keeps its own artwork and labels.

Each theme tracks seconds above the toolbar and resets every minute. Minecraft fills a green bar. Nix features a cat watching the sunset. Hover over the purple face to see the current status. Soft UI uses raised buttons that depress and spring back. SAMSUNG 深色 uses charcoal cards and a light blue selection color. It works independently of Windows transparency settings.

**Create a theme from Soft UI**

1. Right-click the tray icon and open **設定 → 介面造型**. Select **柔光 Soft UI** to try the bundled theme.
2. Click **資料夾** to open the active folder (`Windows/themes/` for the EXE or `Source/themes/` for Python). Copy [soft.json](Windows/themes/soft.json) to `peach.json` in that folder.
3. Edit the copy in a text editor. Change `name` to `Peach` and `accent` to `#FFB48C`. Save as UTF-8.
4. Click **重載** (Reload), then select **Peach**. Reload again after any edits. Keep the filename stable so the app remembers your selection.

Only `name` is required. Omitted fields inherit defaults from the chosen base.

| Field | What it changes |
| --- | --- |
| `name`, `base` | Unique display name of 1–24 printable characters. Use `glass` (default) for gradients or `classic` for flat, square buttons. |
| `background`, `panel`, `border` | Window, card and outline colors |
| `text`, `muted`, `ink` | Main, secondary and high-contrast text on bright controls |
| `accent`, `secondary` | Highlights and hover accents |
| `button`, `button_end`, `selected`, `selected_end` | Normal and selected button colors. Gradient endpoints apply to Glass. |
| `gradient_start`, `gradient_end` | Primary button gradient in Glass |
| `radius`, `opacity` | Glass corner radius from 0 to 18 (integer) and panel opacity from 0.8 to 1 |
| `ornament` | `none`, `wilds` (brass), `circuit`, `slash`, `orbit`, `oneui`, `oneui_dark`, `rog`, `frosted`, `soft`, `lofi`, `island` or `blocks` |

**Theme missing?** Check for a hidden `.txt` extension, duplicate names, unknown keys or a trailing comma. Use `#RRGGBB` colors and keep each file at or below 32 KiB. The app falls back to built-in defaults if `classic.json` is missing or invalid.

### Files and backups

Each status has its own image in `status_images/`. Adding a status without choosing a new image copies the selected status's image into a separate file. Renaming a status renames its image; deleting a status removes its associated image. Canceling edits leaves the saved images unchanged.

`settings.json` is created on first launch. Status settings and images are stored beside the executable or source application. The application directory must be writable. USB driver diagnostic logs are stored under `%APPDATA%/PixelCatStatus/logs/` on Windows.

When sharing the application, remove personal settings and ensure that `status_images/` contains only images you intend to publish. The build process copies the current images into the packaged application.

### Run from source

Use Python 3.11 with Tkinter. Download or clone this repository. Open a terminal in the `Source/` folder and run the following commands.

```powershell
python -m pip install -r requirements.txt
python app.py
```

Alternatively, if you use Conda, create the environment once:

```powershell
conda create -n catstatus python=3.11 tk -y
conda activate catstatus
python -m pip install -r requirements.txt
python app.py
```

The included `run_python.bat` uses the `catstatus` Conda environment.

### Build a Windows executable

In the `Source/` folder, activate your Python environment and run the following commands.

```powershell
python -m pip install -r requirements.txt "pyinstaller>=6,<7"
python -m PyInstaller --noconfirm --clean PixelCatStatus.spec
```

Alternatively, run `build_exe.bat` with the `catstatus` Conda environment available.

The build creates `Source/dist/PixelCatStatusTray.exe`, `status_images/` and `themes/`. Back up previous builds and check the sample images before copying the output into `Windows/`.

### 迴歸測試 · Regression tests

在 Windows 的 `Source/` 目錄執行 `python -B test_tray.py`。測試使用暫存資料，會開啟視窗，檢查造型尺寸、連續切換、編輯、圖片及 GIF 預覽。USB 硬體需另行實測。

Run `python -B test_tray.py` from `Source/` in a Windows desktop session. The suite opens windows using temporary data and checks layout, selection, editing and previews. Verify physical USB output separately.

<a id="themes"></a>

## 造型預覽 · Themes

[設定 · Settings](.github/samsung-dark.png) · [管理狀態 · Status editor](.github/python/editor.png) · [造型檔 · Theme files](Windows/themes/)

| 造型 · Theme | 圖片模式 · Images | 文字模式 · Text |
| --- | :---: | :---: |
| 柔光 Soft UI | [圖片](.github/soft.png) | [文字](.github/python/soft-text.png) |
| 柔光 霓虹夜 · Neon Night | [圖片](.github/python/soft-indigo.png) | [文字](.github/python/soft-indigo-text.png) |
| 暮窗 Nix | [圖片](.github/python/island.png) | [文字](.github/python/island-text.png) |
| 麥塊 Minecraft | [圖片](.github/python/minecraft.png) | [文字](.github/python/minecraft-text.png) |
| 經典 Classic | [圖片](.github/python/classic.png) | [文字](.github/python/classic-text.png) |
| 魔物獵人 荒野 · Wilds | [圖片](.github/python/wilds.png) | [文字](.github/python/wilds-text.png) |
| NVIDIA | [圖片](.github/python/nvidia.png) | [文字](.github/python/nvidia-text.png) |
| AMD | [圖片](.github/python/amd.png) | [文字](.github/python/amd-text.png) |
| ROG | [圖片](.github/python/rog.png) | [文字](.github/python/rog-text.png) |
| SAMSUNG | [圖片](.github/python/samsung.png) | [文字](.github/python/samsung-text.png) |
| SAMSUNG 深色 · Dark | [圖片](.github/python/samsung-dark.png) | [文字](.github/python/samsung-dark-text.png) |

## Project Structure / 專案結構

```text
PixelCatStatusTray/
├── Rust/
│   ├── Windows/                # PixelCatRust.exe and status_images/
│   ├── Source/                 # Rust source / Rust 原始碼
│   ├── previews/
│   └── README.md
├── Windows/
│   ├── PixelCatStatusTray.exe
│   ├── themes/
│   └── status_images/
├── Source/
│   ├── app.py                  # Main application / 主程式
│   ├── test_tray.py            # Windows regression suite / 迴歸測試
│   ├── themes.py               # JSON theme loader / 造型讀取
│   ├── themes/
│   ├── marks/                  # Theme logos / 造型圖示
│   ├── materials.py            # Relief and skyline rendering / 浮雕及夜景繪製
│   ├── ui.py                   # Shared UI components / 共用介面元件
│   ├── popup.py                # Popup placement / 彈出面板定位
│   ├── config_store.py         # Settings and image management / 設定與圖片管理
│   ├── status_manager.py       # Status editor / 狀態編輯介面
│   ├── image_processor.py      # Image and GIF processing / 圖片與動畫處理
│   ├── dirty_rects.py          # Partial screen updates / 局部更新
│   ├── win_utils.py            # Windows integration / Windows 系統功能
│   ├── library/                # USB display driver / USB 螢幕驅動程式
│   ├── status_images/          # Status images / 狀態圖片
│   ├── PixelCatStatus.ico
│   ├── PixelCatStatus.spec
│   ├── requirements.txt
│   ├── run_python.bat
│   └── build_exe.bat
├── .gitignore
├── LICENSE
└── README.md
```

## License / 授權

PixelCatStatus is licensed under the GNU General Public License v3.0 or later (GPL-3.0-or-later). See [LICENSE](LICENSE) for the full license text.

PixelCatStatus 採用 GNU General Public License v3.0 或更新版本（GPL-3.0-or-later）授權，完整條款請參閱 [LICENSE](LICENSE)。

## Acknowledgments / 致謝

NVIDIA, AMD, Samsung and Republic of Gamers icons are from [Simple Icons v14](https://cdn.jsdelivr.net/npm/simple-icons@v14/icons/). All trademarks belong to their respective owners. The themes are unofficial.

品牌圖示取自 [Simple Icons](https://simpleicons.org/)，商標均屬各品牌所有。

This project incorporates USB display communication code from [turing-smart-screen-python](https://github.com/mathoudebine/turing-smart-screen-python/) by Matthieu Houdebine (mathoudebine), licensed under GPL-3.0-or-later. Original copyright and license notices are retained in `Source/library/`; see [library/LICENSE](Source/library/LICENSE).

本專案使用 Matthieu Houdebine（mathoudebine）開發的 [turing-smart-screen-python](https://github.com/mathoudebine/turing-smart-screen-python/) USB 螢幕通訊程式碼，其授權為 GPL-3.0-or-later。原始著作權及授權聲明保留於 `Source/library/`，請參閱 [library/LICENSE](Source/library/LICENSE)。

## Feedback / 問題回報

Bug reports and feature suggestions are welcome through [GitHub Issues](https://github.com/s930170280227-lab/PixelCatStatusTray/issues). Please include your Windows version, USB screen model, and steps to reproduce the problem.

歡迎透過 [GitHub Issues](https://github.com/s930170280227-lab/PixelCatStatusTray/issues) 回報問題或提出功能建議，並附上 Windows 版本、副螢幕型號及問題重現步驟。

## Support / 支持開發

If PixelCatStatusTray makes your day a little easier, you can [buy me a coffee on Ko-fi](https://ko-fi.com/cyu194). Thanks for helping me keep the project going!

如果 PixelCatStatusTray 讓你的日常更方便，歡迎到 [Ko-fi 請我喝杯咖啡](https://ko-fi.com/cyu194)。謝謝你支持我繼續維護這個專案！

[![Buy me a coffee on Ko-fi / 請我喝杯咖啡](https://img.shields.io/badge/Ko--fi-Buy_me_a_coffee-FF5E5B?logo=kofi&logoColor=white)](https://ko-fi.com/cyu194)
