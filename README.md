# RolsTracker 🎯

![C++](https://img.shields.io/badge/C++-20-blue.svg)
![Rust](https://img.shields.io/badge/Rust-1.80+-orange.svg)
![License](https://img.shields.io/badge/License-MIT-green.svg)
![Version](https://img.shields.io/github/v/release/Rolsikkk/RolsTracker)
![Platform](https://img.shields.io/badge/Platform-Windows-0078D6.svg)

[🇺🇸 English](#english) | [🇷🇺 Русский](#русский)

---

<a name="english"></a>
## 🇺🇸 English

A lightning-fast, portable, dual-engine terminal-based **Valorant stats tracker and lobby companion** featuring parallel implementations in **C++20** ([FTXUI](https://github.com/ArthurSonzogni/FTXUI)) and **Rust** ([Ratatui](https://github.com/ratatui/ratatui)). It automatically connects to the live Riot Client, detects parties across the last 20 games, displays detailed player stats directly from Tracker.gg, shows the selected map, detects weapon skins and booster status, and provides an instant one-click agent auto-picker!

### ⚠️ Dual-Stack Policy & Maintenance Rule
> [!IMPORTANT]
> **MANDATORY DUAL-UPDATE RULE**: Whenever updates, new features, bugfixes, or API adjustments are introduced to RolsTracker, they **MUST** be implemented and maintained in **BOTH** engines (**C++20** and **Rust**). Neither version may fall behind in capabilities or parity.

### ✨ Key Features
- 🚀 **Dual-Engine Interactive Launcher**: On startup, users can instantly choose between running the C++ Engine or the Rust Engine.
- 👥 **Background Party & Stack Detection (Recent 20 Games)**: Scans match histories of all players in the lobby in the background to detect Duos, Trios, 4-stacks, and 5-stacks for both allies and enemies with color-coded badges (`#1 ДУО`, `#2 ТРИО`).
- ⚡ **Booster Detection via Weapon Skins**: Automatically inspects equipped player weapon loadouts. If a player has $\le 2$ custom skins across their 19 weapons, they are marked as `[БУСТЕР ⚡]`.
- 🤠 **Special Skin Collections**: Identifies top skin lines in real time: Neo Frontier, Kuronami, Nocturnum, and Primordium with equipped weapon indicators.
- 🎨 **19-Weapon Loadout Inspector**: Click or press `[S]` to see any player's complete loadout categorized into Sidearms, SMGs, Shotguns, Rifles, Snipers, Heavies, and Melee.
- ⚡ **Instant Agent Auto-Picker**: Filtered by owned/unlocked agents with role separation (Duelist, Initiator, Controller, Sentinel).
- 🕵️ **Streamer Mode Bypass**: Resolves real Riot IDs and tags even when players have incognito/streamer mode enabled via local chat participant queries.
- 📊 **Tracker.gg Stats**: Accurate competitive K/D, Headshot %, ACS, and Winrate.
- 🎮 **Discord Rich Presence (RPC)**: Real-time match status, map name, timer, and download buttons on Discord.
- 🚪 **Dodge Match**: Safely dodge from pregame agent select with penalty checks.

### 📁 Project Structure
```text
ValorantPartyChecker/
├── CMakeLists.txt          # CMake build configuration for C++ Engine & Launcher
├── app.rc                  # Windows application icon resources
├── resources/              # Resources (icon.ico, transparent icon.png)
├── settings.json           # User settings & telemetry configuration
├── src/                    # C++20 SOURCE CODE
│   ├── launcher.cpp        # Interactive startup engine picker
│   ├── main.cpp            # C++ Engine core (FTXUI, WinHTTP, Polling)
│   ├── ftxui_render.hpp    # Main dashboard view
│   ├── ftxui_skins_view.hpp# 19-weapon loadout view
│   ├── ftxui_agent_picker.hpp # Agent picker modal
│   └── discord_rpc.hpp     # Discord RPC named pipe client
├── src_rust/               # RUST SOURCE CODE
│   ├── Cargo.toml          # Rust package dependencies (ratatui, reqwest, tokio, serde)
│   ├── build.rs            # Windows resource compiler for icon embedding
│   └── src/
│       ├── main.rs         # Event loop, terminal setup, polling tasks
│       ├── riot/           # Riot Client API (lockfile, session, endpoints, models)
│       ├── tracker.rs      # Tracker.gg competitive statistics client
│       ├── parties.rs      # Recent 20 matches party / stack detector
│       ├── skins.rs        # 19 weapons catalog & skin collection detector
│       ├── agents.rs       # Agent metadata & map database
│       ├── discord.rs      # Rust Discord IPC RPC client
│       ├── tpm.rs          # TPM 2.0 telemetry & heartbeat
│       └── ui/             # Ratatui TUI views (main, picker, skins)
└── RolsTracker.exe         # Built Interactive Launcher executable
```

---

<a name="русский"></a>
## 🇷🇺 Русский

Молниеносный, автономный консольный **трекер статистики и помощник для Valorant** с параллельной реализацией на двух языках: **C++20** (библиотека [FTXUI](https://github.com/ArthurSonzogni/FTXUI)) и **Rust** (библиотека [Ratatui](https://github.com/ratatui/ratatui)).

### ⚠️ Обязательное правило разработки (Dual-Stack Policy)
> [!IMPORTANT]
> **ПРАВИЛО СИНХРОННЫХ ОБНОВЛЕНИЙ**: При любых доработках, выпуске обновлений, добавлении новых функций, экранов или исправлении багов — изменения **ОБЯЗАТЕЛЬНО** должны вноситься одновременно в **обе версии: C++ и Rust**. Обе реализации должны поддерживаться в актуальном и равнозначном состоянии.

### ✨ Основные возможности
- 🚀 **Интерактивный лаунчер при старте**: При каждом запуске программы пользователю предоставляется удобное меню выбора движка:
  * `[1] C++ Версия (Classic - FTXUI, WinHTTP)`
  * `[2] Rust Версия (Modern - Ratatui, Tokio, Reqwest)`
  *(Поддерживаются быстрые флаги запуска `--cpp` и `--rust`).*
- 👥 **Определение пачек по последним 20 играм (в фоне)**: Сканирует историю последних 20 матчей игроков и выявляет дуо, трио, 4-стаки и фулл-пати не только среди союзников, но и во вражеской команде с цветными бейджами (`#1 ДУО`, `#2 ТРИО`).
- ⚡ **Детект бустеров по скинам оружия**: Если у игрока в активной экипировке $\le 2$ кастомных скинов на все 19 видов оружия, программа маркирует его как `[БУСТЕР ⚡]`.
- 🤠 **Детект коллекций скинов**: Автоматическое распознавание премиум-коллекций прямо в лобби: *Neo Frontier (Новый фронтир), Kuronami (Куронами), Nocturnum (Ноктюрнум), Primordium (Первоначало)*.
- 🎨 **Просмотр 19 скинов оружия**: Окно детального просмотра всего экипированного арсенала с отображением расцветок (хромов).
- ⚡ **Мгновенный авто-пик агентов**: Экран выбора агентов с фильтрацией только по купленным/разблокированным персонажам и сортировкой по ролям (*Дуэлянты, Зачинщики, Специалисты, Стражи*).
- 🕵️ **Обход режима стримера**: Определение настоящих Riot ID игроков, скрывших свои ники режимом стримера, через данные локального чат-сеанса Riot Client.
- 📊 **Статистика Tracker.gg**: Точные соревновательные K/D, процент хедшотов (HS%), ACS и Winrate.
- 🎮 **Discord Rich Presence (RPC)**: Отображение статуса матча, карты, времени игры и кнопок в профиле Discord.
- 🚪 **Уклонение от матча (Dodge)**: Быстрый выход из лобби выбора агентов по клавише `[D]`.

### 🛠️ Инструкции по сборке

#### 1. Сборка C++ и Лаунчера:
```powershell
cmake -B build -G Ninja
cmake --build build --config Release
```
*(Создаёт `RolsTracker.exe`, `RolsTracker_cpp.exe` и синхронизирует в корень проекта).*

#### 2. Сборка Rust:
```powershell
cd src_rust
cargo build --release
copy target\release\rolstracker.exe ..\RolsTracker_rust.exe
```

---

## 🔗 Репозитории и ссылки
- **Исходный код проекта**: [GitHub - RolsTracker-Source](https://github.com/Rolsikkk/RolsTracker-Source)
- **Публичный релиз-репозиторий**: [GitHub - RolsTraker](https://github.com/Rolsikkk/RolsTraker)
- **Сайт проекта**: [rolstracker.3fun.workers.dev](https://rolstracker.3fun.workers.dev)
