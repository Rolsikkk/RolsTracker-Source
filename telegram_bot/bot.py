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
# ХРАНИЛИЩЕ ОНЛАЙНА И БАНОВ
# ==========================================
active_clients = {}
stats_data = {
    "admin_id": 0,
    "peak_online": 0,
    "peak_time": "Не зафиксирован",
    "total_unique": 0,
    "all_time_ids": [],
    "banned_devices": {}  # tpm/client_id -> dict(reason, banned_at, auto, ip, client_id)
}

def load_stats():
    global stats_data, ADMIN_ID
    if os.path.exists(STATS_FILE):
        try:
            with open(STATS_FILE, "r", encoding="utf-8") as f:
                stats_data = json.load(f)
                if "banned_devices" not in stats_data:
                    stats_data["banned_devices"] = {}
                saved_admin = stats_data.get("admin_id", 0)
                if saved_admin and ADMIN_ID == 0:
                    ADMIN_ID = saved_admin
                logging.info(f"Статистика загружена. Пик: {stats_data.get('peak_online', 0)} | Забанено устройств: {len(stats_data.get('banned_devices', {}))}")
        except Exception as e:
            logging.error(f"Ошибка загрузки stats.json: {e}")

def save_stats():
    try:
        with open(STATS_FILE, "w", encoding="utf-8") as f:
            json.dump(stats_data, f, ensure_ascii=False, indent=2)
    except Exception as e:
        logging.error(f"Ошибка сохранения stats.json: {e}")

def get_active_list(timeout_sec=180):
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
# HTTP ОБРАБОТЧИКИ (HEARTBEAT & БАН-СИСТЕМА)
# ==========================================
async def handle_heartbeat(request):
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
    reason = params.get("reason", "Попытка отладки или взлома программы")
    
    idle_str = params.get("idle", "0")
    try:
        idle_min = int(idle_str)
    except Exception:
        idle_min = 0

    phase = params.get("phase", "closed")
    client_ip = request.remote or "unknown"

    banned = stats_data.setdefault("banned_devices", {})

    # Проверка: не находится ли устройство в бане по TPM или Client ID
    if (tpm_id and tpm_id in banned) or (client_id in banned):
        ban_info = banned.get(tpm_id) or banned.get(client_id, {})
        logging.warning(f"Заблокированное устройство попыталось войти: TPM={tpm_id}, ClientID={client_id}")
        return web.json_response({
            "status": "banned",
            "reason": ban_info.get("reason", "Устройство заблокировано администратором"),
            "time": int(time.time())
        }, status=403)

    # Проверка: если клиент сообщил о попытке взлома/отладчике -> АВТО-БАН
    if hack:
        ban_rec = {
            "reason": f"АВТО-БАН: {reason}",
            "banned_at": datetime.now().strftime("%d.%m.%Y %H:%M:%S"),
            "auto": True,
            "ip": client_ip,
            "client_id": client_id
        }
        if tpm_id:
            banned[tpm_id] = ban_rec
        if client_id and client_id != "unknown":
            banned[client_id] = ban_rec
        save_stats()
        
        logging.critical(f"🚨 АВТО-БАН СРАБОТАЛ! TPM: {tpm_id}, ID: {client_id}, Причина: {reason}")
        if ADMIN_ID:
            asyncio.create_task(send_telegram_message(
                ADMIN_ID,
                f"🚨 <b>ОБНАРУЖЕНА ПОПЫТКА ВЗЛОМА!</b>\n\n"
                f"🛡 <b>Устройство навсегда заблокировано в аппаратном TPM!</b>\n\n"
                f"🔑 <b>TPM HWID:</b> <code>{tpm_id if tpm_id else 'N/A'}</code>\n"
                f"👤 <b>ID:</b> <code>{client_id}</code>\n"
                f"⚠️ <b>Причина:</b> {reason}\n"
                f"🌐 <b>IP:</b> {client_ip}"
            ))
        return web.json_response({
            "status": "banned",
            "reason": f"АВТО-БАН: {reason}",
            "time": int(time.time())
        }, status=403)

    # Нормальный клиент
    if client_id and client_id != "unknown":
        now = time.time()
        active_clients[client_id] = {
            "last_seen": now,
            "tpm": tpm_id,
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
    banned_count = len(stats_data.get("banned_devices", {}))
    return web.Response(
        text=(
            f"RolsTracker Telemetry & TPM Security Server OK.\n"
            f"Current Online: {s['total']} | Peak: {stats_data.get('peak_online', 0)}\n"
            f"Valorant Running: {s['val_running']} | Closed: {s['val_closed']}\n"
            f"Active: {s['active_count']} | AFK: {s['afk_count']}\n"
            f"Banned Devices (TPM): {banned_count}\n"
        ),
        content_type="text/plain; charset=utf-8"
    )

# ==========================================
# TELEGRAM БОТ API & КОМАНДЫ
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
            [{"text": "🛡 Чёрный список"}, {"text": "🔥 Пиковый онлайн"}],
            [{"text": "📊 Полная статистика"}, {"text": "🔄 Сбросить пик"}]
        ],
        "resize_keyboard": True
    }

async def handle_admin_command(text):
    text = text.strip()
    banned = stats_data.setdefault("banned_devices", {})
    
    if text == "/start":
        return (
            "👋 <b>Добро пожаловать в панель мониторинга и защиты RolsTracker!</b>\n\n"
            "🔐 <b>Аппаратная привязка TPM 2.0</b>:\n"
            "Каждое устройство классифицируется по уникальному аппаратному ключу TPM.\n\n"
            "🛡 <b>Защита от взлома</b>:\n"
            "• Авто-бан при обнаружении отладчиков (x64dbg, Cheat Engine и др.)\n"
            "• Ручной бан нарушителей по ключу TPM командой <code>/ban &lt;ключ&gt; [причина]</code>\n"
            "• Разбан командой <code>/unban &lt;ключ&gt;</code>\n\n"
            "Используйте кнопки меню ниже 👇",
            get_main_keyboard()
        )

    elif text in ["/online", "👥 Онлайн сейчас"]:
        s = get_summary_stats()
        peak = stats_data.get("peak_online", 0)
        peak_time = stats_data.get("peak_time", "-")
        banned_cnt = len(banned)
        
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
            f"   └ 🏠 В лобби: <b>{s['in_menu']}</b>\n"
            f" • ⚪ Не запущен: <b>{s['val_closed']}</b> чел.\n\n"
            f"🖱 <b>Активность за ПК:</b>\n"
            f" • 🟢 Активны: <b>{s['active_count']}</b> чел.\n"
            f" • 💤 АФК (мышь ≥ 15 мин): <b>{s['afk_count']}</b> чел.\n"
            f"{v_text}\n"
            f"🛡 <b>Заблокировано устройств:</b> <code>{banned_cnt}</code>\n"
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
            tpm = data.get("tpm", "")
            short_tpm = tpm[:16] + "..." if len(tpm) > 16 else (tpm if tpm else "N/A")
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
                afk_str = f"💤 <b>АФК</b> ({idle} мин)"
            else:
                afk_str = f"🟢 <b>Активен</b> ({idle} мин)"

            lines.append(
                f"<b>#{idx}</b> [<code>{short_id}</code>] (v{data.get('version', '?')})\n"
                f" • 🔐 <b>TPM:</b> <code>{tpm if tpm else 'N/A'}</code>\n"
                f" • Игра: {game_str}\n"
                f" • Статус: {afk_str}\n"
                f" • Пинг: {sec_ago} сек назад\n"
                f" • Забанить: <code>/ban {tpm if tpm else cid}</code>\n"
            )

        return "\n".join(lines), get_main_keyboard()

    elif text.startswith("/ban"):
        parts = text.split(maxsplit=2)
        if len(parts) < 2:
            return "⚠️ Формат команды: <code>/ban &lt;TPM_HWID или ID&gt; [причина]</code>", get_main_keyboard()
        
        target = parts[1].strip()
        reason = parts[2].strip() if len(parts) > 2 else "Заблокировано администратором"
        
        banned[target] = {
            "reason": reason,
            "banned_at": datetime.now().strftime("%d.%m.%Y %H:%M:%S"),
            "auto": False
        }
        save_stats()
        return (
            f"⛔ <b>Устройство успешно заблокировано!</b>\n\n"
            f"🔑 <b>Ключ/ID:</b> <code>{target}</code>\n"
            f"📝 <b>Причина:</b> {reason}\n\n"
            f"При следующем запуске или heartbeat клиент будет принудительно закрыт с сообщением о блокировке.",
            get_main_keyboard()
        )

    elif text.startswith("/unban"):
        parts = text.split(maxsplit=1)
        if len(parts) < 2:
            return "⚠️ Формат команды: <code>/unban &lt;TPM_HWID или ID&gt;</code>", get_main_keyboard()
        
        target = parts[1].strip()
        if target in banned:
            del banned[target]
            save_stats()
            return f"✅ <b>Устройство успешно разблокировано:</b> <code>{target}</code>", get_main_keyboard()
        else:
            return f"❓ Ключ/ID <code>{target}</code> не найден в списке забаненных.", get_main_keyboard()

    elif text in ["/banned", "🛡 Чёрный список"]:
        if not banned:
            return "🛡 <b>Чёрный список пуст.</b> Заблокированных устройств нет.", get_main_keyboard()

        lines = [f"🛡 <b>Список заблокированных устройств ({len(banned)}):</b>\n"]
        for idx, (target, info) in enumerate(banned.items(), 1):
            short_k = target[:16] + "..." if len(target) > 16 else target
            reason = info.get("reason", "Заблокировано")
            date = info.get("banned_at", "-")
            auto_str = " (Авто-бан)" if info.get("auto") else ""
            lines.append(
                f"<b>#{idx}</b> <code>{target}</code>{auto_str}\n"
                f" • Причина: {reason}\n"
                f" • Дата: {date}\n"
                f" • Разбан: <code>/unban {target}</code>\n"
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
        banned_cnt = len(banned)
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
            f"🛡 <b>Забанено устройств (TPM):</b> {banned_cnt}\n"
            f"🔥 <b>Пик онлайна:</b> {peak} чел. ({peak_time})\n"
            f"👤 <b>Всего уникальных установок:</b> {total}\n"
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
