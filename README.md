# PixelCatStatus Tray

A lightweight, portable Windows desktop application for displaying your personal status on a 3.5-inch USB secondary screen.

輕量化、可攜式 Windows 桌面狀態管理工具，透過 3.5 吋 USB 副螢幕顯示目前的工作與生活狀態。

> Want the controls visible at startup? [PixelCatStatus](https://github.com/s930170280227-lab/PixelCatStatus) opens a desktop window with all your status buttons.
>
> 想一啟動就看到狀態按鈕？試試 [PixelCatStatus 視窗版](https://github.com/s930170280227-lab/PixelCatStatus)，開啟程式就能直接在桌面視窗切換狀態。

![License](https://img.shields.io/badge/license-GPL--3.0--or--later-blue)
![Platform](https://img.shields.io/badge/platform-Windows-0078D4)
![Python](https://img.shields.io/badge/Python-3.11-3776AB)

[English](#english) | [繁體中文](#繁體中文) | [Custom themes](#custom-themes) | [自訂造型](#自訂造型)

## English

### Overview

PixelCatStatus Tray lets you switch between personal statuses and display a corresponding image or animation, status label, and clock on a USB secondary screen. It is designed for desks, offices, and laboratories.

### Features

- One-click status switching and USB screen synchronization.
- Nine built-in pixel-art cat illustrations.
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

Hover over the cat in the notification area to check your status. Right-click to open a compact panel at the pointer. The panel stays open as you switch statuses. Press Esc or click outside to dismiss it. **管理狀態** opens a separate editor. Choose **結束程式** to quit.

Exit any other PixelCatStatus edition before starting this one. Each folder has its own settings and images. Tray and window editions share one startup entry.

Open **設定** to choose a theme and image or text buttons. Both choices are saved automatically. In image mode, each button shows its image. Hover over a GIF to play it, then click to switch status.

#### Custom themes

The [seven bundled themes](Windows/themes/) are Glass, Classic, Sakura, Wilds, NVIDIA, AMD and SAMSUNG. The game and brand themes are unofficial. Themes change the desktop interface only. Your USB display keeps its own artwork and labels.

**Try the Ocean example**

1. Right-click the cat in the system tray. Select **設定 → 資料夾** to open the active theme folder. The EXE uses `Windows/themes/`. Running Python uses `Source/themes/`.
2. Open [ocean.json](docs/ocean.json) and click **Download raw file**, or paste the JSON below into a new file. Save it as `ocean.json` in that folder using UTF-8.
3. Click **重載** (Reload), then select **海洋 Ocean** from **介面造型** (Theme). Your selection is saved automatically.

<img src="docs/ocean.png" width="340" alt="Ocean theme with image buttons and theme controls">

```json
{
  "name": "海洋 Ocean",
  "base": "glass",
  "background": "#091D2D",
  "panel": "#112F44",
  "accent": "#68F0D5",
  "secondary": "#74CDFF",
  "button": "#17445A",
  "button_end": "#103044",
  "selected": "#12605F",
  "gradient_end": "#67BBFF",
  "radius": 14,
  "opacity": 0.98,
  "ornament": "orbit"
}
```

**Make it yours** — Copy the file to `lagoon.json`, change `name` to `Lagoon` and try `#FFCE78` for `accent`. Save and reload after each edit. The filename identifies your theme, so keep it stable. Only `name` is required. Omitted fields inherit defaults from the chosen base.

| Field | What it changes |
| --- | --- |
| `name`, `base` | Unique display name of 1–24 printable characters. Use `glass` (default) for gradients or `classic` for flat, square buttons. |
| `background`, `panel`, `border` | Window, card and outline colors |
| `text`, `muted`, `ink` | Main, secondary and high-contrast text on bright controls |
| `accent`, `secondary` | Highlights and hover accents |
| `button`, `button_end`, `selected`, `selected_end` | Normal and selected button colors. Gradient endpoints apply to Glass. |
| `gradient_start`, `gradient_end` | Primary button gradient in Glass |
| `radius`, `opacity` | Glass corner radius from 0 to 18 (integer) and panel opacity from 0.8 to 1 |
| `ornament` | `none`, `wilds` (brass), `circuit`, `slash` or `orbit` |

**Theme missing?** Check for a hidden `.txt` extension, duplicate names, unknown keys or a trailing comma. Use `#RRGGBB` colors and keep each file at or below 32 KiB. The app falls back to built-in defaults if `glass.json` or `classic.json` is missing or invalid.

#### Run from source

Download or clone this repository. Open a terminal in the `Source/` folder and run the following commands.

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

#### Build a Windows executable

In the `Source/` folder, activate your Python environment and run the following commands.

```powershell
python -m pip install -r requirements.txt "pyinstaller>=6,<7"
python -m PyInstaller --noconfirm --clean PixelCatStatus.spec
```

Alternatively, run `build_exe.bat` with the `catstatus` Conda environment available.

The build creates `Source/dist/PixelCatStatusTray.exe`, `status_images/` and `themes/`. Back up previous builds and check the sample images before copying the output into `Windows/`.

### Usage

1. Connect the compatible USB display and launch the application.
2. Right-click the tray icon and choose a status. The corresponding image and status text are displayed on the USB screen when connected.
3. Open **管理狀態** (Manage Statuses) to add, delete, rename, reorder, or edit statuses and images.
4. Click **儲存並套用** (Save and Apply) to commit your changes.
5. Use the bottom row to toggle startup or exit.

Each status has its own image in `status_images/`. Adding a status without choosing a new image copies the selected status's image into a separate file. Renaming a status renames its image; deleting a status removes its associated image. Canceling edits leaves the saved images unchanged.

### Data storage

`settings.json` is created on first launch. Status settings and images are stored beside the executable or source application. The application directory must be writable. USB driver diagnostic logs are stored under `%APPDATA%/PixelCatStatus/logs/` on Windows.

When sharing the application, remove personal settings and ensure that `status_images/` contains only images you intend to publish. The build process copies the current images into the packaged application.

## 繁體中文

### 專案介紹

PixelCatStatus Tray 是一款輕量化桌面狀態管理工具，適用於個人工作桌、辦公室及實驗室。使用者可快速切換目前的狀態，並將對應圖片、動畫、狀態文字及即時時鐘同步顯示於 USB 副螢幕。

### 主要功能

- 一鍵切換狀態，並即時同步至 USB 副螢幕。
- 內建九張像素風貓咪狀態圖片。
- 支援新增、刪除、重新命名及排序狀態，自訂顯示文字。
- 支援 PNG、JPG/JPEG 及動態 GIF，可直接由 Windows 檔案總管拖曳匯入。
- 即時圖片預覽及自動等比例縮放。
- 每個狀態綁定一張獨立圖片，並以狀態名稱命名。
- 系統匣快捷操作及選擇性開機自動啟動（限打包後的 EXE）。
- 局部畫面更新，降低 USB 資料傳輸量。
- 可攜式設計，設定及圖片皆儲存於程式所在目錄。

### 系統需求

- Windows 10 或 Windows 11。
- Turing Smart Screen 3.5 吋 USB 副螢幕，橫向解析度 480 × 320（`USB35INCHIPSV2`）。其他螢幕型號尚未驗證。
- 從原始碼執行時，需 Python 3.11 及 Tkinter。

### 安裝與執行

#### 使用執行檔

在 GitHub 點 **Code → Download ZIP**，解壓縮到可寫入的資料夾，接上 USB 副螢幕，執行 `Windows/PixelCatStatusTray.exe`。請保留旁邊的 `status_images/` 和 `themes/` 資料夾，無須安裝 Python。

滑鼠移到右下角的貓咪圖示可查看目前狀態。按右鍵會在游標旁彈出面板，切換狀態後面板會保持開啟，可連續操作。按 Esc 或點面板外即可收起。按「管理狀態」會開啟獨立編輯視窗。要退出請按「結束程式」。

使用前請先結束其他 PixelCatStatus 版本。各版本分開儲存圖片和設定，兩版共用一個開機啟動項目。

點右上角「設定」，可選玻璃、經典、櫻花、魔物獵人 荒野、NVIDIA、AMD 或 SAMSUNG 造型，再選「圖片」或「文字」。選擇後立即套用並自動儲存。選「圖片」會在按鈕內顯示圖片。滑鼠移到 GIF 按鈕上就會播放動畫，按一下才切換狀態。

#### 自訂造型

[七款隨附造型](Windows/themes/) 都可以編輯。品牌與遊戲風格造型為非官方設計。造型只改變電腦上的操作介面，不影響 USB 副螢幕顯示的圖片和文字。

**先試試「海洋 Ocean」**

1. 在右下角的貓咪圖示按右鍵，點 **設定 → 資料夾**，就能開啟目前版本使用的造型資料夾。執行 EXE 時是 `Windows/themes/`，執行 Python 時是 `Source/themes/`。
2. 開啟 [ocean.json](docs/ocean.json)，按 **Download raw file** 下載到這個資料夾。也可以把下方內容貼到記事本，另存成 `ocean.json`，檔案類型選「所有檔案」，編碼選 UTF-8。
3. 回到設定按 **重載**，再從 **介面造型** 選擇 **海洋 Ocean**。程式會記住你的選擇。

<img src="docs/ocean.png" width="340" alt="海洋造型套用後的圖片按鈕與造型下拉選單">

```json
{
  "name": "海洋 Ocean",
  "base": "glass",
  "background": "#091D2D",
  "panel": "#112F44",
  "accent": "#68F0D5",
  "secondary": "#74CDFF",
  "button": "#17445A",
  "button_end": "#103044",
  "selected": "#12605F",
  "gradient_end": "#67BBFF",
  "radius": 14,
  "opacity": 0.98,
  "ornament": "orbit"
}
```

**改成自己的配色**

複製一份 `ocean.json`，把檔名改成 `lagoon.json`，再把 `name` 改成「潟湖」，把 `accent` 改成暖黃色 `#FFCE78`。儲存後按「重載」，就能在選單中比較兩款造型。之後修改同一款造型時請保留檔名，程式靠它記住你的選擇。

只有 `name` 必填，其他欄位可以省略，程式會沿用基底的預設值。

| 欄位 | 用途 |
| --- | --- |
| `name`、`base` | 選單名稱需唯一，長度為 1–24 個可顯示字元。基底可選 `glass`（預設，圓角漸層）或 `classic`（方角純色）。 |
| `background`、`panel`、`border` | 視窗底色、卡片底色、邊框 |
| `text`、`muted`、`ink` | 主要文字、次要文字、亮色按鈕上的文字與圖示 |
| `accent`、`secondary` | 強調色與滑鼠移入時的輔助色 |
| `button`、`button_end`、`selected`、`selected_end` | 一般和選取狀態的按鈕配色，漸層終點用於玻璃基底 |
| `gradient_start`、`gradient_end` | 玻璃基底的主要按鈕漸層起點與終點 |
| `radius`、`opacity` | 玻璃圓角半徑為 0–18 的整數，面板不透明度為 0.8–1 |
| `ornament` | `none` 無裝飾、`wilds` 黃銅角飾、`circuit` 電路、`slash` 斜切、`orbit` 星點 |

**重載後找不到造型？** 先確認檔名沒有變成 `ocean.json.txt`，再檢查名稱是否重複、欄位是否拼錯、最後一行是否多了逗號。顏色請用 `#RRGGBB`，每份檔案最多 32 KiB。若 `glass.json` 或 `classic.json` 遺失或格式有誤，程式會使用內建配色。

#### 使用 Python 執行

下載或複製本專案後，在「Source」資料夾開啟終端機，執行下列指令。

```powershell
python -m pip install -r requirements.txt
python app.py
```

若使用 Conda，可先建立環境：

```powershell
conda create -n catstatus python=3.11 tk -y
conda activate catstatus
python -m pip install -r requirements.txt
python app.py
```

也可在已有 `catstatus` Conda 環境的情況下執行 `run_python.bat`。

#### 自行打包 EXE

在「Source」資料夾開啟終端機，啟用 Python 環境後執行下列指令。

```powershell
python -m pip install -r requirements.txt "pyinstaller>=6,<7"
python -m PyInstaller --noconfirm --clean PixelCatStatus.spec
```

若已建立 `catstatus` Conda 環境，也可以直接執行 `build_exe.bat`。

打包後，`Source/dist/` 內會有 `PixelCatStatusTray.exe`、`status_images/` 和 `themes/`。請先備份舊的輸出，發布前檢查範例圖，再將執行檔與圖片複製到 `Windows/`。

### 使用方式

1. 連接 USB 副螢幕並開啟程式。
2. 右鍵點選系統匣圖示，在面板選擇狀態，連線成功後即可同步顯示於副螢幕。
3. 點選「管理狀態」，新增、刪除、重新命名、排序或更換圖片。
4. 點選「儲存並套用」，使變更正式生效。
5. 面板下方可切換開機自動啟動或結束程式。

每個狀態皆對應 `status_images/` 中的獨立圖片。新增狀態時若未選擇圖片，程式會複製目前選取狀態的圖片並建立同名的新檔案。修改狀態名稱會同步修改圖片檔名；刪除狀態會移除對應圖片；取消編輯則不變更正式檔案。

### 資料儲存

首次啟動會自動建立 `settings.json`。狀態設定及圖片皆保存在程式同層，因此程式所在目錄須具有寫入權限。USB 驅動的診斷日誌則儲存於 `%APPDATA%/PixelCatStatus/logs/`。

打包或分享前，請確認 `status_images/` 內沒有私人照片，並避免上傳個人使用的 `settings.json`。打包會直接複製當前的狀態圖片。

## Project Structure / 專案結構

```text
PixelCatStatusTray/
├── docs/                   # Ocean theme example / 海洋造型範例
├── Windows/
│   ├── PixelCatStatusTray.exe
│   ├── themes/
│   └── status_images/
├── Source/
│   ├── app.py                  # Main application / 主程式
│   ├── test_tray.py           # Windows regression suite / 回歸測試
│   ├── themes.py               # JSON theme loader / 造型讀取
│   ├── themes/
│   ├── ui.py                # Shared UI components / 共用介面元件
│   ├── popup.py                # Popup placement / 彈出面板定位
│   ├── config_store.py         # Settings and image management / 設定與圖片管理
│   ├── status_manager.py       # Status editor / 狀態編輯介面
│   ├── image_processor.py      # Image and GIF processing / 圖片與動畫處理
│   ├── dirty_rects.py          # Partial screen updates / 局部更新
│   ├── win_utils.py            # Windows integration / Windows 系統功能
│   ├── library/                # USB display driver / USB 螢幕驅動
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

This project incorporates USB display communication code from [turing-smart-screen-python](https://github.com/mathoudebine/turing-smart-screen-python/) by Matthieu Houdebine (mathoudebine), licensed under GPL-3.0-or-later. Original copyright and license notices are retained in `Source/library/`; see [library/LICENSE](Source/library/LICENSE).

本專案使用 Matthieu Houdebine（mathoudebine）開發的 [turing-smart-screen-python](https://github.com/mathoudebine/turing-smart-screen-python/) USB 螢幕通訊程式碼，其授權為 GPL-3.0-or-later。原始著作權及授權聲明保留於 `Source/library/`，請參閱 [library/LICENSE](Source/library/LICENSE)。

## Feedback / 問題回報

Bug reports and feature suggestions are welcome through GitHub Issues. Please include your Windows version, USB screen model, and steps to reproduce the problem.

歡迎透過 GitHub Issues 回報問題或提出功能建議，並附上 Windows 版本、副螢幕型號及問題重現步驟。

## Support / 支持開發

If PixelCatStatusTray makes your day a little easier, you can [buy me a coffee on Ko-fi](https://ko-fi.com/cyu194). Thanks for helping me keep the project going!

如果 PixelCatStatusTray 讓你的日常更方便，歡迎到 [Ko-fi 請我喝杯咖啡](https://ko-fi.com/cyu194)。謝謝你支持我繼續維護這個專案！

[![Buy me a coffee on Ko-fi / 請我喝杯咖啡](https://img.shields.io/badge/Ko--fi-Buy_me_a_coffee-FF5E5B?logo=kofi&logoColor=white)](https://ko-fi.com/cyu194)
