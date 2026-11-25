#include <windows.h>
#include <winhttp.h>
#include <iostream>
#include <fstream>
#include <string>
#include <vector>
#include <conio.h>

#pragma comment(lib, "winhttp.lib")

void setConsoleColor(WORD color) {
    HANDLE hConsole = GetStdHandle(STD_OUTPUT_HANDLE);
    SetConsoleTextAttribute(hConsole, color);
}

void clearScreen() {
    HANDLE hConsole = GetStdHandle(STD_OUTPUT_HANDLE);
    COORD coordScreen = { 0, 0 };
    DWORD cCharsWritten;
    CONSOLE_SCREEN_BUFFER_INFO csbi;
    DWORD dwConSize;

    if (!GetConsoleScreenBufferInfo(hConsole, &csbi)) return;
    dwConSize = csbi.dwSize.X * csbi.dwSize.Y;
    FillConsoleOutputCharacter(hConsole, (TCHAR)' ', dwConSize, coordScreen, &cCharsWritten);
    GetConsoleScreenBufferInfo(hConsole, &csbi);
    FillConsoleOutputAttribute(hConsole, csbi.wAttributes, dwConSize, coordScreen, &cCharsWritten);
    SetConsoleCursorPosition(hConsole, coordScreen);
}

void showCursor(bool show) {
    HANDLE hConsole = GetStdHandle(STD_OUTPUT_HANDLE);
    CONSOLE_CURSOR_INFO cursorInfo;
    GetConsoleCursorInfo(hConsole, &cursorInfo);
    cursorInfo.bVisible = show ? TRUE : FALSE;
    SetConsoleCursorInfo(hConsole, &cursorInfo);
}

std::wstring getExeDirW() {
    wchar_t buf[MAX_PATH];
    DWORD len = GetModuleFileNameW(NULL, buf, MAX_PATH);
    std::wstring s(buf, len);
    size_t pos = s.find_last_of(L"\\/");
    if (pos != std::wstring::npos) return s.substr(0, pos);
    return L".";
}

bool fileExistsW(const std::wstring& path) {
    DWORD attr = GetFileAttributesW(path.c_str());
    return (attr != INVALID_FILE_ATTRIBUTES && !(attr & FILE_ATTRIBUTE_DIRECTORY));
}

bool downloadFileWinHttp(const std::wstring& initialUrl, const std::wstring& outPath) {
    std::wstring currentUrl = initialUrl;
    for (int redir = 0; redir < 6; ++redir) {
        URL_COMPONENTS uc = {};
        uc.dwStructSize = sizeof(uc);
        wchar_t hostBuf[256] = {};
        wchar_t pathBuf[2048] = {};
        uc.lpszHostName = hostBuf;
        uc.dwHostNameLength = 256;
        uc.lpszUrlPath = pathBuf;
        uc.dwUrlPathLength = 2048;

        if (!WinHttpCrackUrl(currentUrl.c_str(), (DWORD)currentUrl.length(), 0, &uc)) {
            return false;
        }

        HINTERNET hSession = WinHttpOpen(L"RolsTracker-Launcher/1.0", WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, WINHTTP_NO_PROXY_NAME, WINHTTP_NO_PROXY_BYPASS, 0);
        if (!hSession) return false;
        WinHttpSetTimeouts(hSession, 10000, 15000, 15000, 120000);

        HINTERNET hConnect = WinHttpConnect(hSession, hostBuf, uc.nPort, 0);
        if (!hConnect) { WinHttpCloseHandle(hSession); return false; }

        DWORD flags = (uc.nScheme == INTERNET_SCHEME_HTTPS) ? WINHTTP_FLAG_SECURE : 0;
        HINTERNET hRequest = WinHttpOpenRequest(hConnect, L"GET", pathBuf, NULL, WINHTTP_NO_REFERER, WINHTTP_DEFAULT_ACCEPT_TYPES, flags);
        if (!hRequest) { WinHttpCloseHandle(hConnect); WinHttpCloseHandle(hSession); return false; }

        BOOL ok = WinHttpSendRequest(hRequest, WINHTTP_NO_ADDITIONAL_HEADERS, 0, WINHTTP_NO_REQUEST_DATA, 0, 0, 0);
        if (ok) ok = WinHttpReceiveResponse(hRequest, NULL);
        if (!ok) {
            WinHttpCloseHandle(hRequest);
            WinHttpCloseHandle(hConnect);
            WinHttpCloseHandle(hSession);
            return false;
        }

        DWORD statusCode = 0;
        DWORD dwSize = sizeof(statusCode);
        WinHttpQueryHeaders(hRequest, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_HEADER_NAME_BY_INDEX, &statusCode, &dwSize, WINHTTP_NO_HEADER_INDEX);

        if (statusCode == 301 || statusCode == 302 || statusCode == 307 || statusCode == 308) {
            DWORD locSize = 0;
            WinHttpQueryHeaders(hRequest, WINHTTP_QUERY_LOCATION, WINHTTP_HEADER_NAME_BY_INDEX, NULL, &locSize, WINHTTP_NO_HEADER_INDEX);
            if (GetLastError() == ERROR_INSUFFICIENT_BUFFER && locSize > 0) {
                std::vector<wchar_t> locBuf(locSize / sizeof(wchar_t) + 1);
                if (WinHttpQueryHeaders(hRequest, WINHTTP_QUERY_LOCATION, WINHTTP_HEADER_NAME_BY_INDEX, locBuf.data(), &locSize, WINHTTP_NO_HEADER_INDEX)) {
                    currentUrl = locBuf.data();
                    WinHttpCloseHandle(hRequest);
                    WinHttpCloseHandle(hConnect);
                    WinHttpCloseHandle(hSession);
                    continue;
                }
            }
            WinHttpCloseHandle(hRequest);
            WinHttpCloseHandle(hConnect);
            WinHttpCloseHandle(hSession);
            return false;
        }

        if (statusCode != 200) {
            WinHttpCloseHandle(hRequest);
            WinHttpCloseHandle(hConnect);
            WinHttpCloseHandle(hSession);
            return false;
        }

        DWORD contentLength = 0;
        DWORD lenSize = sizeof(contentLength);
        bool hasLen = WinHttpQueryHeaders(hRequest, WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_HEADER_NAME_BY_INDEX, &contentLength, &lenSize, WINHTTP_NO_HEADER_INDEX);

        std::wstring tmpPath = outPath + L".part";
        std::ofstream ofs(tmpPath, std::ios::binary);
        if (!ofs.is_open()) {
            WinHttpCloseHandle(hRequest);
            WinHttpCloseHandle(hConnect);
            WinHttpCloseHandle(hSession);
            return false;
        }

        std::vector<char> buf(65536);
        DWORD downloaded = 0;
        DWORD totalRead = 0;
        int lastPct = -1;
        while (WinHttpReadData(hRequest, buf.data(), (DWORD)buf.size(), &downloaded) && downloaded > 0) {
            ofs.write(buf.data(), downloaded);
            totalRead += downloaded;
            if (hasLen && contentLength > 0) {
                int pct = (int)((totalRead * 100ULL) / contentLength);
                if (pct != lastPct) {
                    lastPct = pct;
                    std::cout << "\r  Скачивание: " << pct << "% (" << (totalRead / 1024) << " / " << (contentLength / 1024) << " КБ)   " << std::flush;
                }
            } else {
                std::cout << "\r  Скачано: " << (totalRead / 1024) << " КБ...   " << std::flush;
            }
        }
        std::cout << "\n";
        ofs.close();

        WinHttpCloseHandle(hRequest);
        WinHttpCloseHandle(hConnect);
        WinHttpCloseHandle(hSession);

        if (totalRead < 100000) {
            DeleteFileW(tmpPath.c_str());
            return false;
        }
        DeleteFileW(outPath.c_str());
        MoveFileW(tmpPath.c_str(), outPath.c_str());
        return true;
    }
    return false;
}

bool ensureEngineExists(const std::wstring& exeDir, const std::wstring& exeName) {
    std::wstring fullPath = exeDir + L"\\" + exeName;
    if (fileExistsW(fullPath)) return true;

    setConsoleColor(14);
    std::wcout << L"\n  [!] Файл " << exeName << L" не найден рядом с лаунчером.\n";
    std::wcout << L"  [*] Автоматическая загрузка с GitHub Releases...\n\n";
    setConsoleColor(7);

    std::wstring directUrl = L"https://github.com/Rolsikkk/RolsTraker/releases/latest/download/" + exeName;
    if (downloadFileWinHttp(directUrl, fullPath) && fileExistsW(fullPath)) {
        setConsoleColor(10);
        std::wcout << L"  [OK] " << exeName << L" успешно скачан!\n";
        setConsoleColor(7);
        Sleep(600);
        return true;
    }

    // Fallback: download RolsTracker.zip and extract
    std::wstring zipPath = exeDir + L"\\RolsTracker_pkg.zip";
    std::wstring zipUrl = L"https://github.com/Rolsikkk/RolsTraker/releases/latest/download/RolsTracker.zip";
    if (downloadFileWinHttp(zipUrl, zipPath)) {
        std::wcout << L"  [*] Распаковка архива...\n";
        std::wstring psCmd = L"powershell.exe -NoProfile -WindowStyle Hidden -Command \"Expand-Archive -Path '" + zipPath + L"' -DestinationPath '" + exeDir + L"' -Force\"";
        STARTUPINFOW si = { sizeof(si) };
        PROCESS_INFORMATION pi = {};
        if (CreateProcessW(NULL, &psCmd[0], NULL, NULL, FALSE, CREATE_NO_WINDOW, NULL, NULL, &si, &pi)) {
            WaitForSingleObject(pi.hProcess, 30000);
            CloseHandle(pi.hProcess);
            CloseHandle(pi.hThread);
        }
        DeleteFileW(zipPath.c_str());
        if (fileExistsW(fullPath)) {
            setConsoleColor(10);
            std::wcout << L"  [OK] Распаковано!\n";
            setConsoleColor(7);
            Sleep(600);
            return true;
        }
    }

    return false;
}

int launchProcess(const std::wstring& exeName, const std::wstring& args) {
    std::wstring exeDir = getExeDirW();
    if (!ensureEngineExists(exeDir, exeName)) {
        setConsoleColor(12);
        std::wcout << L"\n[Ошибка] Не удалось найти или скачать " << exeName << L"\n";
        setConsoleColor(7);
        system("pause");
        return 1;
    }

    std::wstring fullPath = exeDir + L"\\" + exeName;
    STARTUPINFOW si;
    PROCESS_INFORMATION pi;
    ZeroMemory(&si, sizeof(si));
    si.cb = sizeof(si);
    ZeroMemory(&pi, sizeof(pi));

    std::wstring cmdLine = L"\"" + fullPath + L"\" " + args;

    if (!CreateProcessW(
        NULL,
        &cmdLine[0],
        NULL,
        NULL,
        TRUE,
        0,
        NULL,
        exeDir.c_str(),
        &si,
        &pi
    )) {
        setConsoleColor(12);
        std::wcout << L"\n[Ошибка] Не удалось запустить " << exeName << L" (Код: " << GetLastError() << L")\n";
        setConsoleColor(7);
        system("pause");
        return 1;
    }

    WaitForSingleObject(pi.hProcess, INFINITE);

    DWORD exitCode = 0;
    GetExitCodeProcess(pi.hProcess, &exitCode);

    CloseHandle(pi.hProcess);
    CloseHandle(pi.hThread);

    return (int)exitCode;
}

int main(int argc, char* argv[]) {
    SetConsoleOutputCP(CP_UTF8);
    SetConsoleCP(CP_UTF8);
    SetConsoleTitleA("RolsTracker Launcher 🎯");

    for (int i = 1; i < argc; ++i) {
        std::string arg = argv[i];
        if (arg == "--cpp" || arg == "-c") {
            return launchProcess(L"RolsTracker_cpp.exe", L"");
        }
        if (arg == "--rust" || arg == "-r") {
            return launchProcess(L"RolsTracker_rust.exe", L"");
        }
    }

    int selected = 1; // 0 for C++, 1 for Rust
    bool running = true;
    showCursor(false);

    while (running) {
        clearScreen();
        std::cout << "\n";
        setConsoleColor(11);
        std::cout << "  ╔═══════════════════════════════════════════════════════════════════════╗\n";
        std::cout << "  ║                        🎯 ROLSTRACKER LAUNCHER                        ║\n";
        std::cout << "  ╠═══════════════════════════════════════════════════════════════════════╣\n";
        std::cout << "  ║                                                                       ║\n";
        std::cout << "  ║   Выберите версию для запуска / Select engine to start:               ║\n";
        std::cout << "  ║                                                                       ║\n";

        if (selected == 0) {
            std::cout << "  ║   ";
            setConsoleColor(240);
            std::cout << " ▶ [1] C++ Версия  (Classic - FTXUI, WinHTTP)                      ";
            setConsoleColor(11);
            std::cout << "   ║\n";
        } else {
            std::cout << "  ║     ";
            setConsoleColor(15);
            std::cout << "  [1] C++ Версия  (Classic - FTXUI, WinHTTP)                      ";
            setConsoleColor(11);
            std::cout << "   ║\n";
        }

        std::cout << "  ║                                                                       ║\n";

        if (selected == 1) {
            std::cout << "  ║   ";
            setConsoleColor(240);
            std::cout << " ▶ [2] Rust Версия (Modern  - Ratatui, Tokio, Reqwest)           ";
            setConsoleColor(11);
            std::cout << "   ║\n";
        } else {
            std::cout << "  ║     ";
            setConsoleColor(15);
            std::cout << "  [2] Rust Версия (Modern  - Ratatui, Tokio, Reqwest)           ";
            setConsoleColor(11);
            std::cout << "   ║\n";
        }

        std::cout << "  ║                                                                       ║\n";
        std::cout << "  ║───────────────────────────────────────────────────────────────────────║\n";
        std::cout << "  ║  [1/2] - быстрый выбор    [↑ / ↓] - навигация    [Enter] - запуск     ║\n";
        std::cout << "  ║  [Esc / Q] - выход                                                    ║\n";
        std::cout << "  ╚═══════════════════════════════════════════════════════════════════════╝\n";
        setConsoleColor(7);

        int ch = _getch();
        if (ch == 224) {
            int arrow = _getch();
            if (arrow == 72) {
                selected = (selected == 0) ? 1 : 0;
            } else if (arrow == 80) {
                selected = (selected == 1) ? 0 : 1;
            }
        } else if (ch == '1') {
            selected = 0;
            break;
        } else if (ch == '2') {
            selected = 1;
            break;
        } else if (ch == 13) {
            break;
        } else if (ch == 27 || ch == 'q' || ch == 'Q') {
            showCursor(true);
            return 0;
        }
    }

    showCursor(true);
    clearScreen();

    if (selected == 0) {
        return launchProcess(L"RolsTracker_cpp.exe", L"");
    } else {
        return launchProcess(L"RolsTracker_rust.exe", L"");
    }
}
