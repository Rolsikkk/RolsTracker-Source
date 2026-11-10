#include <windows.h>
#include <iostream>
#include <string>
#include <conio.h>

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

int launchProcess(const std::wstring& exePath, const std::wstring& args) {
    STARTUPINFOW si;
    PROCESS_INFORMATION pi;
    ZeroMemory(&si, sizeof(si));
    si.cb = sizeof(si);
    ZeroMemory(&pi, sizeof(pi));

    std::wstring cmdLine = L"\"" + exePath + L"\" " + args;

    wchar_t currentDir[MAX_PATH];
    GetCurrentDirectoryW(MAX_PATH, currentDir);

    if (!CreateProcessW(
        NULL,
        &cmdLine[0],
        NULL,
        NULL,
        TRUE,
        0,
        NULL,
        currentDir,
        &si,
        &pi
    )) {
        setConsoleColor(12);
        std::wcout << L"\n[Ошибка] Не удалось запустить " << exePath << L" (Код: " << GetLastError() << L")\n";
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

    // Check fast CLI flags
    for (int i = 1; i < argc; ++i) {
        std::string arg = argv[i];
        if (arg == "--cpp" || arg == "-c") {
            return launchProcess(L"RolsTracker_cpp.exe", L"");
        }
        if (arg == "--rust" || arg == "-r") {
            return launchProcess(L"RolsTracker_rust.exe", L"");
        }
    }

    int selected = 1; // 0 for C++, 1 for Rust (default to Rust modern)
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

        // Option 0: C++
        if (selected == 0) {
            std::cout << "  ║   ";
            setConsoleColor(240); // Inverted white on dark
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

        // Option 1: Rust
        if (selected == 1) {
            std::cout << "  ║   ";
            setConsoleColor(240); // Inverted white on dark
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
        if (ch == 224) { // Arrow keys
            int arrow = _getch();
            if (arrow == 72) { // Up
                selected = (selected == 0) ? 1 : 0;
            } else if (arrow == 80) { // Down
                selected = (selected == 1) ? 0 : 1;
            }
        } else if (ch == '1') {
            selected = 0;
            break;
        } else if (ch == '2') {
            selected = 1;
            break;
        } else if (ch == 13) { // Enter
            break;
        } else if (ch == 27 || ch == 'q' || ch == 'Q') { // Esc / Q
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
