#pragma once

#include <ftxui/component/component.hpp>
#include <ftxui/dom/elements.hpp>
#include <map>
#include <vector>
#include <string>
#include <algorithm>
#include <mutex>

#include "ftxui_render.hpp"

struct WeaponSkinInfo {
    std::string weaponUuid;
    std::string weaponName;
    std::string category;
    int categoryOrder = 0;
    int weaponOrder = 0;
    std::string skinUuid;
    std::string skinName;
    std::string chromaUuid;
    std::string chromaName;
    std::string fullName;
    bool isCustom = false;
    bool hasChromas = false;
};

struct PlayerWeaponLoadout {
    std::string puuid;
    std::map<std::string, WeaponSkinInfo> weapons;
    bool loaded = false;
    bool loading = false;
};

inline bool isKuronamiName(const std::string& skinName, const std::string& fullName) {
    std::string sLower = skinName;
    for (auto& c : sLower) c = tolower(c);
    std::string fLower = fullName;
    for (auto& c : fLower) c = tolower(c);
    return (sLower.find("kuronami") != std::string::npos ||
            fLower.find("kuronami") != std::string::npos ||
            skinName.find("Куронами") != std::string::npos ||
            skinName.find("куронами") != std::string::npos ||
            fullName.find("Куронами") != std::string::npos ||
            fullName.find("куронами") != std::string::npos);
}

inline bool checkKuronamiWeapon(const std::string& wName, const std::string& skinName, const std::string& fullName, std::string& outWeapon) {
    if (!isKuronamiName(skinName, fullName)) return false;
    std::string wLower = wName;
    for (auto& c : wLower) c = tolower(c);
    if (wLower.find("vandal") != std::string::npos || wName.find("Вандал") != std::string::npos) {
        outWeapon = "Вандал";
        return true;
    }
    if (wLower.find("phantom") != std::string::npos || wName.find("Фантом") != std::string::npos) {
        outWeapon = "Фантом";
        return true;
    }
    outWeapon = wName;
    return true;
}

inline bool isNocturnumName(const std::string& skinName, const std::string& fullName) {
    std::string sLower = skinName;
    for (auto& c : sLower) c = tolower(c);
    std::string fLower = fullName;
    for (auto& c : fLower) c = tolower(c);
    if (sLower.find("nocturnum") != std::string::npos || fLower.find("nocturnum") != std::string::npos) {
        return true;
    }
    if ((sLower.find("остри") != std::string::npos || fLower.find("остри") != std::string::npos ||
         skinName.find("Остри") != std::string::npos || fullName.find("Остри") != std::string::npos) &&
        (sLower.find("тьм") != std::string::npos || fLower.find("тьм") != std::string::npos ||
         skinName.find("тьм") != std::string::npos || fullName.find("тьм") != std::string::npos ||
         skinName.find("Тьм") != std::string::npos || fullName.find("Тьм") != std::string::npos)) {
        return true;
    }
    return false;
}

inline bool checkNocturnumWeapon(const std::string& wName, const std::string& skinName, const std::string& fullName, std::string& outWeapon) {
    if (!isNocturnumName(skinName, fullName)) return false;
    std::string wLower = wName;
    for (auto& c : wLower) c = tolower(c);
    if (wLower.find("phantom") != std::string::npos || wName.find("Фантом") != std::string::npos) {
        outWeapon = "Фантом";
        return true;
    }
    if (wLower.find("vandal") != std::string::npos || wName.find("Вандал") != std::string::npos) {
        outWeapon = "Вандал";
        return true;
    }
    if (wLower.find("classic") != std::string::npos || wName.find("Классик") != std::string::npos) {
        outWeapon = "Classic";
        return true;
    }
    if (wLower.find("marshal") != std::string::npos || wName.find("Маршал") != std::string::npos) {
        outWeapon = "Marshal";
        return true;
    }
    if (wLower.find("bulldog") != std::string::npos || wName.find("Бульдог") != std::string::npos) {
        outWeapon = "Bulldog";
        return true;
    }
    outWeapon = wName;
    return true;
}

inline bool isPrimordiumName(const std::string& skinName, const std::string& fullName) {
    std::string sLower = skinName;
    for (auto& c : sLower) c = tolower(c);
    std::string fLower = fullName;
    for (auto& c : fLower) c = tolower(c);
    if (sLower.find("primord") != std::string::npos || fLower.find("primord") != std::string::npos) {
        return true;
    }
    if (sLower.find("первоначал") != std::string::npos || fLower.find("первоначал") != std::string::npos ||
        skinName.find("Первоначал") != std::string::npos || fullName.find("Первоначал") != std::string::npos) {
        return true;
    }
    return false;
}

inline bool checkPrimordiumWeapon(const std::string& wName, const std::string& skinName, const std::string& fullName, std::string& outWeapon) {
    if (!isPrimordiumName(skinName, fullName)) return false;
    std::string wLower = wName;
    for (auto& c : wLower) c = tolower(c);
    if (wLower.find("vandal") != std::string::npos || wName.find("Вандал") != std::string::npos) {
        outWeapon = "Вандал";
        return true;
    }
    if (wLower.find("phantom") != std::string::npos || wName.find("Фантом") != std::string::npos) {
        outWeapon = "Фантом";
        return true;
    }
    if (wLower.find("spectre") != std::string::npos || wName.find("Спектр") != std::string::npos) {
        outWeapon = "Spectre";
        return true;
    }
    if (wLower.find("shorty") != std::string::npos || wName.find("Шорти") != std::string::npos) {
        outWeapon = "Shorty";
        return true;
    }
    if (wLower.find("melee") != std::string::npos || wName.find("Нож") != std::string::npos || wName.find("Клинк") != std::string::npos ||
        skinName.find("Клинки") != std::string::npos || fullName.find("Blades") != std::string::npos) {
        outWeapon = "Клинки";
        return true;
    }
    outWeapon = wName;
    return true;
}

inline bool isNeoFrontierName(const std::string& skinName, const std::string& fullName) {
    std::string sLower = skinName;
    for (auto& c : sLower) c = tolower(c);
    std::string fLower = fullName;
    for (auto& c : fLower) c = tolower(c);
    if (sLower.find("neo frontier") != std::string::npos || fLower.find("neo frontier") != std::string::npos ||
        sLower.find("neo_frontier") != std::string::npos || fLower.find("neo_frontier") != std::string::npos ||
        sLower.find("neofrontier") != std::string::npos || fLower.find("neofrontier") != std::string::npos) {
        return true;
    }
    if (sLower.find("фронтир") != std::string::npos || fLower.find("фронтир") != std::string::npos ||
        skinName.find("Фронтир") != std::string::npos || fullName.find("Фронтир") != std::string::npos ||
        skinName.find("фронтир") != std::string::npos || fullName.find("фронтир") != std::string::npos) {
        return true;
    }
    return false;
}

inline bool checkNeoFrontierWeapon(const std::string& wName, const std::string& skinName, const std::string& fullName, std::string& outWeapon) {
    if (!isNeoFrontierName(skinName, fullName)) return false;
    std::string wLower = wName;
    for (auto& c : wLower) c = tolower(c);
    if (wLower.find("sheriff") != std::string::npos || wName.find("Шериф") != std::string::npos) {
        outWeapon = "Шериф";
        return true;
    }
    if (wLower.find("marshal") != std::string::npos || wName.find("Маршал") != std::string::npos) {
        outWeapon = "Маршал";
        return true;
    }
    if (wLower.find("phantom") != std::string::npos || wName.find("Фантом") != std::string::npos) {
        outWeapon = "Фантом";
        return true;
    }
    if (wLower.find("odin") != std::string::npos || wName.find("Один") != std::string::npos) {
        outWeapon = "Один";
        return true;
    }
    if (wLower.find("melee") != std::string::npos || wName.find("Нож") != std::string::npos || 
        wName.find("Топор") != std::string::npos || skinName.find("Топор") != std::string::npos || 
        fullName.find("Axe") != std::string::npos) {
        outWeapon = "Топор";
        return true;
    }
    outWeapon = wName;
    return true;
}

extern std::map<std::string, PlayerWeaponLoadout> g_playerLoadouts;
extern std::recursive_mutex g_loadoutsMutex;
extern ftxui::Box g_tabSkinsBox;
extern ftxui::Box g_tabStatsBox;

inline ftxui::Element renderProfileTabs(PlayerProfileTab currentTab) {
    using namespace ftxui;
    
    Element skinsBtn;
    if (currentTab == PlayerProfileTab::SKINS) {
        skinsBtn = hbox({
            text(" [ * СКИНЫ ОРУЖИЯ (1/S) ] ") | bold | color(Color::CyanLight) | bgcolor(Color::RGB(15, 45, 60))
        }) | borderHeavy | reflect(g_tabSkinsBox);
    } else {
        skinsBtn = hbox({
            text(" [   СКИНЫ ОРУЖИЯ (1/S) ] ") | color(Color::GrayLight)
        }) | border | reflect(g_tabSkinsBox);
    }

    Element statsBtn;
    if (currentTab == PlayerProfileTab::STATS) {
        statsBtn = hbox({
            text(" [ * СТАТИСТИКА БОЯ (2/T) ] ") | bold | color(Color::CyanLight) | bgcolor(Color::RGB(15, 45, 60))
        }) | borderHeavy | reflect(g_tabStatsBox);
    } else {
        statsBtn = hbox({
            text(" [   СТАТИСТИКА БОЯ (2/T) ] ") | color(Color::GrayLight)
        }) | border | reflect(g_tabStatsBox);
    }

    return hbox({
        skinsBtn,
        text(" "),
        statsBtn
    });
}

inline ftxui::Element renderCategorySection(const std::string& title, ftxui::Color titleColor, const std::vector<WeaponSkinInfo>& weapons) {
    using namespace ftxui;
    Elements rows;

    rows.push_back(
        hbox({
            text("── " + title + " ") | color(titleColor) | bold,
            separator() | color(Color::RGB(55, 65, 75))
        })
    );

    for (const auto& w : weapons) {
        Color nameColor = w.isCustom ? Color::CyanLight : Color::GrayLight;
        Color skinColor = w.isCustom ? Color::YellowLight : Color::GrayDark;
        
        bool isKuro = isKuronamiName(w.skinName, w.fullName);
        bool isNoct = isNocturnumName(w.skinName, w.fullName);
        bool isPrim = isPrimordiumName(w.skinName, w.fullName);
        bool isNeo = isNeoFrontierName(w.skinName, w.fullName);
        if (isKuro) {
            skinColor = Color::CyanLight;
        } else if (isNoct) {
            skinColor = Color::MagentaLight;
        } else if (isPrim) {
            skinColor = Color::RedLight;
        } else if (isNeo) {
            skinColor = Color::YellowLight;
        }

        Element starIcon = (w.isCustom || isKuro || isNoct || isPrim || isNeo)
            ? (text("* ") | color(skinColor) | bold)
            : (text(". ") | color(Color::GrayDark));

        std::string dispSkin = w.skinName;
        if (dispSkin.empty() || !w.isCustom) {
            dispSkin = "Стандартный " + w.weaponName;
        }

        // If skin name starts with weapon name, strip it to prevent redundant repetition
        std::string wPrefix = w.weaponName + " ";
        if (dispSkin.rfind(wPrefix, 0) == 0) {
            dispSkin = dispSkin.substr(wPrefix.length());
        }

        std::replace(dispSkin.begin(), dispSkin.end(), '\n', ' ');

        // Safe truncation based on UTF-8 code point count
        if (utf8_length(dispSkin) > 28) {
            dispSkin = utf8_substr(dispSkin, 26) + "..";
        }

        Element skinText = text(dispSkin) | color(skinColor);
        if (w.isCustom || isKuro || isNoct || isPrim || isNeo) skinText = skinText | bold;
        if (isKuro) skinText = skinText | bgcolor(Color::RGB(15, 45, 65));
        else if (isNoct) skinText = skinText | bgcolor(Color::RGB(55, 10, 45));
        else if (isPrim) skinText = skinText | bgcolor(Color::RGB(65, 20, 10));

        // Display chroma (раскраска) for guns that have a custom skin
        Element chromaElement = text("");
        if (w.isCustom && !w.chromaName.empty()) {
            Color chromaColor = Color::CyanLight;
            std::string cLow = w.chromaName;
            for (auto& ch : cLow) ch = tolower(ch);

            if (w.chromaName == "Базовая") {
                chromaColor = Color::GrayLight;
            } else if (cLow.find("красн") != std::string::npos || cLow.find("red") != std::string::npos) {
                chromaColor = Color::RedLight;
            } else if (cLow.find("син") != std::string::npos || cLow.find("blue") != std::string::npos) {
                chromaColor = Color::BlueLight;
            } else if (cLow.find("зел") != std::string::npos || cLow.find("green") != std::string::npos) {
                chromaColor = Color::GreenLight;
            } else if (cLow.find("желт") != std::string::npos || cLow.find("золот") != std::string::npos || cLow.find("gold") != std::string::npos || cLow.find("yellow") != std::string::npos) {
                chromaColor = Color::YellowLight;
            } else if (cLow.find("фиол") != std::string::npos || cLow.find("пурпур") != std::string::npos || cLow.find("purple") != std::string::npos) {
                chromaColor = Color::MagentaLight;
            } else if (cLow.find("розов") != std::string::npos || cLow.find("pink") != std::string::npos) {
                chromaColor = Color::MagentaLight;
            } else if (cLow.find("оранж") != std::string::npos || cLow.find("orange") != std::string::npos) {
                chromaColor = Color::Gold1;
            } else if (cLow.find("черн") != std::string::npos || cLow.find("black") != std::string::npos || cLow.find("обсидиан") != std::string::npos) {
                chromaColor = Color::White;
            } else if (cLow.find("бел") != std::string::npos || cLow.find("white") != std::string::npos || cLow.find("серебр") != std::string::npos || cLow.find("silver") != std::string::npos) {
                chromaColor = Color::White;
            }

            chromaElement = hbox({
                text(" "),
                text("[" + w.chromaName + "]") | bold | color(chromaColor) | bgcolor(Color::RGB(22, 28, 38))
            });
        }

        bool isSelected = (g_selectedSkinWeaponUuid == w.weaponUuid);
        bool isHovered = g_selectedSkinWeaponUuid.empty() && g_skinRowBoxes.count(w.weaponUuid) && g_skinRowBoxes[w.weaponUuid].Contain(g_mouseX, g_mouseY);

        Element row = hbox({
            text(" " + w.weaponName) | color(nameColor) | bold | size(WIDTH, EQUAL, 10),
            starIcon,
            skinText,
            chromaElement,
            filler()
        }) | reflect(g_skinRowBoxes[w.weaponUuid]);

        if (isSelected) {
            row = row | bgcolor(Color::RGB(35, 55, 80)) | bold;
        } else if (isHovered && w.isCustom) {
            row = row | bgcolor(Color::RGB(25, 38, 55));
        }

        rows.push_back(row);
    }

    return vbox(std::move(rows));
}

inline ftxui::Element renderSkinDetailModal(const WeaponSkinInfo& w) {
    using namespace ftxui;

    std::string fullTitle = w.fullName;
    if (fullTitle.empty()) fullTitle = w.weaponName;

    std::string sName = w.skinName;
    if (sName.empty() || !w.isCustom) sName = "Стандартный " + w.weaponName;

    std::string cName = w.chromaName.empty() ? "Стандартная (без расцветок)" : w.chromaName;

    auto closeBtn = renderButton("✕ ЗАКРЫТЬ", g_skinModalCloseBox, Color::CyanLight, "skin_modal_close", g_mousePressed)
                  | reflect(g_skinModalCloseBox);

    auto card = vbox(Elements{
        hbox(Elements{
            text(" 🔍 ПОЛНОЕ НАЗВАНИЕ СКИНА ") | bold | color(Color::YellowLight),
            filler(),
            text("[ ESC / Клик — закрыть ] ") | color(Color::GrayLight)
        }),
        separator(),
        text(""),
        hbox(Elements{
            text("  ▸ Скин:      ") | bold | color(Color::GrayLight),
            text(sName) | bold | color(Color::CyanLight)
        }),
        text(""),
        hbox(Elements{
            text("  ▸ Расцветка: ") | bold | color(Color::GrayLight),
            text(cName) | bold | color(Color::GreenLight)
        }),
        text(""),
        separator(),
        text(""),
        closeBtn | center,
        text("")
    })
    | bgcolor(Color::Black)
    | clear_under
    | borderStyled(ftxui::DOUBLE, Color::Cyan)
    | bgcolor(Color::Black)
    | clear_under
    | size(WIDTH, GREATER_THAN, 55)
    | size(WIDTH, LESS_THAN, 75)
    | reflect(g_skinModalBox);

    return vbox(Elements{
        filler(),
        hbox(Elements{
            filler(),
            card,
            filler()
        }),
        filler()
    });
}

inline ftxui::Element renderPlayerSkins(const PlayerWeaponLoadout& loadout) {
    using namespace ftxui;

    auto backBtn = renderButton("Назад", g_backButtonBox, Color::CyanLight, "back", g_mousePressed) | reflect(g_backButtonBox);
    auto trackerBtn = renderButton("Открыть Tracker.gg", g_openTrackerBox, Color::GreenLight, "open_tracker", g_mousePressed) | reflect(g_openTrackerBox);

    // Group weapons into categories
    std::vector<WeaponSkinInfo> sidearms;
    std::vector<WeaponSkinInfo> smgs;
    std::vector<WeaponSkinInfo> shotguns;
    std::vector<WeaponSkinInfo> rifles;
    std::vector<WeaponSkinInfo> snipers;
    std::vector<WeaponSkinInfo> heavies;
    std::vector<WeaponSkinInfo> melee;

    int customCount = 0;
    int totalWeapons = 0;

    for (const auto& [_, w] : loadout.weapons) {
        totalWeapons++;
        if (w.isCustom) customCount++;

        if (w.categoryOrder == 1) sidearms.push_back(w);
        else if (w.categoryOrder == 2) smgs.push_back(w);
        else if (w.categoryOrder == 3) shotguns.push_back(w);
        else if (w.categoryOrder == 4) rifles.push_back(w);
        else if (w.categoryOrder == 5) snipers.push_back(w);
        else if (w.categoryOrder == 6) heavies.push_back(w);
        else if (w.categoryOrder == 7) melee.push_back(w);
        else rifles.push_back(w);
    }

    auto sortFn = [](const WeaponSkinInfo& a, const WeaponSkinInfo& b) {
        return a.weaponOrder < b.weaponOrder;
    };
    std::sort(sidearms.begin(), sidearms.end(), sortFn);
    std::sort(smgs.begin(), smgs.end(), sortFn);
    std::sort(shotguns.begin(), shotguns.end(), sortFn);
    std::sort(rifles.begin(), rifles.end(), sortFn);
    std::sort(snipers.begin(), snipers.end(), sortFn);
    std::sort(heavies.begin(), heavies.end(), sortFn);
    std::sort(melee.begin(), melee.end(), sortFn);

    std::string fullName = g_selectedPlayerInfo.gameName + (g_selectedPlayerInfo.tagLine.empty() ? "" : "#" + g_selectedPlayerInfo.tagLine);
    bool noSkins = (loadout.loaded && customCount == 0) || (g_selectedPlayerInfo.skinsLoaded && g_selectedPlayerInfo.customSkinCount == 0);
    ftxui::Color nameCol = noSkins ? Color::RedLight : Color::White;
    ftxui::Element nameTitle = text(fullName) | bold | color(nameCol);
    if (noSkins) {
        nameTitle = hbox(Elements{ nameTitle, text(" [СМУРФ]") | color(Color::RedLight) | bold });
    }
    if (g_selectedPlayerInfo.isMuted) {
        nameTitle = hbox(Elements{ nameTitle, text(" [В МУТЕ]") | color(Color::RedLight) | bold });
    }

    std::string pStatus;
    { std::lock_guard<std::mutex> lk(g_penaltiesMutex); pStatus = g_penaltiesStatus; }
    if (g_selectedPuuid == g_localPuuid && !pStatus.empty()) {
        nameTitle = vbox(Elements{ nameTitle, text(pStatus) | color(Color::RedLight) | bold });
    }

    RankDisplay curRank = formatRank(g_selectedPlayerInfo.rankTier, g_selectedPlayerInfo.rankRR, g_selectedPlayerInfo.peakRankTier, g_selectedPlayerInfo.peakRankRR);
    Color curRankCol = getRankColorFTX(g_selectedPlayerInfo.rankTier > 2 ? g_selectedPlayerInfo.rankTier : g_selectedPlayerInfo.peakRankTier);

    Element skinsBody;
    if (!loadout.loaded && loadout.weapons.empty()) {
        skinsBody = vbox(Elements{
            text(""),
            text(" Загрузка скинов игрока... ") | color(Color::CyanLight) | bold | center,
            text(" (Данные обновляются автоматически без перезапуска) ") | color(Color::GrayLight) | center,
            text("")
        }) | border;
    } else {
        auto leftCol = vbox(Elements{
            renderCategorySection("ПИСТОЛЕТЫ", Color::Cyan, sidearms),
            text(""),
            renderCategorySection("ПИСТОЛЕТЫ-ПУЛЕМЁТЫ", Color::MagentaLight, smgs),
            text(""),
            renderCategorySection("ДРОБОВИКИ", Color::RedLight, shotguns),
        }) | border | flex;

        auto rightCol = vbox(Elements{
            renderCategorySection("ВИНТОВКИ", Color::GreenLight, rifles),
            text(""),
            renderCategorySection("СНАЙПЕРСКИЕ ВИНТОВКИ", Color::BlueLight, snipers),
            text(""),
            renderCategorySection("ПУЛЕМЕТЫ", Color::Yellow, heavies),
            text(""),
            renderCategorySection("ХОЛОДНОЕ ОРУЖИЕ", Color::Gold1, melee),
        }) | border | flex;

        skinsBody = hbox(Elements{
            leftCol,
            separator(),
            rightCol
        });
    }

    const WeaponSkinInfo* selWsi = nullptr;
    if (!g_selectedSkinWeaponUuid.empty()) {
        for (const auto& [_, w] : loadout.weapons) {
            if (w.weaponUuid == g_selectedSkinWeaponUuid) {
                selWsi = &w;
                break;
            }
        }
    }

    Element selectedBar = text("");
    if (selWsi) {
        selectedBar = hbox(Elements{
            text(" ▸ Выбран скин: ") | bold | color(Color::CyanLight),
            text(selWsi->fullName) | bold | color(Color::YellowLight),
            text(" (кликните ещё раз или нажмите ESC чтобы закрыть)") | color(Color::GrayLight)
        }) | center | borderStyled(ROUNDED, Color::Cyan) | bgcolor(Color::RGB(15, 25, 35));
    }

    auto headerBox = vbox(Elements{
        hbox(Elements{
            text(" Игрок: ") | bold | color(Color::GrayLight),
            nameTitle,
            text("  [ " + curRank.name + " ]") | bold | color(curRankCol),
            filler(),
            text(" [ КОЛЛЕКЦИЯ СКИНОВ В ИГРЕ ] ") | bold | color(Color::CyanLight) | border
        }),
        separator(),
        hbox(Elements{
            renderProfileTabs(PlayerProfileTab::SKINS),
            filler(),
            g_selectedPlayerInfo.hasKuronami
                ? (hbox(Elements{ text(" [ КУРОНАМИ: " + (g_selectedPlayerInfo.kuronamiWeapon.empty() ? "ВАНДАЛ/ФАНТОМ" : g_selectedPlayerInfo.kuronamiWeapon) + " ] ") | bold | color(Color::CyanLight) | bgcolor(Color::RGB(15, 45, 65)), text(" ") }))
                : text(""),
            g_selectedPlayerInfo.hasNocturnum
                ? (hbox(Elements{ text(" [ ОСТРИЁ ТЬМЫ: " + (g_selectedPlayerInfo.nocturnumWeapon.empty() ? "ФАНТОМ" : g_selectedPlayerInfo.nocturnumWeapon) + " ] ") | bold | color(Color::MagentaLight) | bgcolor(Color::RGB(55, 10, 45)), text(" ") }))
                : text(""),
            g_selectedPlayerInfo.hasPrimordium
                ? (hbox(Elements{ text(" [ ПЕРВОНАЧАЛО: " + (g_selectedPlayerInfo.primordiumWeapon.empty() ? "ВАНДАЛ/ФАНТОМ" : g_selectedPlayerInfo.primordiumWeapon) + " ] ") | bold | color(Color::RedLight) | bgcolor(Color::RGB(65, 20, 10)), text(" ") }))
                : text(""),
            g_selectedPlayerInfo.hasNeoFrontier
                ? (hbox(Elements{ text(" [ НОВЫЙ ФРОНТИР: " + (g_selectedPlayerInfo.neoFrontierWeapon.empty() ? "ШЕРИФ/МАРШАЛ" : g_selectedPlayerInfo.neoFrontierWeapon) + " ] ") | bold | color(Color::YellowLight) | bgcolor(Color::RGB(50, 35, 10)), text(" ") }))
                : text(""),

            text(" Особых скинов: " + std::to_string(customCount) + " из " + std::to_string(std::min(19, std::max(19, totalWeapons))) + " ") | color((loadout.loaded && customCount <= 2) ? Color::RedLight : Color::YellowLight) | bold
        })
    });

    Elements bottomArea;
    bottomArea.push_back(hbox(Elements{
        backBtn,
        text("   "),
        trackerBtn,
        text("   "),
        renderButton(g_agentFixed ? "Сменить агента" : "Выбрать агента", g_pickAgentBtnBox, Color::GreenLight, "pick_agent_open", g_mousePressed) | reflect(g_pickAgentBtnBox),
        text("   "),
        renderButton("🔄 Перезапуск", g_restartBtnBox, Color::RedLight, "restart_open", g_mousePressed) | reflect(g_restartBtnBox)
    }) | center);

    auto contentBox = vbox(Elements{
        headerBox,
        separator(),
        skinsBody,
        separator(),
        vbox(std::move(bottomArea))
    }) | border;

    Element rootElement = vbox(Elements{
        contentBox | size(WIDTH, GREATER_THAN, 80) | size(WIDTH, LESS_THAN, 110) | center
    });

    if (selWsi) {
        return dbox(Elements{
            rootElement,
            renderSkinDetailModal(*selWsi)
        });
    }

    return rootElement;
}
