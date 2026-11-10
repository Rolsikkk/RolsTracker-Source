# Структура проекта RolsTracker (Dual-Engine: C++ & Rust)

Проект RolsTracker теперь функционирует на двух параллельных движках с единым интерактивным лаунчером при старте:
1. **C++20 Движок** (`RolsTracker_cpp.exe`): FTXUI, WinHTTP, нативный Windows API.
2. **Rust Движок** (`RolsTracker_rust.exe`): Ratatui, Tokio, Reqwest, Serde.
3. **Главный лаунчер** (`RolsTracker.exe` / `RolsTraker.exe`): Меню выбора версии при каждом запуске.

## ⚠️ Правило синхронных обновлений
Любые будущие обновления, доработки, добавление новых функций и исправление багов должны в обязательном порядке вноситься одновременно в обе версии проекта — и в C++, и в Rust!

## 📁 Дерево файлов и папок
```text
ValorantPartyChecker/
├── 📄 CMakeLists.txt         # Конфигурация сборки C++ движка и лаунчера
├── 📄 app.rc                 # Ресурсы иконки приложения
├── 📁 resources/             # Ресурсы (icon.ico, icon.png без фона)
├── 📁 src/                   # ИСХОДНЫЙ КОД C++20
│   ├── 📄 launcher.cpp       # Интерактивное меню выбора версии при старте
│   ├── 📄 main.cpp           # Основной файл C++ движка
│   ├── 📄 ftxui_render.hpp   # Отрисовка TUI таблицы
│   ├── 📄 ftxui_skins_view.hpp # Просмотр 19 скинов арсенала
│   ├── 📄 ftxui_agent_picker.hpp # Авто-пик агент-селектор
│   └── 📄 discord_rpc.hpp    # Discord RPC через Named Pipe
├── 📁 src_rust/              # ИСХОДНЫЙ КОД RUST
│   ├── 📄 Cargo.toml         # Манифест зависимостей Rust (ratatui, reqwest, tokio, serde)
│   ├── 📄 build.rs           # Вшивание icon.ico в .exe через winres
│   └── 📁 src/
│       ├── 📄 main.rs        # Точка входа, циклы опроса и TUI-рендеринг
│       ├── 📁 riot/          # Взаимодействие с Riot Client (lockfile, session, endpoints, models)
│       ├── 📄 tracker.rs     # Tracker.gg API клиент
│       ├── 📄 parties.rs     # Детект пачек по последним 20 матчам
│       ├── 📄 skins.rs       # База скинов, бустер-детект и коллекции
│       ├── 📄 agents.rs      # База агентов и карт
│       ├── 📄 discord.rs     # Discord IPC RPC
│       ├── 📄 tpm.rs         # TPM 2.0 телеметрия
│       └── 📁 ui/            # Ratatui интерфейс (main, picker, skins)
├── 🚀 RolsTracker.exe        # Интерактивный лаунчер (главный запуск)
├── 🚀 RolsTracker_cpp.exe    # C++ сборка
└── 🚀 RolsTracker_rust.exe   # Rust сборка
```
