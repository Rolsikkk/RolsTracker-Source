import asyncio
import logging
import os
import sqlite3
import time
from datetime import datetime
from typing import Dict, Any, List, Set, Tuple

from aiohttp import web

from aiogram import Bot, Dispatcher, Router, F
from aiogram.enums import ParseMode
from aiogram.client.default import DefaultBotProperties
from aiogram.filters import CommandStart, Command
from aiogram.types import (
    Message, 
    CallbackQuery, 
    ReplyKeyboardMarkup, 
    KeyboardButton, 
    InlineKeyboardMarkup, 
    InlineKeyboardButton
)

logging.basicConfig(level=logging.INFO, format="%(asctime)s [%(levelname)s] %(message)s")

# ==========================================
# КОНФИГУРАЦИЯ БОТА И СЕРВЕРА
# ==========================================
BOT_TOKEN = os.getenv("BOT_TOKEN", "8954526973:AAHPPS9EW9I9rPYH27F0alvk5nS3E5gQBNg")
ADMIN_ID = int(os.getenv("ADMIN_ID", "8418841665"))
PORT = int(os.getenv("PORT", "25106"))
DB_PATH = "tracker.db"

# ==========================================
# РАБОТА С БАЗОЙ ДАННЫХ SQLITE
# ==========================================
def db_query(query: str, params: tuple = (), fetch: str = "none") -> Any:
    """Синхронный вызов к SQLite, безопасный для работы в asyncio.to_thread"""
    with sqlite3.connect(DB_PATH) as conn:
        cursor = conn.cursor()
        cursor.execute(query, params)
        if fetch == "one":
            res = cursor.fetchone()
        elif fetch == "all":
            res = cursor.fetchall()
        elif fetch == "rowcount":
            res = cursor.rowcount
        else:
            res = None
        conn.commit()
        return res

async def init_db():
    def _init():
        with sqlite3.connect(DB_PATH) as conn:
            c = conn.cursor()
            c.execute("""
                CREATE TABLE IF NOT EXISTS settings (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL
                )
            """)
            c.execute("""
                CREATE TABLE IF NOT EXISTS devices (
                    tpm_hwid TEXT PRIMARY KEY,
                    client_id TEXT,
                    first_seen INTEGER,
                    last_seen INTEGER,
                    ip TEXT,
                    version TEXT
                )
            """)
            c.execute("""
                CREATE TABLE IF NOT EXISTS banned_devices (
                    target_id TEXT PRIMARY KEY,
                    reason TEXT NOT NULL,
                    banned_at TEXT NOT NULL,
                    is_auto INTEGER DEFAULT 0,
                    ip TEXT
                )
            """)
            c.execute("""
                CREATE TABLE IF NOT EXISTS peak_history (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    peak_count INTEGER NOT NULL,
                    timestamp TEXT NOT NULL
                )
            """)
            conn.commit()

    await asyncio.to_thread(_init)

    # Фиксируем владельца в SQLite
    await set_setting("admin_id", str(ADMIN_ID))

    # Миграция из stats.json если он есть, а БД новая
    if os.path.exists("stats.json"):
        try:
            import json
            with open("stats.json", "r", encoding="utf-8") as f:
                old_stats = json.load(f)
                
            old_peak = old_stats.get("peak_online", 0)
            cur_peak = await get_setting("peak_online", "")
            if not cur_peak and old_peak > 0:
                await set_setting("peak_online", str(old_peak))
                await set_setting("peak_time", old_stats.get("peak_time", "-"))

            old_banned = old_stats.get("banned_devices", {})
            for target, info in old_banned.items():
                await asyncio.to_thread(db_query, """
                    INSERT OR IGNORE INTO banned_devices (target_id, reason, banned_at, is_auto, ip)
                    VALUES (?, ?, ?, ?, ?)
                """, (target, info.get("reason", "Заблокировано"), info.get("banned_at", "-"), 1 if info.get("auto") else 0, info.get("ip", "")))
            logging.info("Успешная миграция данных из stats.json в SQLite tracker.db!")
        except Exception as e:
            logging.warning(f"Ошибка миграции stats.json: {e}")

async def get_setting(key: str, default: str = "") -> str:
    row = await asyncio.to_thread(db_query, "SELECT value FROM settings WHERE key = ?", (key,), "one")
    return row[0] if row else default

async def set_setting(key: str, value: str):
    await asyncio.to_thread(db_query, "INSERT OR REPLACE INTO settings (key, value) VALUES (?, ?)", (key, value))

async def is_banned(target_id: str) -> bool:
    if not target_id:
        return False
    row = await asyncio.to_thread(db_query, "SELECT 1 FROM banned_devices WHERE target_id = ?", (target_id,), "one")
    return row is not None

async def get_ban_info(target_id: str) -> Dict[str, Any]:
    row = await asyncio.to_thread(
        db_query, 
        "SELECT target_id, reason, banned_at, is_auto, ip FROM banned_devices WHERE target_id = ?", 
        (target_id,), 
        "one"
    )
    if row:
        return {"target_id": row[0], "reason": row[1], "banned_at": row[2], "is_auto": bool(row[3]), "ip": row[4]}
    return {}

async def ban_device(target_id: str, reason: str, is_auto: bool = False, ip: str = ""):
    now_str = datetime.now().strftime("%d.%m.%Y %H:%M:%S")
    await asyncio.to_thread(
        db_query,
        "INSERT OR REPLACE INTO banned_devices (target_id, reason, banned_at, is_auto, ip) VALUES (?, ?, ?, ?, ?)",
        (target_id, reason, now_str, 1 if is_auto else 0, ip)
    )

async def unban_device(target_id: str) -> bool:
    rc = await asyncio.to_thread(db_query, "DELETE FROM banned_devices WHERE target_id = ?", (target_id,), "rowcount")
    return rc > 0

async def get_all_banned() -> List[Dict[str, Any]]:
    rows = await asyncio.to_thread(
        db_query,
        "SELECT target_id, reason, banned_at, is_auto, ip FROM banned_devices ORDER BY banned_at DESC",
        (),
        "all"
    )
    return [{"target_id": r[0], "reason": r[1], "banned_at": r[2], "is_auto": bool(r[3]), "ip": r[4]} for r in (rows or [])]

async def get_banned_ids_set() -> Set[str]:
    rows = await asyncio.to_thread(db_query, "SELECT target_id FROM banned_devices", (), "all")
    return {r[0] for r in (rows or [])}

async def register_device(tpm_hwid: str, client_id: str, ip: str, version: str):
    if not tpm_hwid and not client_id:
        return
    now = int(time.time())
    primary_key = tpm_hwid if tpm_hwid else client_id
    await asyncio.to_thread(
        db_query,
        """
        INSERT INTO devices (tpm_hwid, client_id, first_seen, last_seen, ip, version)
        VALUES (?, ?, ?, ?, ?, ?)
        ON CONFLICT(tpm_hwid) DO UPDATE SET
            client_id = excluded.client_id,
            last_seen = excluded.last_seen,
            ip = excluded.ip,
            version = excluded.version
        """,
        (primary_key, client_id, now, now, ip, version)
    )

async def get_all_devices() -> List[Dict[str, Any]]:
    rows = await asyncio.to_thread(
        db_query,
        "SELECT tpm_hwid, client_id, first_seen, last_seen, ip, version FROM devices ORDER BY last_seen DESC",
        (),
        "all"
    )
    res = []
    for r in (rows or []):
        res.append({
            "tpm_hwid": r[0],
            "client_id": r[1],
            "first_seen": r[2],
            "last_seen": r[3],
            "ip": r[4],
            "version": r[5]
        })
    return res

async def get_total_unique_devices() -> int:
    row = await asyncio.to_thread(db_query, "SELECT COUNT(*) FROM devices", (), "one")
    return row[0] if row else 0

# ==========================================
# КЭШ ДЛЯ ИНЛАЙН КНОПОК (ЛИМИТ TELEGRAM CALLBACK_DATA = 64 БАЙТА)
# ==========================================
callback_targets: Dict[str, str] = {}
callback_counter: int = 1

def create_callback_target(full_target: str) -> str:
    global callback_counter
    key = str(callback_counter)
    callback_counter += 1
    callback_targets[key] = full_target
    if len(callback_targets) > 3000:
        for k in list(callback_targets.keys())[:1000]:
            callback_targets.pop(k, None)
    return key

# ==========================================
# ОПЕРАТИВНАЯ ПАМЯТЬ ОНЛАЙНА
# ==========================================
active_clients: Dict[str, Dict[str, Any]] = {}

def get_active_list(timeout_sec: int = 180):
    now = time.time()
    return [(cid, data) for cid, data in active_clients.items() if now - data.get("last_seen", 0) < timeout_sec]

def get_current_online(timeout_sec: int = 180) -> int:
    return len(get_active_list(timeout_sec))

def get_summary_stats(timeout_sec: int = 180) -> Dict[str, Any]:
    active = get_active_list(timeout_sec)
    total = len(active)
    
    val_running = sum(1 for _, c in active if c.get("valorant"))
    val_closed = total - val_running
    
    in_match = sum(1 for _, c in active if c.get("phase") == "coregame")
    in_pregame = sum(1 for _, c in active if c.get("phase") == "pregame")
    in_menu = sum(1 for _, c in active if c.get("phase") == "menu")
    
    afk_count = sum(1 for _, c in active if c.get("afk"))
    active_count = total - afk_count
    
    versions = {}
    for _, c in active:
        v = c.get("version", "unknown")
        versions[v] = versions.get(v, 0) + 1
        
    return {
        "total": total,
        "val_running": val_running,
        "val_closed": val_closed,
        "in_match": in_match,
        "in_pregame": in_pregame,
        "in_menu": in_menu,
        "afk_count": afk_count,
        "active_count": active_count,
        "versions": versions
    }

# ==========================================
# ГЕНЕРАТОР СПИСКА ВСЕХ ПОЛЬЗОВАТЕЛЕЙ (ПАГИНАЦИЯ)
# ==========================================
PAGE_SIZE = 4

async def build_all_users_view(page: int = 0) -> Tuple[str, InlineKeyboardMarkup]:
    devices = await get_all_devices()
    banned_ids = await get_banned_ids_set()
    total_users = len(devices)

    if total_users == 0:
        text = "📭 <b>В базе данных SQLite пока нет зарегистрированных устройств.</b>\nКак только пользователи запустят программу, они появятся здесь."
        kb = InlineKeyboardMarkup(inline_keyboard=[
            [InlineKeyboardButton(text="🔄 Обновить", callback_data="p:0")]
        ])
        return text, kb

    max_page = (total_users - 1) // PAGE_SIZE
    page = max(0, min(page, max_page))
    start_idx = page * PAGE_SIZE
    page_devices = devices[start_idx:start_idx + PAGE_SIZE]

    now = time.time()
    lines = [
        f"👥 <b>ВСЕ ПОЛЬЗОВАТЕЛИ ROLSTRACKER ({total_users})</b>",
        f"<i>Страница {page + 1} из {max_page + 1}</i>\n"
    ]
    
    kb_rows = []

    for idx, dev in enumerate(page_devices, start=start_idx + 1):
        cid = dev.get("client_id", "")
        tpm = dev.get("tpm_hwid", "")
        short_cid = cid[:8] + "..." if len(cid) > 8 else (cid if cid else "N/A")
        version = dev.get("version", "?")

        # Проверка бана
        is_ban = (tpm and tpm in banned_ids) or (cid and cid in banned_ids)
        ban_badge = "⛔ <b>ЗАБАНЕН</b>" if is_ban else "🟢 <b>Доступ открыт</b>"

        # Проверка онлайна
        active_info = active_clients.get(cid) or (active_clients.get(tpm) if tpm else None)
        is_online = active_info and (now - active_info.get("last_seen", 0) < 180)

        if is_online:
            sec_ago = int(now - active_info.get("last_seen", now))
            if active_info.get("valorant"):
                phase = active_info.get("phase", "menu")
                if phase == "coregame":
                    game_str = "⚔️ В матче Valorant"
                elif phase == "pregame":
                    game_str = "🎯 Выбор агента"
                else:
                    game_str = "🏠 В лобби Valorant"
            else:
                game_str = "❌ Игра закрыта (только трекер)"

            idle = active_info.get("idle_min", 0)
            afk_str = f"💤 <b>АФК</b> ({idle} мин)" if active_info.get("afk") else f"🟢 <b>Активен</b> ({idle} мин)"

            net_status = (
                f"• 🌐 <b>Статус:</b> 🟢 <b>ОНЛАЙН</b> (пинг {sec_ago}с назад)\n"
                f"• 🎮 <b>Игра:</b> {game_str}\n"
                f"• 🖱 <b>Мышь:</b> {afk_str}"
            )
        else:
            last_seen = dev.get("last_seen", 0)
            if last_seen > 0:
                last_dt = datetime.fromtimestamp(last_seen).strftime("%d.%m.%Y %H:%M")
                diff_min = int((now - last_seen) / 60)
                if diff_min < 60:
                    time_ago = f"{diff_min} мин назад"
                elif diff_min < 1440:
                    time_ago = f"{diff_min // 60} ч назад"
                else:
                    time_ago = f"{diff_min // 1440} дн назад"
                offline_time = f"{last_dt} (<i>{time_ago}</i>)"
            else:
                offline_time = "Неизвестно"

            net_status = (
                f"• 🌐 <b>Статус:</b> ⚪ <b>ОФЛАЙН</b>\n"
                f"• 🕒 <b>Был в сети:</b> {offline_time}"
            )

        tpm_code_display = f"<code>{tpm}</code>" if tpm else "<i>Отсутствует</i>"
        short_tpm = tpm[:8] + "..." if len(tpm) > 8 else (tpm if tpm else "N/A")
        v_clean = version if str(version).startswith("v") else f"v{version}"
        target_to_act = tpm if tpm else cid
        target_key = create_callback_target(target_to_act)

        lines.append(
            f"<b>#{idx}</b> ({v_clean}) | {ban_badge}\n"
            f"• 🔐 <b>TPM HWID:</b> {tpm_code_display}\n"
            f"{net_status}\n"
        )

        # Кнопка действия (Забанить / Разбанить) по TPM HWID
        if is_ban:
            kb_rows.append([InlineKeyboardButton(text=f"🔓 Разбанить #{idx} ({short_tpm})", callback_data=f"ub:{target_key}")])
        else:
            kb_rows.append([InlineKeyboardButton(text=f"⛔ Забанить #{idx} ({short_tpm})", callback_data=f"ab:{target_key}")])

    # Кнопки навигации по страницам
    nav_row = []
    if page > 0:
        nav_row.append(InlineKeyboardButton(text="⬅️ Назад", callback_data=f"p:{page - 1}"))
    nav_row.append(InlineKeyboardButton(text=f"📄 {page + 1}/{max_page + 1}", callback_data="noop"))
    if page < max_page:
        nav_row.append(InlineKeyboardButton(text="Вперёд ➡️", callback_data=f"p:{page + 1}"))

    kb_rows.append(nav_row)
    kb_rows.append([InlineKeyboardButton(text="🔄 Обновить список", callback_data=f"p:{page}")])

    return "\n".join(lines), InlineKeyboardMarkup(inline_keyboard=kb_rows)

# ==========================================
# ГЛАВНАЯ КЛАВИАТУРА МЕНЮ
# ==========================================
def get_main_keyboard() -> ReplyKeyboardMarkup:
    return ReplyKeyboardMarkup(
        keyboard=[
            [KeyboardButton(text="👥 Все пользователи (TPM)"), KeyboardButton(text="🟢 Онлайн сейчас")],
            [KeyboardButton(text="🎮 Статус в игре"), KeyboardButton(text="🛡 Чёрный список")],
            [KeyboardButton(text="🔥 Пиковый онлайн"), KeyboardButton(text="📊 Полная статистика")],
            [KeyboardButton(text="🔄 Сбросить пик")]
        ],
        resize_keyboard=True
    )

# ==========================================
# РОУТЕР И ОБРАБОТЧИКИ AIOGRAM (HTML РАЗМЕТКА)
# ==========================================
router = Router()

# ==========================================
# ЗАЩИТА: ДОСТУП СТРОГО ДЛЯ ВЛАДЕЛЬЦА (ID 8418841665)
# ==========================================
@router.message.outer_middleware()
async def admin_only_message_middleware(handler, event: Message, data):
    if not event.from_user or event.from_user.id != ADMIN_ID:
        logging.warning(f"Попытка доступа от неизвестного Telegram ID {event.from_user.id if event.from_user else 'unknown'}")
        await event.answer("⛔ <b>Доступ запрещён.</b> Этот бот работает в приватном режиме только для владельца.")
        return
    return await handler(event, data)

@router.callback_query.outer_middleware()
async def admin_only_callback_middleware(handler, event: CallbackQuery, data):
    if not event.from_user or event.from_user.id != ADMIN_ID:
        logging.warning(f"Попытка клика кнопки от неизвестного Telegram ID {event.from_user.id if event.from_user else 'unknown'}")
        await event.answer("⛔ Доступ запрещён.", show_alert=True)
        return
    return await handler(event, data)

@router.message(CommandStart())
async def cmd_start(message: Message):
    total_users = await get_total_unique_devices()
    banned_cnt = len(await get_all_banned())
    online_cnt = get_current_online()

    await message.answer(
        f"👋 <b>Панель управления и защиты RolsTracker</b>\n\n"
        f"👑 <b>Владелец бота:</b> <code>{ADMIN_ID}</code>\n"
        f"🔒 <b>Режим доступа:</b> Закрытый (только для вас)\n\n"
        f"<blockquote>"
        f"🟢 <b>Онлайн сейчас:</b> <code>{online_cnt}</code> чел.\n"
        f"👥 <b>Всего устройств в базе:</b> <code>{total_users}</code>\n"
        f"🛡 <b>Забанено устройств (TPM):</b> <code>{banned_cnt}</code>"
        f"</blockquote>\n"
        f"🔐 <b>Аппаратная классификация TPM 2.0</b>:\n"
        f"Каждое устройство однозначно определяется по аппаратному неэкспортируемому ключу чипа материнской платы.\n\n"
        f"Нажмите <b>«👥 Все пользователи (TPM)»</b>, чтобы просмотреть всех клиентов с их ключами и статусами 👇",
        reply_markup=get_main_keyboard()
    )

@router.message(F.text.in_(["👥 Все пользователи (TPM)", "👥 Все пользователи", "/users", "/all_users"]))
async def cmd_all_users(message: Message):
    text, kb = await build_all_users_view(page=0)
    await message.answer(text, reply_markup=kb)

@router.message(F.text.in_(["🟢 Онлайн сейчас", "/online"]))
async def cmd_online(message: Message):
    s = get_summary_stats()
    peak = int(await get_setting("peak_online", "0"))
    peak_time = await get_setting("peak_time", "-")
    banned_list = await get_all_banned()
    total_devices = await get_total_unique_devices()

    v_lines = []
    if s["versions"]:
        for v, cnt in sorted(s["versions"].items(), key=lambda x: -x[1]):
            percent = round((cnt / s["total"]) * 100) if s["total"] > 0 else 0
            v_lines.append(f" • <code>{v}</code>: <b>{cnt}</b> чел. (<i>{percent}%</i>)")
    v_text = "\n".join(v_lines) if v_lines else " • Нет активных сессий"

    text = (
        f"👥 <b>ОНЛАЙН В РЕАЛЬНОМ ВРЕМЕНИ:</b> <code>{s['total']}</code> чел.\n\n"
        f"🎮 <b>Статус Valorant:</b>\n"
        f" • 🟢 Запущен: <b>{s['val_running']}</b> чел.\n"
        f"   ├ ⚔️ В матче: <b>{s['in_match']}</b>\n"
        f"   ├ 🎯 Выбор агента: <b>{s['in_pregame']}</b>\n"
        f"   └ 🏠 В лобби: <b>{s['in_menu']}</b>\n"
        f" • ⚪ Не запущен: <b>{s['val_closed']}</b> чел.\n\n"
        f"🖱 <b>Активность за ПК:</b>\n"
        f" • 🟢 Активны: <b>{s['active_count']}</b> чел.\n"
        f" • 💤 АФК (мышь ≥ 15 мин): <b>{s['afk_count']}</b> чел.\n\n"
        f"📦 <b>Версии клиентов:</b>\n{v_text}\n\n"
        f"<blockquote>"
        f"🔥 <b>Рекордный пик:</b> <code>{peak}</code> чел. (<i>{peak_time}</i>)\n"
        f"🛡 <b>Забанено устройств:</b> <code>{len(banned_list)}</code>\n"
        f"🌍 <b>Всего устройств в SQLite:</b> <code>{total_devices}</code>"
        f"</blockquote>"
    )
    
    kb = InlineKeyboardMarkup(inline_keyboard=[
        [InlineKeyboardButton(text="🔄 Обновить онлайн", callback_data="refresh_online")],
        [InlineKeyboardButton(text="👥 Все пользователи (TPM)", callback_data="p:0")]
    ])
    await message.answer(text, reply_markup=kb)

@router.message(F.text.in_(["🎮 Статус в игре", "🎮 Статус пользователей", "/game"]))
async def cmd_game_status(message: Message):
    active = get_active_list()
    if not active:
        await message.answer(
            "📭 <b>Сейчас нет активных клиентов в сети.</b>\n"
            "Вы можете просмотреть всех зарегистрированных пользователей по кнопке <b>«👥 Все пользователи (TPM)»</b>.",
            reply_markup=get_main_keyboard()
        )
        return

    now = time.time()
    lines = [f"🎮 <b>КЛИЕНТЫ ОНЛАЙН ПРЯМО СЕЙЧАС ({len(active)}):</b>\n"]
    kb_buttons = []

    for idx, (cid, data) in enumerate(active, 1):
        short_id = cid[:8] + "..." if len(cid) > 8 else cid
        tpm = data.get("tpm", "")
        sec_ago = int(now - data.get("last_seen", now))
        
        if data.get("valorant"):
            phase = data.get("phase", "menu")
            if phase == "coregame":
                game_str = "⚔️ В матче Valorant"
            elif phase == "pregame":
                game_str = "🎯 Выбор агента"
            else:
                game_str = "🏠 В лобби Valorant"
        else:
            game_str = "❌ Игра закрыта"

        idle = data.get("idle_min", 0)
        afk_str = f"💤 <b>АФК</b> ({idle} мин)" if data.get("afk") else f"🟢 <b>Активен</b> ({idle} мин)"
        tpm_display = f"<code>{tpm}</code>" if tpm else "<i>Отсутствует</i>"
        target_to_ban = tpm if tpm else cid
        target_key = create_callback_target(target_to_ban)

        v_raw = data.get('version', '?')
        v_clean = v_raw if str(v_raw).startswith("v") else f"v{v_raw}"
        short_tpm = tpm[:8] + "..." if len(tpm) > 8 else (tpm if tpm else "N/A")

        lines.append(
            f"<b>#{idx}</b> ({v_clean})\n"
            f" • 🔐 <b>TPM HWID:</b> {tpm_display}\n"
            f" • 🎮 Игра: <b>{game_str}</b>\n"
            f" • 🖱 Мышь: {afk_str}\n"
            f" • 📡 Пинг: <i>{sec_ago} сек назад</i>\n"
        )
        kb_buttons.append([InlineKeyboardButton(text=f"⛔ Забанить #{idx} ({short_tpm})", callback_data=f"ab:{target_key}")])

    kb_buttons.append([InlineKeyboardButton(text="🔄 Обновить статус", callback_data="refresh_game")])
    await message.answer("\n".join(lines), reply_markup=InlineKeyboardMarkup(inline_keyboard=kb_buttons))

@router.message(F.text.startswith("/ban"))
async def cmd_ban(message: Message):
    parts = message.text.split(maxsplit=2)
    if len(parts) < 2:
        await message.answer("⚠️ <b>Использование:</b> <code>/ban &lt;TPM_HWID или ID&gt; [причина]</code>")
        return

    target = parts[1].strip()
    reason = parts[2].strip() if len(parts) > 2 else "Заблокировано администратором"
    await ban_device(target, reason, is_auto=False)

    await message.answer(
        f"⛔ <b>Устройство успешно заблокировано в базе SQLite!</b>\n\n"
        f"<blockquote>"
        f"🔑 <b>TPM HWID / ID:</b> <code>{target}</code>\n"
        f"📝 <b>Причина:</b> {reason}\n"
        f"⏰ <b>Дата:</b> {datetime.now().strftime('%d.%m.%Y %H:%M:%S')}"
        f"</blockquote>\n"
        f"🛡 <i>При следующем обращении программа нарушителя будет заблокирована.</i>"
    )

@router.message(F.text.startswith("/unban"))
async def cmd_unban(message: Message):
    parts = message.text.split(maxsplit=1)
    if len(parts) < 2:
        await message.answer("⚠️ <b>Использование:</b> <code>/unban &lt;TPM_HWID или ID&gt;</code>")
        return

    target = parts[1].strip()
    success = await unban_device(target)
    if success:
        await message.answer(f"✅ <b>Устройство успешно разблокировано:</b>\n<code>{target}</code>")
    else:
        await message.answer(f"❓ <b>Ключ/ID не найден в списке забаненных:</b>\n<code>{target}</code>")

@router.message(F.text.in_(["🛡 Чёрный список", "/banned"]))
async def cmd_banned(message: Message):
    banned_list = await get_all_banned()
    if not banned_list:
        await message.answer("🛡 <b>Чёрный список пуст.</b> Заблокированных устройств нет.")
        return

    lines = [f"🛡 <b>СПИСОК ЗАБЛОКИРОВАННЫХ УСТРОЙСТВ ({len(banned_list)}):</b>\n"]
    kb_buttons = []
    
    for idx, item in enumerate(banned_list, 1):
        target = item["target_id"]
        short_t = target[:16] + "..." if len(target) > 16 else target
        target_key = create_callback_target(target)
        auto_badge = " [🚨 АВТО-БАН]" if item["is_auto"] else ""
        lines.append(
            f"<b>#{idx}</b> <code>{target}</code>{auto_badge}\n"
            f" • 📝 Причина: <i>{item['reason']}</i>\n"
            f" • ⏰ Дата: {item['banned_at']}\n"
        )
        kb_buttons.append([InlineKeyboardButton(text=f"🔓 Разбанить #{idx} ({short_t})", callback_data=f"ub:{target_key}")])

    kb_buttons.append([InlineKeyboardButton(text="🔄 Обновить список", callback_data="refresh_banned")])
    await message.answer("\n".join(lines), reply_markup=InlineKeyboardMarkup(inline_keyboard=kb_buttons))

@router.message(F.text.in_(["🔥 Пиковый онлайн", "/peak"]))
async def cmd_peak(message: Message):
    peak = await get_setting("peak_online", "0")
    peak_time = await get_setting("peak_time", "Не зафиксирован")
    
    await message.answer(
        f"🔥 <b>РЕКОРДНЫЙ ПИКОВЫЙ ОНЛАЙН:</b>\n\n"
        f"<blockquote>"
        f"🏆 <b>Рекорд:</b> <code>{peak}</code> пользователей одновременно\n"
        f"📅 <b>Дата фиксации:</b> {peak_time}"
        f"</blockquote>",
        reply_markup=get_main_keyboard()
    )

@router.message(F.text.in_(["📊 Полная статистика", "/stats"]))
async def cmd_stats(message: Message):
    s = get_summary_stats()
    peak = await get_setting("peak_online", "0")
    peak_time = await get_setting("peak_time", "-")
    total_devices = await get_total_unique_devices()
    banned_list = await get_all_banned()

    await message.answer(
        f"📊 <b>СВОДНАЯ СТАТИСТИКА ROLSTRACKER:</b>\n\n"
        f"<blockquote>"
        f"🟢 <b>Текущий онлайн:</b> <code>{s['total']}</code> чел.\n"
        f"🎮 <b>В игре Valorant:</b> <code>{s['val_running']}</code> чел.\n"
        f" • В матче: {s['in_match']}\n"
        f" • Выбор агента: {s['in_pregame']}\n"
        f" • В лобби: {s['in_menu']}\n"
        f" • Игра выключена: {s['val_closed']}\n\n"
        f"🖱 <b>Активность за ПК:</b>\n"
        f" • Активны: {s['active_count']}\n"
        f" • АФК (≥15 мин): {s['afk_count']}\n\n"
        f"🔥 <b>Пик онлайна:</b> <code>{peak}</code> чел. (<i>{peak_time}</i>)\n"
        f"👤 <b>Всего устройств в SQLite:</b> <code>{total_devices}</code>\n"
        f"🛡 <b>Заблокировано устройств:</b> <code>{len(banned_list)}</code>\n"
        f"🌐 <b>Хост API:</b> <code>de-bots5.h1cloud.net:{PORT}</code>"
        f"</blockquote>",
        reply_markup=get_main_keyboard()
    )

@router.message(F.text.in_(["🔄 Сбросить пик", "/reset_peak"]))
async def cmd_reset_peak(message: Message):
    current = get_current_online()
    now_str = datetime.now().strftime("%d.%m.%Y %H:%M:%S")
    await set_setting("peak_online", str(current))
    await set_setting("peak_time", now_str)
    
    await message.answer(f"✅ <b>Рекорд онлайна сброшен!</b>\nНовый пик: <b>{current}</b> чел. (<i>{now_str}</i>)")

# ==========================================
# ОБРАБОТКА ИНЛАЙН КНОПОК
# ==========================================
@router.callback_query(F.data.startswith("p:"))
async def cb_paginate_users(callback: CallbackQuery):
    page_str = callback.data.split(":", 1)[1]
    page = int(page_str) if page_str.isdigit() else 0
    text, kb = await build_all_users_view(page=page)
    try:
        await callback.message.edit_text(text, reply_markup=kb)
    except Exception:
        pass
    await callback.answer()

@router.callback_query(F.data == "noop")
async def cb_noop(callback: CallbackQuery):
    await callback.answer()

@router.callback_query(F.data == "refresh_online")
async def cb_refresh_online(callback: CallbackQuery):
    s = get_summary_stats()
    peak = int(await get_setting("peak_online", "0"))
    peak_time = await get_setting("peak_time", "-")
    banned_list = await get_all_banned()
    total_devices = await get_total_unique_devices()

    v_lines = []
    if s["versions"]:
        for v, cnt in sorted(s["versions"].items(), key=lambda x: -x[1]):
            percent = round((cnt / s["total"]) * 100) if s["total"] > 0 else 0
            v_lines.append(f" • <code>{v}</code>: <b>{cnt}</b> чел. (<i>{percent}%</i>)")
    v_text = "\n".join(v_lines) if v_lines else " • Нет активных сессий"

    text = (
        f"👥 <b>ОНЛАЙН В РЕАЛЬНОМ ВРЕМЕНИ:</b> <code>{s['total']}</code> чел.\n\n"
        f"🎮 <b>Статус Valorant:</b>\n"
        f" • 🟢 Запущен: <b>{s['val_running']}</b> чел.\n"
        f"   ├ ⚔️ В матче: <b>{s['in_match']}</b>\n"
        f"   ├ 🎯 Выбор агента: <b>{s['in_pregame']}</b>\n"
        f"   └ 🏠 В лобби: <b>{s['in_menu']}</b>\n"
        f" • ⚪ Не запущен: <b>{s['val_closed']}</b> чел.\n\n"
        f"🖱 <b>Активность за ПК:</b>\n"
        f" • 🟢 Активны: <b>{s['active_count']}</b> чел.\n"
        f" • 💤 АФК (мышь ≥ 15 мин): <b>{s['afk_count']}</b> чел.\n\n"
        f"📦 <b>Версии клиентов:</b>\n{v_text}\n\n"
        f"<blockquote>"
        f"🔥 <b>Рекордный пик:</b> <code>{peak}</code> чел. (<i>{peak_time}</i>)\n"
        f"🛡 <b>Забанено устройств:</b> <code>{len(banned_list)}</code>\n"
        f"🌍 <b>Всего устройств в базе:</b> <code>{total_devices}</code>"
        f"</blockquote>"
    )
    
    kb = InlineKeyboardMarkup(inline_keyboard=[
        [InlineKeyboardButton(text="🔄 Обновить онлайн", callback_data="refresh_online")],
        [InlineKeyboardButton(text="👥 Все пользователи (TPM)", callback_data="p:0")]
    ])
    try:
        await callback.message.edit_text(text, reply_markup=kb)
    except Exception:
        pass
    await callback.answer("Данные онлайна обновлены")

@router.callback_query(F.data == "refresh_game")
async def cb_refresh_game(callback: CallbackQuery):
    active = get_active_list()
    if not active:
        try:
            await callback.message.edit_text(
                "📭 <b>Сейчас нет активных клиентов в сети.</b>\n"
                "Вы можете просмотреть всех пользователей по кнопке <b>«👥 Все пользователи (TPM)»</b>.",
                reply_markup=InlineKeyboardMarkup(inline_keyboard=[
                    [InlineKeyboardButton(text="👥 Все пользователи (TPM)", callback_data="p:0")],
                    [InlineKeyboardButton(text="🔄 Проверить снова", callback_data="refresh_game")]
                ])
            )
        except Exception:
            pass
        await callback.answer("Нет активных пользователей")
        return

    now = time.time()
    lines = [f"🎮 <b>КЛИЕНТЫ ОНЛАЙН ПРЯМО СЕЙЧАС ({len(active)}):</b>\n"]
    kb_buttons = []

    for idx, (cid, data) in enumerate(active, 1):
        short_id = cid[:8] + "..." if len(cid) > 8 else cid
        tpm = data.get("tpm", "")
        sec_ago = int(now - data.get("last_seen", now))
        
        if data.get("valorant"):
            phase = data.get("phase", "menu")
            if phase == "coregame":
                game_str = "⚔️ В матче Valorant"
            elif phase == "pregame":
                game_str = "🎯 Выбор агента"
            else:
                game_str = "🏠 В лобби Valorant"
        else:
            game_str = "❌ Игра закрыта"

        idle = data.get("idle_min", 0)
        afk_str = f"💤 <b>АФК</b> ({idle} мин)" if data.get("afk") else f"🟢 <b>Активен</b> ({idle} мин)"
        tpm_display = f"<code>{tpm}</code>" if tpm else "<i>Отсутствует</i>"
        target_to_ban = tpm if tpm else cid
        target_key = create_callback_target(target_to_ban)

        v_raw = data.get('version', '?')
        v_clean = v_raw if str(v_raw).startswith("v") else f"v{v_raw}"
        short_tpm = tpm[:8] + "..." if len(tpm) > 8 else (tpm if tpm else "N/A")

        lines.append(
            f"<b>#{idx}</b> ({v_clean})\n"
            f" • 🔐 <b>TPM HWID:</b> {tpm_display}\n"
            f" • 🎮 Игра: <b>{game_str}</b>\n"
            f" • 🖱 Мышь: {afk_str}\n"
            f" • 📡 Пинг: <i>{sec_ago} сек назад</i>\n"
        )
        kb_buttons.append([InlineKeyboardButton(text=f"⛔ Забанить #{idx} ({short_tpm})", callback_data=f"ab:{target_key}")])

    kb_buttons.append([InlineKeyboardButton(text="🔄 Обновить статус", callback_data="refresh_game")])
    try:
        await callback.message.edit_text("\n".join(lines), reply_markup=InlineKeyboardMarkup(inline_keyboard=kb_buttons))
    except Exception:
        pass
    await callback.answer("Статус игры обновлён")

@router.callback_query(F.data.startswith("ab:"))
async def cb_ask_ban(callback: CallbackQuery):
    key = callback.data.split(":", 1)[1]
    target = callback_targets.get(key, key)
    confirm_key = create_callback_target(target)
    kb = InlineKeyboardMarkup(inline_keyboard=[
        [
            InlineKeyboardButton(text="✅ Да, забанить", callback_data=f"cb:{confirm_key}"),
            InlineKeyboardButton(text="❌ Отмена", callback_data="p:0")
        ]
    ])
    await callback.message.answer(
        f"❓ <b>Подтверждение блокировки</b>\n\nВы действительно хотите навсегда забанить устройство:\n<code>{target}</code>?",
        reply_markup=kb
    )
    await callback.answer()

@router.callback_query(F.data.startswith("cb:"))
async def cb_confirm_ban(callback: CallbackQuery):
    key = callback.data.split(":", 1)[1]
    target = callback_targets.get(key, key)
    await ban_device(target, "Заблокировано администратором через Telegram", is_auto=False)
    await callback.message.edit_text(f"⛔ <b>Устройство успешно заблокировано:</b>\n<code>{target}</code>")
    await callback.answer("Устройство забанено!")

@router.callback_query(F.data.startswith("ub:"))
async def cb_unban(callback: CallbackQuery):
    key = callback.data.split(":", 1)[1]
    target = callback_targets.get(key, key)
    await unban_device(target)
    await callback.message.answer(f"✅ <b>Устройство разблокировано:</b>\n<code>{target}</code>")
    await callback.answer("Разблокировано")

@router.callback_query(F.data == "refresh_banned")
async def cb_refresh_banned(callback: CallbackQuery):
    banned_list = await get_all_banned()
    if not banned_list:
        try:
            await callback.message.edit_text("🛡 <b>Чёрный список пуст.</b> Заблокированных устройств нет.")
        except Exception:
            pass
        await callback.answer("Список пуст")
        return

    lines = [f"🛡 <b>СПИСОК ЗАБЛОКИРОВАННЫХ УСТРОЙСТВ ({len(banned_list)}):</b>\n"]
    kb_buttons = []
    
    for idx, item in enumerate(banned_list, 1):
        target = item["target_id"]
        short_t = target[:16] + "..." if len(target) > 16 else target
        target_key = create_callback_target(target)
        auto_badge = " [🚨 АВТО-БАН]" if item["is_auto"] else ""
        lines.append(
            f"<b>#{idx}</b> <code>{target}</code>{auto_badge}\n"
            f" • 📝 Причина: <i>{item['reason']}</i>\n"
            f" • ⏰ Дата: {item['banned_at']}\n"
        )
        kb_buttons.append([InlineKeyboardButton(text=f"🔓 Разбанить #{idx} ({short_t})", callback_data=f"ub:{target_key}")])

    kb_buttons.append([InlineKeyboardButton(text="🔄 Обновить список", callback_data="refresh_banned")])
    try:
        await callback.message.edit_text("\n".join(lines), reply_markup=InlineKeyboardMarkup(inline_keyboard=kb_buttons))
    except Exception:
        pass
    await callback.answer("Список банов обновлён")

# ==========================================
# HTTP СЕРВЕР ТЕЛЕМЕТРИИ И ПРОВЕРКИ БАНОВ (AIOHTTP)
# ==========================================
bot_instance: Bot = None

async def handle_heartbeat(request: web.Request):
    try:
        params = request.query if request.query else await request.post()
    except Exception:
        params = request.query

    client_id = params.get("id", "unknown")
    tpm_id = params.get("tpm", "")
    version = params.get("v", "unknown")
    val = params.get("val", "0") in ["1", "true", "True"]
    afk = params.get("afk", "0") in ["1", "true", "True"]
    hack = params.get("hack", "0") == "1"
    reason = params.get("reason", "Подозрение на модификацию или отладчик")
    
    idle_str = params.get("idle", "0")
    try:
        idle_min = int(idle_str)
    except Exception:
        idle_min = 0

    phase = params.get("phase", "closed")
    client_ip = request.remote or "unknown"

    # 1. Проверка на бан в SQLite
    if await is_banned(tpm_id) or await is_banned(client_id):
        ban_info = await get_ban_info(tpm_id) or await get_ban_info(client_id)
        logging.warning(f"Заблокированное устройство попыталось войти: TPM={tpm_id}, ClientID={client_id}")
        return web.json_response({
            "status": "banned",
            "reason": ban_info.get("reason", "Устройство заблокировано администратором"),
            "time": int(time.time())
        }, status=403)

    # 2. Обработка тревоги безопасности (без авто-бана, только оповещение админу)
    if hack:
        logging.warning(f"⚠️ СРАБОТКА БЕЗОПАСНОСТИ! TPM: {tpm_id}, ID: {client_id}, Причина: {reason}")
        if ADMIN_ID and bot_instance:
            now_str = datetime.now().strftime("%d.%m.%Y %H:%M:%S")
            target_to_ban = tpm_id if tpm_id else client_id
            target_key = create_callback_target(target_to_ban)
            short_target = target_to_ban[:8] + "..." if len(target_to_ban) > 8 else target_to_ban

            kb = InlineKeyboardMarkup(inline_keyboard=[
                [InlineKeyboardButton(text=f"⛔ Забанить TPM ({short_target})", callback_data=f"ab:{target_key}")],
                [InlineKeyboardButton(text="👥 Все пользователи (TPM)", callback_data="p:0")]
            ])

            asyncio.create_task(bot_instance.send_message(
                ADMIN_ID,
                f"⚠️ <b>ОБНАРУЖЕНА СРАБОТКА БЕЗОПАСНОСТИ!</b>\n\n"
                f"<blockquote>"
                f"🔑 <b>TPM HWID:</b> <code>{tpm_id if tpm_id else 'N/A'}</code>\n"
                f"👤 <b>Client ID:</b> <code>{client_id}</code>\n"
                f"⚠️ <b>Сработка:</b> <i>{reason}</i>\n"
                f"🌐 <b>IP адрес:</b> <code>{client_ip}</code>\n"
                f"⏰ <b>Время:</b> {now_str}"
                f"</blockquote>\n"
                f"<i>Автоматический бан отключён. Вы можете заблокировать нарушителя кнопкой ниже:</i>",
                reply_markup=kb
            ))

    # 3. Регистрация сессии нормального клиента (ключ = уникальный TPM HWID)
    device_key = tpm_id if (tpm_id and tpm_id != "unknown") else client_id
    if device_key and device_key != "unknown":
        now = time.time()
        active_clients[device_key] = {
            "last_seen": now,
            "tpm": tpm_id,
            "version": version,
            "valorant": val,
            "afk": afk,
            "idle_min": idle_min,
            "phase": phase,
            "ip": client_ip,
            "client_id": client_id
        }

        # Регистрация устройства в постоянной таблице SQLite
        asyncio.create_task(register_device(tpm_id, client_id, client_ip, version))

        # Проверка и фиксация рекорда онлайна
        current_online = get_current_online()
        saved_peak = int(await get_setting("peak_online", "0"))
        if current_online > saved_peak:
            peak_time = datetime.now().strftime("%d.%m.%Y %H:%M:%S")
            await set_setting("peak_online", str(current_online))
            await set_setting("peak_time", peak_time)
            logging.info(f"НОВЫЙ РЕКОРД ОНЛАЙНА: {current_online} (был {saved_peak})")
            
            if ADMIN_ID and bot_instance:
                asyncio.create_task(bot_instance.send_message(
                    ADMIN_ID, 
                    f"🎉 <b>НОВЫЙ РЕКОРД ОНЛАЙНА!</b>\n\n"
                    f"<blockquote>"
                    f"👥 Одновременно в RolsTracker: <b>{current_online}</b> чел.\n"
                    f"⏰ Время: {peak_time}"
                    f"</blockquote>"
                ))

    return web.json_response({
        "status": "ok", 
        "online": get_current_online(),
        "time": int(time.time())
    })

async def handle_index(request: web.Request):
    s = get_summary_stats()
    banned_list = await get_all_banned()
    peak = await get_setting("peak_online", "0")
    total_devices = await get_total_unique_devices()
    return web.Response(
        text=(
            f"RolsTracker Telemetry & TPM Security Server (aiogram 3 + SQLite)\n"
            f"Current Online: {s['total']} | Peak: {peak}\n"
            f"Valorant Running: {s['val_running']} | Closed: {s['val_closed']}\n"
            f"Active: {s['active_count']} | AFK: {s['afk_count']}\n"
            f"Total Devices in SQLite: {total_devices}\n"
            f"Banned Devices (TPM): {len(banned_list)}\n"
        ),
        content_type="text/plain; charset=utf-8"
    )

# ==========================================
# ТОЧКА ВХОДА (AIOHTTP + AIOGRAM 3 POLLING)
# ==========================================
async def main():
    global bot_instance
    await init_db()

    # Инициализация бота aiogram 3 с HTML разметкой по умолчанию
    bot = Bot(token=BOT_TOKEN, default=DefaultBotProperties(parse_mode=ParseMode.HTML))
    bot_instance = bot
    dp = Dispatcher()
    dp.include_router(router)

    # Запуск встроенного HTTP сервера для приёма телеметрии клиентов
    app = web.Application()
    app.router.add_get("/", handle_index)
    app.router.add_get("/heartbeat", handle_heartbeat)
    app.router.add_post("/heartbeat", handle_heartbeat)

    runner = web.AppRunner(app)
    await runner.setup()
    site = web.TCPSite(runner, "0.0.0.0", PORT)
    await site.start()
    logging.info(f"HTTP сервер телеметрии запущен на порту {PORT}")

    logging.info("Aiogram 3 Telegram polling запущен...")
    try:
        await dp.start_polling(bot, allowed_updates=["message", "callback_query"])
    finally:
        await runner.cleanup()
        await bot.session.close()

if __name__ == "__main__":
    try:
        asyncio.run(main())
    except (KeyboardInterrupt, SystemExit):
        logging.info("Сервер остановлен.")
