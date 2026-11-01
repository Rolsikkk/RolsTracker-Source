import asyncio
import json
import logging
import os
import time
from datetime import datetime
from aiohttp import web, ClientSession

logging.basicConfig(level=logging.INFO, format="%(asctime)s [%(levelname)s] %(message)s")

# ==========================================
# КОНФИГУРАЦИЯ БОТА И СЕРВЕРА
# ==========================================
BOT_TOKEN = os.getenv("BOT_TOKEN", "8954526973:AAHPPS9EW9I9rPYH27F0alvk5nS3E5gQBNg")
ADMIN_ID = int(os.getenv("ADMIN_ID", "0"))
PORT = int(os.getenv("PORT", "25106"))
STATS_FILE = "stats.json"

# ==========================================
# ХРАНИЛИЩЕ ОНЛАЙНА И СТАТИСТИКИ
# ==========================================
# active_clients[client_id] = {
#     "last_seen": timestamp,
#     "version": str,
#     "valorant": bool,
#     "afk": bool,
#     "idle_min": int,
#     "phase": str ("coregame", "pregame", "menu", "closed"),
#     "ip": str
# }
active_clients = {}
stats_data = {
    "admin_id": 0,
    "peak_online": 0,
    "peak_time": "Не зафиксирован",
    "total_unique": 0,
    "all_time_ids": []
}

def load_stats():
    global stats_data, ADMIN_ID
    if os.path.exists(STATS_FILE):
        try:
            with open(STATS_FILE, "r", encoding="utf-8") as f:
                stats_data = json.load(f)
                saved_admin = stats_data.get("admin_id", 0)
                if saved_admin and ADMIN_ID == 0:
                    ADMIN_ID = saved_admin
                logging.info(f"Статистика загружена. Пик: {stats_data.get('peak_online', 0)} | Admin ID: {ADMIN_ID}")
        except Exception as e:
            logging.error(f"Ошибка загрузки stats.json: {e}")

def save_stats():
    try:
        with open(STATS_FILE, "w", encoding="utf-8") as f:
            json.dump(stats_data, f, ensure_ascii=False, indent=2)
    except Exception as e:
        logging.error(f"Ошибка сохранения stats.json: {e}")

def get_active_list(timeout_sec=180):
    """Возвращает список клиентов, активных за последние timeout_sec секунд"""
    now = time.time()
    return [(cid, data) for cid, data in active_clients.items() if now - data.get("last_seen", 0) < timeout_sec]

def get_current_online(timeout_sec=180):
    return len(get_active_list(timeout_sec))

def get_summary_stats(timeout_sec=180):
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
# HTTP ОБРАБОТЧИКИ (HEARTBEAT ОТ ROLSTRACKER)
# ==========================================
async def handle_heartbeat(request):
    try:
        params = request.query if request.query else await request.post()
    except Exception:
        params = request.query

    client_id = params.get("id", "unknown")
    version = params.get("v", "unknown")
    val = params.get("val", "0") in ["1", "true", "True"]
    afk = params.get("afk", "0") in ["1", "true", "True"]
    
    idle_str = params.get("idle", "0")
    try:
        idle_min = int(idle_str)
    except Exception:
        idle_min = 0

    phase = params.get("phase", "closed")
    client_ip = request.remote or "unknown"

    if client_id and client_id != "unknown":
        now = time.time()
        active_clients[client_id] = {
            "last_seen": now,
            "version": version,
            "valorant": val,
            "afk": afk,
            "idle_min": idle_min,
            "phase": phase,
            "ip": client_ip
        }

        # Учет уникальных пользователей
        all_ids = set(stats_data.get("all_time_ids", []))
        if client_id not in all_ids:
            all_ids.add(client_id)
            stats_data["all_time_ids"] = list(all_ids)
            stats_data["total_unique"] = len(all_ids)
            save_stats()

        # Проверка рекорда онлайна
        current_online = get_current_online()
        if current_online > stats_data.get("peak_online", 0):
            old_peak = stats_data.get("peak_online", 0)
            stats_data["peak_online"] = current_online
            stats_data["peak_time"] = datetime.now().strftime("%d.%m.%Y %H:%M:%S")
            save_stats()
            logging.info(f"НОВЫЙ РЕКОРД ОНЛАЙНА: {current_online} (был {old_peak})")
            
            # Уведомляем админа в Telegram о новом рекорде
            if ADMIN_ID:
                asyncio.create_task(send_telegram_message(
                    ADMIN_ID, 
                    f"🎉 <b>НОВЫЙ РЕКОРД ОНЛАЙНА!</b>\n\n"
                    f"👥 Одновременно в RolsTracker: <b>{current_online}</b> чел.\n"
                    f"⏰ Время: {stats_data['peak_time']}"
                ))

    return web.json_response({
        "status": "ok", 
        "online": get_current_online(),
        "time": int(time.time())
    })

async def handle_index(request):
    s = get_summary_stats()
    return web.Response(
        text=(
            f"RolsTracker Telemetry Server OK.\n"
            f"Current Online: {s['total']} | Peak: {stats_data.get('peak_online', 0)}\n"
            f"Valorant Running: {s['val_running']} | Closed: {s['val_closed']}\n"
            f"Active: {s['active_count']} | AFK: {s['afk_count']}\n"
        ),
        content_type="text/plain; charset=utf-8"
    )

# ==========================================
# TELEGRAM БОТ API
# ==========================================
async def send_telegram_message(chat_id, text, reply_markup=None):
    if not BOT_TOKEN:
        return
    url = f"https://api.telegram.org/bot{BOT_TOKEN}/sendMessage"
    payload = {
        "chat_id": chat_id,
        "text": text,
        "parse_mode": "HTML"
    }
    if reply_markup:
        payload["reply_markup"] = reply_markup

    try:
        async with ClientSession() as session:
            async with session.post(url, json=payload) as resp:
                if resp.status != 200:
                    logging.error(f"Telegram send error: {await resp.text()}")
    except Exception as e:
        logging.error(f"Telegram request failed: {e}")

def get_main_keyboard():
    return {
        "keyboard": [
            [{"text": "👥 Онлайн сейчас"}, {"text": "🎮 Статус пользователей"}],
            [{"text": "🔥 Пиковый онлайн"}, {"text": "📊 Полная статистика"}],
            [{"text": "🔄 Сбросить пик"}]
        ],
        "resize_keyboard": True
    }

async def handle_admin_command(text):
    text = text.strip()
    
    if text == "/start":
        return (
            "👋 <b>Добро пожаловать в панель мониторинга RolsTracker!</b>\n\n"
            "Здесь в реальном времени отслеживается:\n"
            "• Количество активных запусков программы\n"
            "• Запущен ли у пользователей <b>Valorant</b> и статус матча\n"
            "• Активность за компьютером (<b>АФК</b> если мышка не двигалась ≥ 15 минут)\n"
            "• Рекордный пиковый онлайн\n\n"
            "Используйте кнопки меню ниже 👇",
            get_main_keyboard()
        )

    elif text in ["/online", "👥 Онлайн сейчас"]:
        s = get_summary_stats()
        peak = stats_data.get("peak_online", 0)
        peak_time = stats_data.get("peak_time", "-")
        
        v_text = ""
        if s["versions"]:
            v_text = "\n📦 <b>Версии:</b>\n"
            for v, cnt in sorted(s["versions"].items(), key=lambda x: -x[1]):
                percent = round((cnt / s["total"]) * 100) if s["total"] > 0 else 0
                v_text += f" • <code>{v}</code>: {cnt} чел. ({percent}%)\n"

        msg = (
            f"👥 <b>Онлайн прямо сейчас:</b> <code>{s['total']}</code> чел.\n\n"
            f"🎮 <b>Статус Valorant:</b>\n"
            f" • 🟢 Запущен: <b>{s['val_running']}</b> чел.\n"
            f"   ├ ⚔️ В матче: <b>{s['in_match']}</b>\n"
            f"   ├ 🎯 Выбор агента: <b>{s['in_pregame']}</b>\n"
            f"   └ 🏠 В лобби / меню: <b>{s['in_menu']}</b>\n"
            f" • ⚪ Не запущен: <b>{s['val_closed']}</b> чел.\n\n"
            f"🖱 <b>Активность за ПК:</b>\n"
            f" • 🟢 Активны: <b>{s['active_count']}</b> чел.\n"
            f" • 💤 АФК (мышь ≥ 15 мин): <b>{s['afk_count']}</b> чел.\n"
            f"{v_text}\n"
            f"🔥 <b>Рекордный пик:</b> <code>{peak}</code> чел. ({peak_time})\n"
            f"🌍 <b>Уникальных за всё время:</b> <code>{stats_data.get('total_unique', 0)}</code>"
        )
        return msg, get_main_keyboard()

    elif text in ["/users", "🎮 Статус пользователей"]:
        active = get_active_list()
        if not active:
            return "📭 В данный момент активных пользователей нет.", get_main_keyboard()

        now = time.time()
        lines = [f"🎮 <b>Активные пользователи ({len(active)}):</b>\n"]
        for idx, (cid, data) in enumerate(active, 1):
            short_id = cid[:8] + "..." if len(cid) > 8 else cid
            sec_ago = int(now - data.get("last_seen", now))
            
            # Статус игры
            if data.get("valorant"):
                phase = data.get("phase", "menu")
                if phase == "coregame":
                    game_str = "⚔️ В матче"
                elif phase == "pregame":
                    game_str = "🎯 Выбор агента"
                else:
                    game_str = "🏠 В лобби / меню"
            else:
                game_str = "❌ Выключен"

            # Статус АФК
            idle = data.get("idle_min", 0)
            if data.get("afk"):
                afk_str = f"💤 <b>АФК</b> ({idle} мин без движения)"
            else:
                afk_str = f"🟢 <b>Активен</b> ({idle} мин назад)"

            lines.append(
                f"<b>#{idx}</b> [<code>{short_id}</code>] (v{data.get('version', '?')})\n"
                f" • Игра: {game_str}\n"
                f" • Статус: {afk_str}\n"
                f" • Пинг: {sec_ago} сек назад\n"
            )

        return "\n".join(lines), get_main_keyboard()

    elif text in ["/peak", "🔥 Пиковый онлайн"]:
        peak = stats_data.get("peak_online", 0)
        peak_time = stats_data.get("peak_time", "Не зафиксирован")
        return (
            f"🔥 <b>Пиковый онлайн за всё время:</b>\n\n"
            f"🏆 Рекорд: <b>{peak}</b> пользователей одновременно\n"
            f"📅 Дата рекорда: <b>{peak_time}</b>",
            get_main_keyboard()
        )

    elif text in ["/stats", "📊 Полная статистика"]:
        s = get_summary_stats()
        peak = stats_data.get("peak_online", 0)
        total = stats_data.get("total_unique", 0)
        peak_time = stats_data.get("peak_time", "-")
        return (
            f"📊 <b>Сводная статистика RolsTracker:</b>\n\n"
            f"🟢 <b>Текущий онлайн:</b> {s['total']} чел.\n"
            f"🎮 <b>В игре Valorant:</b> {s['val_running']} чел.\n"
            f" • В матче: {s['in_match']}\n"
            f" • Выбор агента: {s['in_pregame']}\n"
            f" • В лобби: {s['in_menu']}\n"
            f" • Игра закрыта: {s['val_closed']}\n\n"
            f"🖱 <b>Активность за ПК:</b>\n"
            f" • Активны: {s['active_count']}\n"
            f" • АФК (≥15 мин): {s['afk_count']}\n\n"
            f"🔥 <b>Пик онлайна:</b> {peak} чел. ({peak_time})\n"
            f"👤 <b>Всего уникальных пользователей:</b> {total}\n"
            f"⏱ <b>Таймаут неактивности:</b> 3 минуты\n"
            f"🌐 <b>Хост сервера:</b> <code>de-bots5.h1cloud.net:{PORT}</code>",
            get_main_keyboard()
        )

    elif text == "🔄 Сбросить пик":
        old_peak = stats_data.get("peak_online", 0)
        stats_data["peak_online"] = get_current_online()
        stats_data["peak_time"] = datetime.now().strftime("%d.%m.%Y %H:%M:%S")
        save_stats()
        return f"✅ Рекорд онлайна сброшен (был {old_peak}, новый: {stats_data['peak_online']})", get_main_keyboard()

    else:
        return "❓ Неизвестная команда. Используйте кнопки меню.", get_main_keyboard()

async def telegram_polling_loop():
    """Фоновый цикл обработки сообщений Telegram"""
    global ADMIN_ID
    if not BOT_TOKEN:
        logging.warning("BOT_TOKEN не настроен. Бот не запущен, только HTTP сервер.")
        return

    offset = 0
    logging.info("Telegram polling запущен...")
    
    while True:
        try:
            url = f"https://api.telegram.org/bot{BOT_TOKEN}/getUpdates?offset={offset}&timeout=25"
            async with ClientSession() as session:
                async with session.get(url, timeout=35) as resp:
                    if resp.status == 200:
                        data = await resp.json()
                        for update in data.get("result", []):
                            offset = update["update_id"] + 1
                            message = update.get("message")
                            if not message:
                                continue

                            from_user = message.get("from", {})
                            user_id = from_user.get("id")
                            text = message.get("text", "")

                            # Автоматическая привязка первого написавшего пользователя как владельца
                            if ADMIN_ID == 0 and user_id:
                                ADMIN_ID = user_id
                                stats_data["admin_id"] = user_id
                                save_stats()
                                logging.info(f"ВЛАДЕЛЕЦ УСПЕШНО ПРИВЯЗАН! Telegram ID: {ADMIN_ID}")
                                await send_telegram_message(
                                    user_id,
                                    f"👑 <b>Вы успешно привязаны как единственный владелец бота!</b>\n"
                                    f"Ваш Telegram ID: <code>{user_id}</code>\n\n"
                                    f"Теперь бот работает в закрытом режиме только для вас."
                                )

                            # Проверка прав: игнорируем посторонних
                            if user_id != ADMIN_ID:
                                logging.warning(f"Попытка доступа от неизвестного пользователя ID: {user_id}")
                                await send_telegram_message(user_id, "⛔ Доступ запрещён. Этот бот приватный.")
                                continue

                            reply_text, keyboard = await handle_admin_command(text)
                            await send_telegram_message(user_id, reply_text, keyboard)
                    else:
                        logging.error(f"Polling HTTP {resp.status}")
                        await asyncio.sleep(5)
        except asyncio.CancelledError:
            break
        except Exception as e:
            logging.error(f"Ошибка polling: {e}")
            await asyncio.sleep(4)

# ==========================================
# ТОЧКА ВХОДА
# ==========================================
async def main():
    load_stats()
    
    app = web.Application()
    app.router.add_get("/", handle_index)
    app.router.add_get("/heartbeat", handle_heartbeat)
    app.router.add_post("/heartbeat", handle_heartbeat)

    runner = web.AppRunner(app)
    await runner.setup()
    site = web.TCPSite(runner, "0.0.0.0", PORT)
    await site.start()
    logging.info(f"HTTP сервер успешно запущен на порту {PORT}")

    # Запуск Telegram polling параллельно
    polling_task = asyncio.create_task(telegram_polling_loop())

    try:
        await asyncio.Event().wait()
    finally:
        polling_task.cancel()
        await runner.cleanup()

if __name__ == "__main__":
    try:
        asyncio.run(main())
    except (KeyboardInterrupt, SystemExit):
        save_stats()
        logging.info("Сервер остановлен.")
