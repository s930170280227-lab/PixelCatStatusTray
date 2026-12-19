# PixelCatStatus Tray

離開座位前，在 Windows 右下角的貓咪圖示按右鍵，選一下「有事外出」。有人來找你，看桌上的 USB 小螢幕就知道你出門了。

內建的狀態有點實驗室風，連「在質譜室」跟「在老師辦公室」都有。用不到的話，點「管理狀態」改成「去吃飯了」也行。貓咪的圖也可以換成自家貓的照片或 GIF。

PixelCatStatus Tray turns a small USB screen into a sign for your desk. Right-click the cat in the Windows tray to let people know where you’ve gone. You can write your own messages and use photos or GIFs of your own cat.

**[下載 ZIP · Download](https://github.com/s930170280227-lab/PixelCatStatusTray/archive/refs/heads/main.zip)** · [繁體中文](#繁體中文) · [English](#english) · [自訂造型](#自訂造型) · [Custom themes](#custom-themes) · [Source](Source/) · [Ko-fi](https://ko-fi.com/cyu194)

| 玻璃 · Image buttons | SAMSUNG 深色 · Text buttons & settings |
| :---: | :---: |
| ![玻璃造型的九個圖片按鈕](.github/glass.png) | ![三星深色造型的文字按鈕與設定](.github/samsung-dark.png) |

這版平常只會在工作列右下角留一隻貓。想把按鈕放在桌面上，可以用 [PixelCatStatus 視窗版](https://github.com/s930170280227-lab/PixelCatStatus)。

If you’d like to keep the buttons on your desktop, use the [window edition](https://github.com/s930170280227-lab/PixelCatStatus).

## 繁體中文

### 快速開始

Windows 10、11 都可以用。小螢幕目前只測過 3.5 吋的 Turing Smart Screen（橫放 480 × 320，型號 `USB35INCHIPSV2`）。

1. 下載 ZIP 並解壓縮。只想直接用的話，留下整個 [Windows](Windows/) 資料夾就好，不用裝 Python。
2. 接上小螢幕，點兩下 `PixelCatStatusTray.exe`。圖片和造型都放在旁邊的 `status_images/` 和 `themes/`，搬到別處時記得一起帶走。
3. 開啟後桌面不會跳出視窗。到工作列右下角找貓咪，沒看到就點一下小箭頭。滑鼠移上去可以看現在的狀態，按右鍵就能換。

| 想做什麼 | 操作方式 |
| --- | --- |
| 連續切換狀態 | 點選狀態後面板會保持開啟。按 Esc 或點面板外即可收起。 |
| 預覽動畫 | 在「設定 → 顯示模式」選「圖片」，滑鼠移到 GIF 上即可播放，點一下才切換。選「文字」可縮小面板。 |
| 自訂狀態 | 開啟「管理狀態」，新增、改名、排序或修改顯示文字。可拖入 PNG、JPG、JPEG、GIF，確認預覽後按「儲存並套用」。 |
| 檢查連線 | 點上方 USB 連線狀態查看詳細資訊，或按「連接 USB」重試。 |
| 開機啟動或離開 | 在「設定」切換開機自動啟動（限 EXE），或按「結束程式」。 |

**更新舊版**　先結束程式，備份 `settings.json`、`status_images/` 和 `themes/`。換上新版 EXE 和隨附造型，保留自己的設定、圖片和自訂造型。兩個版本共用同一個開機啟動項目，請一次只執行一版。

### 自訂造型

到「設定 → 介面造型」挑一個喜歡的就好，程式會記住你選的造型和顯示模式。換造型時按鈕不會跑位，面板大小也一樣。桌上小螢幕的圖和文字不會跟著換。

[內建的九款造型](Windows/themes/) 都可以自己改。玻璃、經典、櫻花、海洋之外，還有魔物獵人 荒野、NVIDIA、AMD、SAMSUNG 和 SAMSUNG 深色。遊戲和品牌造型都是非官方的。

**用海洋造型做出自己的配色**

1. 在系統匣的貓咪圖示按右鍵，開啟 **設定 → 介面造型**，選「海洋 Ocean」就能直接試用。
2. 點 **資料夾**，在同一個資料夾裡複製 [ocean.json](Windows/themes/ocean.json)，將副本改名為 `lagoon.json`。執行 EXE 時使用 `Windows/themes/`，執行 Python 時使用 `Source/themes/`。
3. 用記事本開啟副本，把 `name` 改成「潟湖」，把 `accent` 改成暖黃色 `#FFCE78`，以 UTF-8 儲存。
4. 回到設定按 **重載**，從 **介面造型** 選「潟湖」。之後修改同一款造型時，保留檔名，儲存後再按「重載」即可。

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
| `ornament` | `none` 無裝飾、`wilds` 黃銅角飾、`circuit` 側邊線、`slash` 底線、`orbit` 星點、`oneui` 圓角 |

**重載後找不到造型？** 先確認檔名沒有變成 `lagoon.json.txt`，再檢查名稱是否重複、欄位是否拼錯、最後一行是否多了逗號。顏色請用 `#RRGGBB`，每份檔案最多 32 KiB。若 `glass.json` 或 `classic.json` 遺失或格式有誤，程式會使用內建配色。

### 檔案與備份

第一次開啟程式時，會在同一個資料夾建立 `settings.json`，所以請放在你能存檔的地方。要換電腦的話，直接把整個資料夾搬過去就好。

每個狀態在 `status_images/` 裡都有自己的圖。新增狀態時沒挑圖，程式會複製一份目前選到的圖。改名或刪除狀態時，對應的圖檔也會一起改名或刪除。按「取消」就不會動到原本的檔案。

打包時也會複製 `status_images/` 裡的圖片。分享給別人之前，記得檢查有沒有私人照片，再把分享用的那份 `settings.json` 拿掉。

USB 連線有問題時，可以到 `%APPDATA%/PixelCatStatus/logs/` 看紀錄。

### 使用 Python 執行

使用含 Tkinter 的 Python 3.11。下載或複製本專案後，在「Source」資料夾開啟終端機，執行下列指令。

```powershell
python -m pip install -r requirements.txt
python app.py
```

用 Conda 的話，第一次先建好環境。

```powershell
conda create -n catstatus python=3.11 tk -y
conda activate catstatus
python -m pip install -r requirements.txt
python app.py
```

之後直接點兩下 `run_python.bat` 就能開啟。

### 自行打包 EXE

在「Source」資料夾開啟終端機，啟用 Python 環境後執行下列指令。

```powershell
python -m pip install -r requirements.txt "pyinstaller>=6,<7"
python -m PyInstaller --noconfirm --clean PixelCatStatus.spec
```

若已建立 `catstatus` Conda 環境，也可以直接執行 `build_exe.bat`。

打包後，`Source/dist/` 內會有 `PixelCatStatusTray.exe`、`status_images/` 和 `themes/`。請先備份舊的輸出，發布前檢查範例圖，再將執行檔、造型與圖片複製到 `Windows/`。

## English

### Quick start

The interface is in Traditional Chinese. Use Windows 10 or 11 and a 3.5-inch Turing Smart Screen in landscape orientation (480 × 320, `USB35INCHIPSV2`). Other models are unverified.

1. Extract the ZIP. For everyday use, keep the entire [Windows](Windows/) folder. No Python installation is needed.
2. Connect the display and run `Windows/PixelCatStatusTray.exe`. Keep `status_images/` and `themes/` beside the EXE.
3. Find the cat in the notification area, including hidden icons. Hover to check your status or right-click to open the panel.

| Task | Controls |
| --- | --- |
| Switch statuses | Click as many statuses as you like. Press Esc or click outside to dismiss the panel. |
| Preview GIFs | In **設定 → 顯示模式**, choose **圖片** for image buttons. Hover to play a GIF and click to select it. Choose **文字** for a smaller text panel. |
| Edit statuses | Open **管理狀態** to add, rename, reorder or edit labels. Drag in PNG, JPG, JPEG or GIF files, check the preview and click **儲存並套用** to save. |
| Check the display | Click the USB indicator for details or **連接 USB** to reconnect. |
| Startup and exit | Open **設定** to toggle **開機自動啟動** (EXE only) or quit with **結束程式**. |

**Upgrading** — Quit the app and back up `settings.json`, `status_images/` and `themes/`. Replace the EXE and bundled themes while keeping your settings, artwork and custom themes. Run one edition at a time because both share the Windows startup entry.

### Custom themes

Use **設定 → 介面造型** to change themes. The app remembers your theme and display mode.

The [nine bundled themes](Windows/themes/) are Glass, Classic, Sakura, Ocean, Wilds, NVIDIA, AMD, SAMSUNG and SAMSUNG 深色 (dark). Changing themes preserves the panel size and button positions. The game and brand themes are unofficial. Themes change the desktop interface only. Your USB display keeps its own artwork and labels.

**Create a theme from Ocean**

1. Right-click the tray icon and open **設定 → 介面造型**. Select **海洋 Ocean** to try the bundled theme.
2. Click **資料夾** to open the active folder (`Windows/themes/` for the EXE or `Source/themes/` for Python). Copy [ocean.json](Windows/themes/ocean.json) to `lagoon.json` in that folder.
3. Edit the copy in a text editor. Change `name` to `Lagoon` and `accent` to `#FFCE78`. Save as UTF-8.
4. Click **重載** (Reload), then select **Lagoon**. Reload again after any edits. Keep the filename stable so the app remembers your selection.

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
| `ornament` | `none`, `wilds` (brass), `circuit`, `slash`, `orbit` or `oneui` |

**Theme missing?** Check for a hidden `.txt` extension, duplicate names, unknown keys or a trailing comma. Use `#RRGGBB` colors and keep each file at or below 32 KiB. The app falls back to built-in defaults if `glass.json` or `classic.json` is missing or invalid.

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

### 回歸測試 · Regression tests

在 Windows 的 `Source/` 目錄執行 `python -B test_tray.py`。測試使用暫存資料，會開啟視窗，檢查造型尺寸、連續切換、編輯、圖片及 GIF 預覽。USB 硬體需另行實測。

Run `python -B test_tray.py` from `Source/` in a Windows desktop session. The suite opens windows using temporary data and checks layout, selection, editing and previews. Verify physical USB output separately.

## Project Structure / 專案結構

```text
PixelCatStatusTray/
├── Windows/
│   ├── PixelCatStatusTray.exe
│   ├── themes/
│   └── status_images/
├── Source/
│   ├── app.py                  # Main application / 主程式
│   ├── test_tray.py            # Windows regression suite / 回歸測試
│   ├── themes.py               # JSON theme loader / 造型讀取
│   ├── themes/
│   ├── ui.py                   # Shared UI components / 共用介面元件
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

Bug reports and feature suggestions are welcome through [GitHub Issues](https://github.com/s930170280227-lab/PixelCatStatusTray/issues). Please include your Windows version, USB screen model, and steps to reproduce the problem.

歡迎透過 [GitHub Issues](https://github.com/s930170280227-lab/PixelCatStatusTray/issues) 回報問題或提出功能建議，並附上 Windows 版本、副螢幕型號及問題重現步驟。

## Support / 支持開發

喜歡這隻貓的話，可以到 [Ko-fi 請我喝杯咖啡](https://ko-fi.com/cyu194)。謝謝！

If you like the cat, you can [buy me a coffee on Ko-fi](https://ko-fi.com/cyu194). Thanks!

[![Buy me a coffee on Ko-fi / 請我喝杯咖啡](https://img.shields.io/badge/Ko--fi-Buy_me_a_coffee-FF5E5B?logo=kofi&logoColor=white)](https://ko-fi.com/cyu194)
