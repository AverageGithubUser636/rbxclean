/*
 * Roblox Cleaner - портативная утилита очистки следов Roblox (C + WinAPI).
 * Уровни 1-4, предпросмотр размеров, закрытие процессов, журнал rbxclean.log.
 * Режим «Все профили» чистит всех пользователей Windows (нужны права администратора).
 */
#ifndef UNICODE
#define UNICODE
#endif
#ifndef _UNICODE
#define _UNICODE
#endif
#define WIN32_LEAN_AND_MEAN
#ifndef _WIN32_WINNT
#define _WIN32_WINNT 0x0A00
#endif
#include <windows.h>
#include <commctrl.h>
#include <shlobj.h>
#include <shellapi.h>
#include <shlwapi.h>
#include <tlhelp32.h>
#include <wchar.h>
#include "lang.h"

typedef unsigned long long u64;

#define PL 1024          /* буферы путей во временных переменных */
#define IP 520           /* путь внутри Item */
#define MAXITEMS 480
#define MAXPROF 12

enum { K_PATH, K_GLOB, K_REG, K_STORE, K_RUN, K_OLDVER };

typedef struct {
    int kind, level, danger, found, checked;
    const wchar_t *label;
    const wchar_t *keep;     /* дочерние имена верхнего уровня, которые НЕ удалять: "A|B" */
    wchar_t path[IP];        /* путь, маска или подключ реестра */
    wchar_t lbl[256];        /* подпись, собранная из шаблона (если label == lbl) */
    u64 size;
    HKEY root;               /* K_REG/K_RUN: HKCU, HKU или HKLM */
    int ri;                  /* K_RUN: индекс в g_run */
    int pi;                  /* индекс профиля (-1 = вся система) */
} Item;

typedef struct { wchar_t vname[260]; } RunInfo;
#define MAXRUN 96
static RunInfo *g_run;
static int g_nrun;

typedef struct {
    wchar_t dir[IP], local[IP], roam[IP], temp[IP], name[64], sid[80], rpre[80], cpre[96];
    HKEY root;               /* HKCU для текущего, иначе HKU */
    int cur;
} Prof;
static Prof *g_prof;
static int g_nprof, g_all, g_startall;
static const Prof *g_cp;     /* профиль, для которого сейчас строится таблица */
static wchar_t g_loaded[24][48];
static int g_nloaded;
static wchar_t g_exepath[PL];
static HWND hChk;

#define WM_SCANDONE  (WM_APP + 1)
#define WM_CLEANDONE (WM_APP + 2)
#define ID_COMBO  101
#define ID_LIST   102
#define ID_SCAN   103
#define ID_CLEAN  104
#define ID_KILL   105
#define ID_ALL    106
#define ID_LANG   107

static Item *g_items;
static int g_n;
static HWND hMain, hLbl, hCombo, hLang, hList, hStatus, hBtnScan, hBtnClean, hBtnKill;
static HFONT g_font;
static int g_dpi = 96, g_pop;
static volatile LONG g_busy;
static u64 g_total;
static int g_cnt, g_failed, g_pending;
static wchar_t g_exedir[PL];
static HANDLE g_log = INVALID_HANDLE_VALUE;

#define S(x) MulDiv((x), g_dpi, 96)

#define APPNAME L"Roblox Cleaner"
#define FA(x) ((DWORD_PTR)(x))
static int g_lang;
static wchar_t *g_sbuf;                     /* куча: SBUF_N символов, заполняется LoadLang */
static const wchar_t *g_sw[NSTR];
#define TX(i) g_sw[i]

/* Переводит строки выбранного языка из UTF-8 в UTF-16 (один раз при выборе языка) */
static void LoadLang(int l)
{
    wchar_t *p = g_sbuf, *end = g_sbuf + SBUF_N;
    int i, n;
    g_lang = l;
    for (i = 0; i < NSTR; i++) {
        n = MultiByteToWideChar(CP_UTF8, 0, g_blob + g_off[l][i], -1, p, (int)(end - p));
        if (n <= 0) { p[0] = 0; n = 1; }
        g_sw[i] = p;
        p += n;
    }
}

static int DetectLang(void)
{
    WORD pl = PRIMARYLANGID(GetUserDefaultUILanguage());
    int i;
    for (i = 0; i < NLANG; i++) if (g_lid[i] == pl) return i;
    return 0;                                   /* по умолчанию английский */
}

/* Подстановка %1..%4 в строку таблицы */
static wchar_t *Fm(wchar_t *out, DWORD n, int id, DWORD_PTR a1, DWORD_PTR a2, DWORD_PTR a3, DWORD_PTR a4)
{
    DWORD_PTR a[4];
    a[0] = a1; a[1] = a2; a[2] = a3; a[3] = a4;
    if (!FormatMessageW(FORMAT_MESSAGE_FROM_STRING | FORMAT_MESSAGE_ARGUMENT_ARRAY, TX(id), 0, 0, out, n, (va_list *)a)) out[0] = 0;
    return out;
}

static const wchar_t *g_pn[] = {
    L"RobloxPlayerBeta.exe", L"RobloxPlayerLauncher.exe", L"RobloxPlayerInstaller.exe",
    L"RobloxStudioBeta.exe", L"RobloxStudioLauncherBeta.exe", L"RobloxStudioInstaller.exe",
    L"RobloxCrashHandler.exe", L"RobloxCrashHandler64.exe", L"Bloxstrap.exe", L"Fishstrap.exe", NULL
};

/* ---------- утилиты ---------- */

static void Fmt(u64 b, wchar_t *o)
{
    if (b >= (1ULL << 30))
        Fm(o, 40, ST_UNIT_GB, (unsigned)(b >> 30), (unsigned)(((b & ((1ULL << 30) - 1)) * 10) >> 30), 0, 0);
    else if (b >= (1ULL << 20))
        Fm(o, 40, ST_UNIT_MB, (unsigned)(b >> 20), (unsigned)(((b & ((1ULL << 20) - 1)) * 10) >> 20), 0, 0);
    else if (b >= 1024)
        Fm(o, 40, ST_UNIT_KB, (unsigned)(b >> 10), 0, 0, 0);
    else
        Fm(o, 40, ST_UNIT_B, (unsigned)b, 0, 0, 0);
}

static void Log(const wchar_t *s)
{
    char b[PL * 3];
    int n;
    DWORD w;
    if (g_log == INVALID_HANDLE_VALUE) return;
    n = WideCharToMultiByte(CP_UTF8, 0, s, -1, b, (int)sizeof b - 2, 0, 0);
    if (n > 0) { b[n - 1] = '\r'; b[n] = '\n'; WriteFile(g_log, b, n + 1, &w, 0); }
}

static void LogOpen(void)
{
    wchar_t p[PL];
    wsprintfW(p, L"%s\\rbxclean.log", g_exedir);
    g_log = CreateFileW(p, FILE_APPEND_DATA, FILE_SHARE_READ, 0, OPEN_ALWAYS, FILE_ATTRIBUTE_NORMAL, 0);
}

static int InKeep(const wchar_t *name, const wchar_t *keep)
{
    const wchar_t *p = keep, *q;
    int n;
    if (!keep) return 0;
    while (*p) {
        q = p;
        while (*q && *q != L'|') q++;
        n = (int)(q - p);
        if ((int)wcslen(name) == n && CompareStringOrdinal(name, n, p, n, TRUE) == CSTR_EQUAL) return 1;
        p = *q ? q + 1 : q;
    }
    return 0;
}

/* Страховка: последние два компонента пути обязаны содержать имя Roblox/Bloxstrap/Fishstrap */
static int SafePath(const wchar_t *p)
{
    const wchar_t *a, *b;
    if (wcslen(p) < 20) return 0;
    a = wcsrchr(p, L'\\');
    if (!a) return 0;
    b = a;
    while (b > p) { b--; if (*b == L'\\') break; }
    return StrStrIW(b, L"roblox") || StrStrIW(b, L"bloxstrap") || StrStrIW(b, L"fishstrap");
}

static DWORD Run(wchar_t *cmd, DWORD timeout)
{
    STARTUPINFOW si;
    PROCESS_INFORMATION pi;
    DWORD ec = 1;
    memset(&si, 0, sizeof si);
    si.cb = sizeof si;
    if (!CreateProcessW(NULL, cmd, NULL, NULL, FALSE, CREATE_NO_WINDOW, NULL, NULL, &si, &pi)) return (DWORD)-1;
    if (WaitForSingleObject(pi.hProcess, timeout) == WAIT_TIMEOUT) TerminateProcess(pi.hProcess, 1);
    GetExitCodeProcess(pi.hProcess, &ec);
    CloseHandle(pi.hProcess);
    CloseHandle(pi.hThread);
    return ec;
}

/* ---------- профили пользователей ---------- */

static void EnablePriv(const wchar_t *name)
{
    HANDLE t;
    TOKEN_PRIVILEGES tp;
    if (!OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &t)) return;
    tp.PrivilegeCount = 1;
    tp.Privileges[0].Attributes = SE_PRIVILEGE_ENABLED;
    if (LookupPrivilegeValueW(0, name, &tp.Privileges[0].Luid)) AdjustTokenPrivileges(t, FALSE, &tp, 0, 0, 0);
    CloseHandle(t);
}

static int IsElevated(void)
{
    HANDLE t;
    TOKEN_ELEVATION e;
    DWORD n;
    int r = 0;
    if (OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &t)) {
        if (GetTokenInformation(t, TokenElevation, &e, sizeof e, &n)) r = e.TokenIsElevated ? 1 : 0;
        CloseHandle(t);
    }
    return r;
}

static void UnloadHives(void)
{
    int i;
    for (i = 0; i < g_nloaded; i++) RegUnLoadKeyW(HKEY_USERS, g_loaded[i]);
    g_nloaded = 0;
}

static int KeyExists(HKEY root, const wchar_t *sub)
{
    HKEY h;
    if (RegOpenKeyExW(root, sub, 0, KEY_READ, &h) != ERROR_SUCCESS) return 0;
    RegCloseKey(h);
    return 1;
}

/* Загружает куст, если он ещё не загружен; возвращает имя подключа в HKU или пустую строку */
static void HiveFor(const wchar_t *sidOrName, const wchar_t *file, const wchar_t *tmpname, wchar_t *out, int outn)
{
    out[0] = 0;
    if (KeyExists(HKEY_USERS, sidOrName)) { wcsncpy(out, sidOrName, outn - 1); out[outn - 1] = 0; return; }
    if (g_nloaded >= 24) return;
    if (RegLoadKeyW(HKEY_USERS, tmpname, file) == ERROR_SUCCESS) {
        wcsncpy(g_loaded[g_nloaded++], tmpname, 47);
        wcsncpy(out, tmpname, outn - 1);
        out[outn - 1] = 0;
    }
}

static void LoadProfiles(int all)
{
    HKEY k, sk;
    DWORD i, nl, sz, ty;
    wchar_t sid[80], raw[IP], t[PL], f[PL], nm[48], cn[100];
    Prof *p;
    UnloadHives();
    g_nprof = 1;
    p = &g_prof[0];
    memset(p, 0, sizeof *p);
    ExpandEnvironmentStringsW(L"%USERPROFILE%", p->dir, IP);
    ExpandEnvironmentStringsW(L"%LOCALAPPDATA%", p->local, IP);
    ExpandEnvironmentStringsW(L"%APPDATA%", p->roam, IP);
    ExpandEnvironmentStringsW(L"%TEMP%", p->temp, IP);
    ExpandEnvironmentStringsW(L"%USERNAME%", p->name, 64);
    p->root = HKEY_CURRENT_USER;
    p->cur = 1;
    if (!all) return;
    EnablePriv(SE_BACKUP_NAME);
    EnablePriv(SE_RESTORE_NAME);
    if (RegOpenKeyExW(HKEY_LOCAL_MACHINE, L"SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\ProfileList", 0, KEY_READ, &k) != ERROR_SUCCESS) return;
    for (i = 0;; i++) {
        nl = 80;
        if (RegEnumKeyExW(k, i, sid, &nl, 0, 0, 0, 0) != ERROR_SUCCESS) break;
        if (wcsncmp(sid, L"S-1-5-21-", 9) && wcsncmp(sid, L"S-1-12-1-", 9)) continue;   /* только обычные учётные записи */
        if (RegOpenKeyExW(k, sid, 0, KEY_QUERY_VALUE, &sk) != ERROR_SUCCESS) continue;
        sz = sizeof raw - 2; raw[0] = 0;
        if (RegQueryValueExW(sk, L"ProfileImagePath", 0, &ty, (BYTE *)raw, &sz) != ERROR_SUCCESS) { RegCloseKey(sk); continue; }
        RegCloseKey(sk);
        raw[sz / 2] = 0;
        ExpandEnvironmentStringsW(raw, t, PL);
        if (GetFileAttributesW(t) == INVALID_FILE_ATTRIBUTES) continue;
        if (!_wcsicmp(t, g_prof[0].dir)) { wcsncpy(g_prof[0].sid, sid, 79); continue; }   /* это текущий пользователь */
        if (g_nprof >= MAXPROF) break;
        p = &g_prof[g_nprof];
        memset(p, 0, sizeof *p);
        wcsncpy(p->dir, t, IP - 1);
        wsprintfW(p->local, L"%s\\AppData\\Local", t);
        wsprintfW(p->roam, L"%s\\AppData\\Roaming", t);
        wsprintfW(p->temp, L"%s\\Temp", p->local);
        { const wchar_t *b = wcsrchr(t, L'\\'); wcsncpy(p->name, b ? b + 1 : t, 63); }
        wcsncpy(p->sid, sid, 79);
        p->root = HKEY_USERS;
        wsprintfW(nm, L"RbxTmp%d", g_nprof);
        wsprintfW(f, L"%s\\NTUSER.DAT", t);
        HiveFor(sid, f, nm, p->rpre, 80);
        wsprintfW(cn, L"%s_Classes", sid);
        wsprintfW(nm, L"RbxTmp%dC", g_nprof);
        wsprintfW(f, L"%s\\Microsoft\\Windows\\UsrClass.dat", p->local);
        HiveFor(cn, f, nm, p->cpre, 96);
        g_nprof++;
    }
    RegCloseKey(k);
}

/* Подстановка %LOCALAPPDATA% и др. для конкретного профиля */
static void Subst(const wchar_t *tpl, const Prof *p, wchar_t *out)
{
    static const wchar_t *tk[] = { L"%LOCALAPPDATA%", L"%APPDATA%", L"%TEMP%", L"%USERPROFILE%" };
    size_t o = 0;
    while (*tpl && o < IP - 1) {
        int i, hit = 0;
        if (*tpl == L'%')
            for (i = 0; i < 4; i++) {
                size_t n = wcslen(tk[i]);
                if (!_wcsnicmp(tpl, tk[i], n)) {
                    const wchar_t *v = i == 0 ? p->local : i == 1 ? p->roam : i == 2 ? p->temp : p->dir;
                    size_t vl = wcslen(v);
                    if (o + vl > IP - 1) vl = IP - 1 - o;
                    memcpy(out + o, v, vl * sizeof(wchar_t));
                    o += vl; tpl += n; hit = 1;
                    break;
                }
            }
        if (!hit) out[o++] = *tpl++;
    }
    out[o] = 0;
}

/* Путь ключа реестра в кусте профиля. 0 = куст недоступен */
static int RegPath(const wchar_t *tpl, wchar_t *out, HKEY *root)
{
    const Prof *p = g_cp;
    int cls = !wcsncmp(tpl, L"Software\\Classes\\", 17);
    if (p->cur) { *root = HKEY_CURRENT_USER; wcsncpy(out, tpl, IP - 1); out[IP - 1] = 0; return 1; }
    *root = HKEY_USERS;
    if (cls) { if (!p->cpre[0]) return 0; wsprintfW(out, L"%s\\%s", p->cpre, tpl + 17); }
    else { if (!p->rpre[0]) return 0; wsprintfW(out, L"%s\\%s", p->rpre, tpl); }
    return 1;
}

/* ---------- размеры и удаление ---------- */

static u64 DirSize(const wchar_t *dir, const wchar_t *keep, int top)
{
    wchar_t pat[PL], child[PL];
    WIN32_FIND_DATAW fd;
    HANDLE h;
    u64 total = 0;
    wsprintfW(pat, L"%s\\*", dir);
    h = FindFirstFileExW(pat, FindExInfoBasic, &fd, FindExSearchNameMatch, NULL, FIND_FIRST_EX_LARGE_FETCH);
    if (h == INVALID_HANDLE_VALUE) return 0;
    do {
        if (!wcscmp(fd.cFileName, L".") || !wcscmp(fd.cFileName, L"..")) continue;
        if (top && InKeep(fd.cFileName, keep)) continue;
        if (fd.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT) continue;   /* по ссылкам не ходим */
        if (fd.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY) {
            wsprintfW(child, L"%s\\%s", dir, fd.cFileName);
            total += DirSize(child, NULL, 0);
        } else
            total += ((u64)fd.nFileSizeHigh << 32) | fd.nFileSizeLow;
    } while (FindNextFileW(h, &fd));
    FindClose(h);
    return total;
}

static void DelFile(const wchar_t *p)
{
    SetFileAttributesW(p, FILE_ATTRIBUTE_NORMAL);
    if (!DeleteFileW(p)) {
        if (MoveFileExW(p, NULL, MOVEFILE_DELAY_UNTIL_REBOOT)) g_pending++;   /* нужны права админа */
        else g_failed++;
    }
}

static void DelTree(const wchar_t *dir, const wchar_t *keep, int top)
{
    wchar_t pat[PL], child[PL];
    WIN32_FIND_DATAW fd;
    HANDLE h;
    int kept = 0;
    wsprintfW(pat, L"%s\\*", dir);
    h = FindFirstFileExW(pat, FindExInfoBasic, &fd, FindExSearchNameMatch, NULL, 0);
    if (h != INVALID_HANDLE_VALUE) {
        do {
            if (!wcscmp(fd.cFileName, L".") || !wcscmp(fd.cFileName, L"..")) continue;
            if (top && InKeep(fd.cFileName, keep)) { kept = 1; continue; }
            wsprintfW(child, L"%s\\%s", dir, fd.cFileName);
            if (fd.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT) {          /* удаляем саму ссылку, не цель */
                if (fd.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY) { if (!RemoveDirectoryW(child)) g_failed++; }
                else DelFile(child);
            } else if (fd.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY)
                DelTree(child, NULL, 0);
            else
                DelFile(child);
        } while (FindNextFileW(h, &fd));
        FindClose(h);
    }
    if (kept) return;
    if (!RemoveDirectoryW(dir)) {
        if (MoveFileExW(dir, NULL, MOVEFILE_DELAY_UNTIL_REBOOT)) g_pending++;
        else g_failed++;
    }
}

static void DelGlob(const wchar_t *mask)
{
    wchar_t dir[PL], full[PL];
    WIN32_FIND_DATAW fd;
    HANDLE h;
    wchar_t *s;
    wcsncpy(dir, mask, PL - 1);
    dir[PL - 1] = 0;
    s = wcsrchr(dir, L'\\');
    if (!s) return;
    *s = 0;
    h = FindFirstFileW(mask, &fd);
    if (h == INVALID_HANDLE_VALUE) return;
    do {
        if (fd.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY) continue;
        wsprintfW(full, L"%s\\%s", dir, fd.cFileName);
        DelFile(full);
    } while (FindNextFileW(h, &fd));
    FindClose(h);
}

/* Старые версии клиента: в каждой папке Versions оставляем самую новую версию Player и Studio
   (по дате создания папки), остальные version-* считаем устаревшими. del=1 - удалить. */
static u64 OldVersions(const wchar_t *vdir, int del)
{
    struct { wchar_t name[64]; FILETIME t; int type; } v[64];
    wchar_t pat[PL], child[PL], exe[PL];
    WIN32_FIND_DATAW fd;
    HANDLE h;
    int n = 0, i, newest[3] = { -1, -1, -1 };
    u64 total = 0;
    wsprintfW(pat, L"%s\\version-*", vdir);
    h = FindFirstFileExW(pat, FindExInfoBasic, &fd, FindExSearchNameMatch, NULL, 0);
    if (h == INVALID_HANDLE_VALUE) return 0;
    do {
        if (!(fd.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY) || (fd.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT)) continue;
        if (n >= 64 || wcslen(fd.cFileName) >= 64) continue;
        wcscpy(v[n].name, fd.cFileName);
        v[n].t = fd.ftCreationTime;
        wsprintfW(exe, L"%s\\%s\\RobloxPlayerBeta.exe", vdir, fd.cFileName);
        if (GetFileAttributesW(exe) != INVALID_FILE_ATTRIBUTES) v[n].type = 1;
        else {
            wsprintfW(exe, L"%s\\%s\\RobloxStudioBeta.exe", vdir, fd.cFileName);
            v[n].type = (GetFileAttributesW(exe) != INVALID_FILE_ATTRIBUTES) ? 2 : 0;   /* 0 = неполная папка, не трогаем */
        }
        n++;
    } while (FindNextFileW(h, &fd));
    FindClose(h);
    for (i = 0; i < n; i++) {
        int ty = v[i].type;
        if (ty && (newest[ty] < 0 || CompareFileTime(&v[i].t, &v[newest[ty]].t) > 0)) newest[ty] = i;
    }
    for (i = 0; i < n; i++) {
        if (!v[i].type || i == newest[v[i].type]) continue;
        wsprintfW(child, L"%s\\%s", vdir, v[i].name);
        total += DirSize(child, NULL, 0);
        if (del) DelTree(child, NULL, 0);
    }
    return total;
}

/* ---------- процессы ---------- */

static DWORD g_pids[64];
static int g_np;

static int IsTargetProc(const wchar_t *exe, DWORD pid, const wchar_t *win)
{
    int by = 0, i;
    wchar_t path[PL];
    HANDLE h;
    DWORD n = PL;
    path[0] = 0;
    for (i = 0; g_pn[i]; i++) if (!_wcsicmp(exe, g_pn[i])) by = 1;
    h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, pid);
    if (h) { QueryFullProcessImageNameW(h, 0, path, &n); CloseHandle(h); }
    if (path[0]) {
        if (!_wcsnicmp(path, win, wcslen(win))) return 0;                      /* вето: папка Windows */
        if (!by && (StrStrIW(path, L"\\AppData\\Local\\Roblox\\") || StrStrIW(path, L"\\ROBLOXCORPORATION.ROBLOX_"))) by = 1;
    }
    return by;
}

static int FindTargets(DWORD *out, int max)
{
    wchar_t win[MAX_PATH];
    PROCESSENTRY32W pe;
    HANDLE s;
    int n = 0;
    GetWindowsDirectoryW(win, MAX_PATH);
    s = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
    if (s == INVALID_HANDLE_VALUE) return 0;
    pe.dwSize = sizeof pe;
    if (Process32FirstW(s, &pe)) do {
        if (pe.th32ProcessID > 4 && pe.th32ProcessID != GetCurrentProcessId() && n < max &&
            IsTargetProc(pe.szExeFile, pe.th32ProcessID, win))
            out[n++] = pe.th32ProcessID;
    } while (Process32NextW(s, &pe));
    CloseHandle(s);
    return n;
}

static BOOL CALLBACK CloseCb(HWND w, LPARAM lp)
{
    DWORD pid = 0;
    int i;
    (void)lp;
    GetWindowThreadProcessId(w, &pid);
    for (i = 0; i < g_np; i++) if (g_pids[i] == pid) { PostMessageW(w, WM_CLOSE, 0, 0); break; }
    return TRUE;
}

static int CloseRoblox(void)
{
    int n, i;
    g_np = FindTargets(g_pids, 64);
    if (!g_np) return 0;
    EnumWindows(CloseCb, 0);                 /* сначала мягко */
    Sleep(1500);
    g_np = FindTargets(g_pids, 64);
    n = g_np;
    for (i = 0; i < g_np; i++) {             /* потом принудительно */
        HANDLE h = OpenProcess(PROCESS_TERMINATE | SYNCHRONIZE, FALSE, g_pids[i]);
        if (h) { TerminateProcess(h, 1); WaitForSingleObject(h, 3000); CloseHandle(h); }
    }
    return n;
}

/* ---------- таблица целей ---------- */

static Item *Add(int kind, int level, int danger, const wchar_t *label, const wchar_t *tpl, const wchar_t *keep)
{
    Item *it;
    if (g_n >= MAXITEMS) return 0;
    it = &g_items[g_n];
    memset(it, 0, sizeof *it);
    if (kind == K_REG) { if (!g_cp || !RegPath(tpl, it->path, &it->root)) return 0; }
    else if (kind == K_RUN) {
        if (g_cp) { if (!RegPath(tpl, it->path, &it->root)) return 0; }
        else { wcsncpy(it->path, tpl, IP - 1); it->root = HKEY_LOCAL_MACHINE; }
    } else if (g_cp) Subst(tpl, g_cp, it->path);
    else ExpandEnvironmentStringsW(tpl, it->path, IP);
    it->kind = kind; it->level = level; it->danger = danger; it->label = label; it->keep = keep;
    it->pi = g_cp ? (int)(g_cp - g_prof) : -1;
    g_n++;
    return it;
}

static Item *AddL(int kind, int level, int danger, int lid, DWORD_PTR a1, DWORD_PTR a2, const wchar_t *tpl, const wchar_t *keep)
{
    Item *it = Add(kind, level, danger, NULL, tpl, keep);
    if (it) { Fm(it->lbl, 256, lid, a1, a2, 0, 0); it->label = it->lbl; }
    return it;
}

static void AddRun(int machine, const wchar_t *tpl, const wchar_t *hname)
{
    HKEY k, root;
    DWORD i, nl, dl, ty;
    wchar_t name[260], data[2048], path[IP];
    if (machine) { root = HKEY_LOCAL_MACHINE; wcsncpy(path, tpl, IP - 1); path[IP - 1] = 0; }
    else if (!RegPath(tpl, path, &root)) return;
    if (RegOpenKeyExW(root, path, 0, KEY_QUERY_VALUE, &k) != ERROR_SUCCESS) return;
    for (i = 0;; i++) {
        nl = 260; dl = sizeof data - 2;
        if (RegEnumValueW(k, i, name, &nl, 0, &ty, (BYTE *)data, &dl) != ERROR_SUCCESS) break;
        if (ty != REG_SZ && ty != REG_EXPAND_SZ) continue;
        data[dl / 2] = 0;
        if (StrStrIW(data, L"roblox") || StrStrIW(data, L"bloxstrap") || StrStrIW(data, L"fishstrap") || StrStrIW(name, L"roblox")) {
            Item *it;
            RunInfo *r;
            wchar_t nm[48], dt[110];
            if (g_nrun >= MAXRUN) break;
            it = Add(K_RUN, 3, 0, 0, tpl, 0);
            if (!it) break;
            it->ri = g_nrun;
            r = &g_run[g_nrun++];
            wcsncpy(r->vname, name, 259);
            wcsncpy(nm, name, 47); nm[47] = 0;
            wcsncpy(dt, data, 109); dt[109] = 0;
            Fm(it->lbl, 256, ST_RUN, FA(hname), FA(nm), FA(dt), FA(machine ? TX(ST_ADMIN) : L""));
            it->label = it->lbl;
        }
    }
    RegCloseKey(k);
}

static void BuildProfile(void)
{
    const Prof *p = g_cp;
    wchar_t t[PL], pat[PL], d[PL];
    WIN32_FIND_DATAW fd;
    HANDLE h;
    wchar_t *s;
    static const wchar_t *const prot[] = { L"roblox", L"roblox-player", L"roblox-studio", L"roblox-studio-auth" };
    int i;

    /* Уровень 1: кэш, логи, временные */
    Add(K_OLDVER, 1, 0, TX(ST_OLDVER), L"%LOCALAPPDATA%\\Roblox\\Versions", 0);
    Add(K_PATH, 1, 0, TX(ST_LOGS), L"%LOCALAPPDATA%\\Roblox\\logs", 0);
    Add(K_PATH, 1, 0, TX(ST_DOWNLOADS), L"%LOCALAPPDATA%\\Roblox\\Downloads", 0);
    Add(K_PATH, 1, 0, TX(ST_CACHE), L"%LOCALAPPDATA%\\Roblox\\rbx-storage", 0);
    Add(K_GLOB, 1, 0, TX(ST_CACHEDB), L"%LOCALAPPDATA%\\Roblox\\rbx-storage.*", 0);
    Add(K_PATH, 1, 0, TX(ST_TEMP), L"%TEMP%\\Roblox", 0);
    Add(K_GLOB, 1, 0, TX(ST_DUMPS), L"%LOCALAPPDATA%\\CrashDumps\\Roblox*.dmp", 0);

    /* Уровень 2: настройки и локальные данные */
    Add(K_PATH, 2, 0, TX(ST_LOCALSTORE), L"%LOCALAPPDATA%\\Roblox\\LocalStorage", 0);
    Add(K_PATH, 2, 0, TX(ST_CLIENTSET), L"%LOCALAPPDATA%\\Roblox\\ClientSettings", 0);
    Add(K_GLOB, 2, 0, TX(ST_GBS), L"%LOCALAPPDATA%\\Roblox\\GlobalBasicSettings_*.xml", 0);
    Add(K_GLOB, 2, 0, TX(ST_GS), L"%LOCALAPPDATA%\\Roblox\\GlobalSettings_*.xml", 0);

    /* Ваши данные Studio: никогда не отмечаются сами */
    Add(K_PATH, 4, 1, TX(ST_PLUGINS), L"%LOCALAPPDATA%\\Roblox\\Plugins", 0);
    Add(K_PATH, 4, 1, TX(ST_AUTOSAVES), L"%LOCALAPPDATA%\\Roblox\\Autosaves", 0);
    if (p->cur) {
        wchar_t doc[IP];
        doc[0] = 0;
        SHGetFolderPathW(NULL, CSIDL_PERSONAL, NULL, 0, doc);
        if (doc[0]) { wsprintfW(t, L"%s\\Roblox", doc); Add(K_PATH, 4, 1, TX(ST_DOCS), t, 0); }
    } else {
        Add(K_PATH, 4, 1, TX(ST_DOCS), L"%USERPROFILE%\\Documents\\Roblox", 0);
        Add(K_PATH, 4, 1, TX(ST_DOCS_OD), L"%USERPROFILE%\\OneDrive\\Documents\\Roblox", 0);
    }

    /* Уровень 3: клиент, Studio, реестр, ярлыки */
    Add(K_PATH, 3, 0, TX(ST_ROOTDIR), L"%LOCALAPPDATA%\\Roblox", L"Plugins|Autosaves");
    AddL(K_REG, 3, 0, ST_REG, FA(L"ROBLOX Corporation"), 0, L"Software\\ROBLOX Corporation", 0);
    for (i = 0; i < 4; i++) {
        wsprintfW(t, L"Software\\Classes\\%s", prot[i]);
        AddL(K_REG, 3, 0, ST_REG_PROTO, FA(prot[i]), 0, t, 0);
    }
    AddL(K_REG, 3, 0, ST_REG_UNINST, FA(L"Player"), 0, L"Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\roblox-player", 0);
    AddL(K_REG, 3, 0, ST_REG_UNINST, FA(L"Studio"), 0, L"Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\roblox-studio", 0);
    Add(K_PATH, 3, 0, TX(ST_STARTMENU), L"%APPDATA%\\Microsoft\\Windows\\Start Menu\\Programs\\Roblox", 0);
    if (p->cur) {
        wchar_t desk[IP];
        desk[0] = 0;
        SHGetFolderPathW(NULL, CSIDL_DESKTOPDIRECTORY, NULL, 0, desk);
        if (desk[0]) {
            wsprintfW(t, L"%s\\Roblox Player.lnk", desk);
            AddL(K_PATH, 3, 0, ST_DESK, FA(L"Roblox Player"), 0, t, 0);
            wsprintfW(t, L"%s\\Roblox Studio.lnk", desk);
            AddL(K_PATH, 3, 0, ST_DESK, FA(L"Roblox Studio"), 0, t, 0);
        }
    } else {
        AddL(K_PATH, 3, 0, ST_DESK, FA(L"Roblox Player"), 0, L"%USERPROFILE%\\Desktop\\Roblox Player.lnk", 0);
        AddL(K_PATH, 3, 0, ST_DESK, FA(L"Roblox Studio"), 0, L"%USERPROFILE%\\Desktop\\Roblox Studio.lnk", 0);
        AddL(K_PATH, 3, 0, ST_DESK_OD, FA(L"Roblox Player"), 0, L"%USERPROFILE%\\OneDrive\\Desktop\\Roblox Player.lnk", 0);
        AddL(K_PATH, 3, 0, ST_DESK_OD, FA(L"Roblox Studio"), 0, L"%USERPROFILE%\\OneDrive\\Desktop\\Roblox Studio.lnk", 0);
    }
    Add(K_GLOB, 3, 0, TX(ST_STARTUP_LNK), L"%APPDATA%\\Microsoft\\Windows\\Start Menu\\Programs\\Startup\\*Roblox*.lnk", 0);
    AddRun(0, L"Software\\Microsoft\\Windows\\CurrentVersion\\Run", L"Run");
    AddRun(0, L"Software\\Microsoft\\Windows\\CurrentVersion\\RunOnce", L"RunOnce");

    /* Уровень 4: Store и сторонние лаунчеры */
    Subst(L"%LOCALAPPDATA%\\Packages\\ROBLOXCORPORATION.ROBLOX_*", p, pat);
    h = FindFirstFileW(pat, &fd);
    if (h != INVALID_HANDLE_VALUE) {
        do {
            if (!(fd.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY)) continue;
            wcsncpy(d, pat, PL - 1);
            d[PL - 1] = 0;
            s = wcsrchr(d, L'\\');
            if (!s) continue;
            wcsncpy(s + 1, fd.cFileName, PL - (size_t)(s + 1 - d) - 1);
            Add(K_STORE, 4, 0, TX(ST_STORE), d, 0);
        } while (FindNextFileW(h, &fd));
        FindClose(h);
    }
    AddL(K_PATH, 4, 0, ST_LAUNCHER, FA(L"Bloxstrap"), 0, L"%LOCALAPPDATA%\\Bloxstrap", 0);
    AddL(K_PATH, 4, 0, ST_LAUNCHER, FA(L"Fishstrap"), 0, L"%LOCALAPPDATA%\\Fishstrap", 0);
    AddL(K_GLOB, 4, 0, ST_STARTUP_STRAP, FA(L"Bloxstrap"), 0, L"%APPDATA%\\Microsoft\\Windows\\Start Menu\\Programs\\Startup\\Bloxstrap*.lnk", 0);
    AddL(K_GLOB, 4, 0, ST_STARTUP_STRAP, FA(L"Fishstrap"), 0, L"%APPDATA%\\Microsoft\\Windows\\Start Menu\\Programs\\Startup\\Fishstrap*.lnk", 0);
}

static void Build(void)
{
    int i;
    g_n = 0;
    g_nrun = 0;
    LoadProfiles(g_all);
    for (i = 0; i < g_nprof; i++) { g_cp = &g_prof[i]; BuildProfile(); }
    g_cp = NULL;                                  /* общесистемное: Program Files и автозагрузка (HKLM) */
    AddL(K_OLDVER, 1, 0, ST_PFOLD, FA(L"Program Files (x86)"), FA(TX(ST_ADMIN)), L"%ProgramFiles(x86)%\\Roblox\\Versions", 0);
    AddL(K_OLDVER, 1, 0, ST_PFOLD, FA(L"Program Files"), FA(TX(ST_ADMIN)), L"%ProgramFiles%\\Roblox\\Versions", 0);
    AddL(K_PATH, 3, 0, ST_PFALL, FA(L"Program Files (x86)"), FA(TX(ST_ADMIN)), L"%ProgramFiles(x86)%\\Roblox", 0);
    AddL(K_PATH, 3, 0, ST_PFALL, FA(L"Program Files"), FA(TX(ST_ADMIN)), L"%ProgramFiles%\\Roblox", 0);
    AddRun(1, L"Software\\Microsoft\\Windows\\CurrentVersion\\Run", L"HKLM Run");
    AddRun(1, L"Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Run", L"HKLM Run x86");
    AddRun(1, L"Software\\Microsoft\\Windows\\CurrentVersion\\RunOnce", L"HKLM RunOnce");
}

/* ---------- сканирование ---------- */

static void ScanOne(Item *it)
{
    it->found = 0; it->size = 0; it->checked = 0;
    if (it->kind == K_REG) {
        HKEY k;
        if (RegOpenKeyExW(it->root, it->path, 0, KEY_READ, &k) == ERROR_SUCCESS) { RegCloseKey(k); it->found = 1; }
    } else if (it->kind == K_OLDVER) {
        if (GetFileAttributesW(it->path) != INVALID_FILE_ATTRIBUTES) {
            it->size = OldVersions(it->path, 0);
            it->found = it->size > 0;
        }
    } else if (it->kind == K_RUN) {
        HKEY k;
        if (RegOpenKeyExW(it->root, it->path, 0, KEY_QUERY_VALUE, &k) == ERROR_SUCCESS) {
            if (RegQueryValueExW(k, g_run[it->ri].vname, 0, 0, 0, 0) == ERROR_SUCCESS) it->found = 1;
            RegCloseKey(k);
        }
    } else if (it->kind == K_GLOB) {
        WIN32_FIND_DATAW fd;
        HANDLE h = FindFirstFileW(it->path, &fd);
        if (h != INVALID_HANDLE_VALUE) {
            do {
                if (fd.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY) continue;
                it->found = 1;
                it->size += ((u64)fd.nFileSizeHigh << 32) | fd.nFileSizeLow;
            } while (FindNextFileW(h, &fd));
            FindClose(h);
        }
    } else {
        WIN32_FILE_ATTRIBUTE_DATA a;
        if (GetFileAttributesExW(it->path, GetFileExInfoStandard, &a)) {
            it->found = 1;
            if (a.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT) it->size = 0;
            else if (a.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY) it->size = DirSize(it->path, it->keep, 1);
            else it->size = ((u64)a.nFileSizeHigh << 32) | a.nFileSizeLow;
        }
    }
}

static DWORD WINAPI ScanThread(LPVOID p)
{
    int i;
    (void)p;
    for (i = 0; i < g_n; i++) ScanOne(&g_items[i]);
    PostMessageW(hMain, WM_SCANDONE, 0, 0);
    return 0;
}

/* Элемент уже входит в другой отмеченный каталог (не считаем размер дважды) */
static int Covered(int i)
{
    Item *a = &g_items[i], *b;
    int j;
    if (a->kind == K_REG || a->kind == K_STORE || a->kind == K_RUN) return 0;
    for (j = 0; j < g_n; j++) {
        size_t n;
        wchar_t comp[260];
        const wchar_t *s;
        size_t k = 0;
        b = &g_items[j];
        if (j == i || !b->checked || !b->found || b->kind != K_PATH) continue;
        n = wcslen(b->path);
        if (_wcsnicmp(a->path, b->path, n) != 0 || a->path[n] != L'\\') continue;
        s = a->path + n + 1;
        while (s[k] && s[k] != L'\\' && k < 259) { comp[k] = s[k]; k++; }
        comp[k] = 0;
        if (!InKeep(comp, b->keep)) return 1;
    }
    return 0;
}

/* ---------- интерфейс ---------- */

static void SetStatus(const wchar_t *s) { SetWindowTextW(hStatus, s); }

static int g_refocus;                          /* 1 = после сканирования вернуть фокус в список языков */

static void SetBusy(int b)
{
    g_busy = b;
    EnableWindow(hBtnScan, !b);
    EnableWindow(hBtnClean, !b);
    EnableWindow(hBtnKill, !b);
    EnableWindow(hCombo, !b);
    EnableWindow(hLang, !b);
    EnableWindow(hChk, !b);
    if (!b && g_refocus) { SetFocus(hLang); g_refocus = 0; }
}

static void UpdateTotals(void)
{
    int rows = ListView_GetItemCount(hList), i, cnt = 0;
    u64 tot = 0;
    wchar_t sz[40], t[200];
    for (i = 0; i < rows; i++) {
        LVITEMW li;
        memset(&li, 0, sizeof li);
        li.mask = LVIF_PARAM; li.iItem = i;
        ListView_GetItem(hList, &li);
        g_items[(int)li.lParam].checked = ListView_GetCheckState(hList, i) ? 1 : 0;
    }
    for (i = 0; i < g_n; i++)
        if (g_items[i].found && g_items[i].checked) {
            cnt++;
            if (!Covered(i)) tot += g_items[i].size;
        }
    g_total = tot; g_cnt = cnt;
    Fmt(tot, sz);
    SetStatus(Fm(t, 200, ST_SELECTED, cnt, FA(sz), 0, 0));
}

static void Populate(void)
{
    int i, row = 0, sel = (int)SendMessageW(hCombo, CB_GETCURSEL, 0, 0) + 1;
    g_pop = 1;
    ListView_DeleteAllItems(hList);
    for (i = 0; i < g_n; i++) {
        Item *it = &g_items[i];
        LVITEMW li;
        wchar_t sz[40], lv[8];
        it->checked = 0;
        if (!it->found) continue;
        memset(&li, 0, sizeof li);
        li.mask = LVIF_TEXT | LVIF_PARAM; li.iItem = row; li.pszText = (LPWSTR)it->label; li.lParam = i;
        ListView_InsertItem(hList, &li);
        ListView_SetItemText(hList, row, 1, (LPWSTR)(it->pi >= 0 ? g_prof[it->pi].name : TX(ST_SYSTEM)));
        if (it->kind == K_REG || it->kind == K_RUN) wcscpy(sz, TX(ST_REGISTRY)); else Fmt(it->size, sz);
        ListView_SetItemText(hList, row, 2, sz);
        wsprintfW(lv, L"%d", it->level);
        ListView_SetItemText(hList, row, 3, lv);
        ListView_SetCheckState(hList, row, (!it->danger && it->level <= sel) ? TRUE : FALSE);
        row++;
    }
    g_pop = 0;
    if (!row) { SetStatus(TX(ST_NONE)); return; }
    UpdateTotals();
}

static void ApplyLevel(void)
{
    int rows = ListView_GetItemCount(hList), i, sel = (int)SendMessageW(hCombo, CB_GETCURSEL, 0, 0) + 1;
    g_pop = 1;
    for (i = 0; i < rows; i++) {
        LVITEMW li;
        Item *it;
        memset(&li, 0, sizeof li);
        li.mask = LVIF_PARAM; li.iItem = i;
        ListView_GetItem(hList, &li);
        it = &g_items[(int)li.lParam];
        ListView_SetCheckState(hList, i, (!it->danger && it->level <= sel) ? TRUE : FALSE);
    }
    g_pop = 0;
    UpdateTotals();
}

static void StartScan(void)
{
    HANDLE t;
    if (g_busy) return;
    Build();
    SetBusy(1);
    SetStatus(TX(ST_SCANNING));
    t = CreateThread(NULL, 0, ScanThread, NULL, 0, NULL);
    if (t) CloseHandle(t); else { SetBusy(0); SetStatus(TX(ST_SCANFAIL)); }
}

/* ---------- очистка ---------- */

/* Флаги «включено/выключено» из диспетчера задач для удалённых ярлыков папки Startup */
static void DropApproved(const Item *it)
{
    const Prof *sv = g_cp;
    wchar_t key[IP], name[260], *mask;
    HKEY root, k;
    DWORD i, nl;
    int ok;
    if (it->pi < 0 || !(mask = wcsrchr(it->path, L'\\'))) return;
    mask++;
    g_cp = &g_prof[it->pi];
    ok = RegPath(L"Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\StartupFolder", key, &root);
    g_cp = sv;
    if (!ok || RegOpenKeyExW(root, key, 0, KEY_QUERY_VALUE | KEY_SET_VALUE, &k) != ERROR_SUCCESS) return;
    for (i = 0;;) {
        nl = 260;
        if (RegEnumValueW(k, i, name, &nl, 0, 0, 0, 0) != ERROR_SUCCESS) break;
        if (PathMatchSpecW(name, mask) && RegDeleteValueW(k, name) == ERROR_SUCCESS) continue;
        i++;
    }
    RegCloseKey(k);
}

static DWORD WINAPI CleanThread(LPVOID p)
{
    wchar_t cmd[PL * 2], t[PL + 64];
    int i;
    (void)p;
    LogOpen();
    Log(L"=== cleanup ===");
    SetStatus(TX(ST_CLOSING));
    CloseRoblox();

    for (i = 0; i < g_n; i++) {
        Item *it = &g_items[i];
        if (!it->found || !it->checked) continue;
        SetStatus(Fm(t, PL + 64, ST_DELETING, FA(it->label), 0, 0, 0));
        Log(it->path);
        switch (it->kind) {
        case K_REG:
            if (RegDeleteTreeW(it->root, it->path) != ERROR_SUCCESS) { Log(L"  key delete failed"); g_failed++; }
            break;
        case K_RUN: {
            HKEY k;
            RunInfo *r = &g_run[it->ri];
            if (RegOpenKeyExW(it->root, it->path, 0, KEY_SET_VALUE, &k) == ERROR_SUCCESS) {
                if (RegDeleteValueW(k, r->vname) != ERROR_SUCCESS) { Log(L"  value delete failed"); g_failed++; }
                RegCloseKey(k);
            } else { Log(L"  access denied (administrator rights required)"); g_failed++; break; }
            if (!wcsstr(it->path, L"RunOnce")) {          /* заодно флаги «включено/выключено» из диспетчера задач */
                static const wchar_t *sa[] = { L"Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run",
                                               L"Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run32" };
                wchar_t pre[100], q[PL];
                int n;
                pre[0] = 0;
                if (it->root == HKEY_USERS) {                  /* путь вида <куст>\Software\... */
                    const wchar_t *sl = wcschr(it->path, L'\\');
                    if (sl) { size_t L = (size_t)(sl - it->path) + 1; if (L < 99) { wcsncpy(pre, it->path, L); pre[L] = 0; } }
                }
                for (n = 0; n < 2; n++) {
                    wsprintfW(q, L"%s%s", pre, sa[n]);
                    if (RegOpenKeyExW(it->root, q, 0, KEY_SET_VALUE, &k) == ERROR_SUCCESS) { RegDeleteValueW(k, r->vname); RegCloseKey(k); }
                }
            }
            break;
        }
        case K_STORE: {
            const wchar_t *pfn = wcsrchr(it->path, L'\\');
            if (!pfn || !SafePath(it->path)) break;
            pfn++;
            if (g_all && g_prof[it->pi].sid[0])           /* удаление пакета именно для этого пользователя */
                wsprintfW(cmd, L"powershell.exe -NoProfile -ExecutionPolicy Bypass -Command \"Get-AppxPackage -AllUsers | Where-Object { $_.PackageFamilyName -eq '%s' } | ForEach-Object { Remove-AppxPackage -Package $_.PackageFullName -User '%s' }\"", pfn, g_prof[it->pi].sid);
            else
                wsprintfW(cmd, L"powershell.exe -NoProfile -ExecutionPolicy Bypass -Command \"Get-AppxPackage | Where-Object { $_.PackageFamilyName -eq '%s' } | Remove-AppxPackage\"", pfn);
            Run(cmd, 180000);
            if (GetFileAttributesW(it->path) != INVALID_FILE_ATTRIBUTES) DelTree(it->path, NULL, 0);
            break;
        }
        case K_OLDVER:
            if (SafePath(it->path)) OldVersions(it->path, 1); else Log(L"  refused: path failed the safety check");
            break;
        case K_GLOB:
            if (SafePath(it->path)) { DelGlob(it->path); if (StrStrIW(it->path, L"\\Startup\\")) DropApproved(it); }
            else Log(L"  refused: path failed the safety check");
            break;
        default: {
            DWORD a = GetFileAttributesW(it->path);
            if (a == INVALID_FILE_ATTRIBUTES) break;
            if (!SafePath(it->path)) { Log(L"  refused: path failed the safety check"); break; }
            if (a & FILE_ATTRIBUTE_REPARSE_POINT) {
                if (a & FILE_ATTRIBUTE_DIRECTORY) RemoveDirectoryW(it->path); else DelFile(it->path);
            } else if (a & FILE_ATTRIBUTE_DIRECTORY) DelTree(it->path, it->keep, 1);
            else DelFile(it->path);
        }
        }
    }
    wsprintfW(t, L"=== done: failed %d, pending reboot %d ===", g_failed, g_pending);
    Log(t);
    if (g_log != INVALID_HANDLE_VALUE) { CloseHandle(g_log); g_log = INVALID_HANDLE_VALUE; }
    PostMessageW(hMain, WM_CLEANDONE, 0, 0);
    return 0;
}

static void StartClean(void)
{
    wchar_t msg[1400], sz[40];
    int i, danger = 0;
    HANDLE t;
    if (g_busy) return;
    UpdateTotals();
    if (!g_cnt) { MessageBoxW(hMain, TX(ST_NOSEL), APPNAME, MB_OK | MB_ICONINFORMATION); return; }
    for (i = 0; i < g_n; i++)
        if (g_items[i].found && g_items[i].checked && g_items[i].danger) danger = 1;
    Fmt(g_total, sz);
    Fm(msg, 1400, ST_CONFIRM, g_cnt, FA(sz), FA(g_all ? TX(ST_CONF_ALL) : L""), FA(danger ? TX(ST_CONF_DANGER) : L""));
    if (MessageBoxW(hMain, msg, APPNAME, MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2) != IDYES) return;
    g_failed = g_pending = 0;
    SetBusy(1);
    t = CreateThread(NULL, 0, CleanThread, NULL, 0, NULL);
    if (t) CloseHandle(t); else { SetBusy(0); SetStatus(TX(ST_CLEANFAIL)); }
}

/* ---------- окно ---------- */

/* Подписывает все элементы окна на текущем языке */
static void ApplyLang(void)
{
    LVCOLUMNW lc;
    int i, sel = (int)SendMessageW(hCombo, CB_GETCURSEL, 0, 0);
    if (sel < 0) sel = 0;
    SetWindowTextW(hLbl, TX(ST_LEVEL_LBL));
    SetWindowTextW(hChk, TX(ST_ALLPROF));
    SetWindowTextW(hBtnScan, TX(ST_BTN_SCAN));
    SetWindowTextW(hBtnKill, TX(ST_BTN_KILL));
    SetWindowTextW(hBtnClean, TX(ST_BTN_CLEAN));
    SendMessageW(hCombo, CB_RESETCONTENT, 0, 0);
    for (i = 0; i < 4; i++) SendMessageW(hCombo, CB_ADDSTRING, 0, (LPARAM)TX(ST_LV1 + i));
    SendMessageW(hCombo, CB_SETCURSEL, sel, 0);
    memset(&lc, 0, sizeof lc);
    lc.mask = LVCF_TEXT;
    for (i = 0; i < 4; i++) { lc.pszText = (LPWSTR)TX(ST_COL_WHAT + i); ListView_SetColumn(hList, i, &lc); }
}


static LRESULT CALLBACK WndProc(HWND hw, UINT m, WPARAM wp, LPARAM lp)
{
    switch (m) {
    case WM_CREATE: {
        NONCLIENTMETRICSW ncm;
        LVCOLUMNW lc;
        int i;
        HWND ctl[9];
        hMain = hw;
        hLbl = CreateWindowW(L"STATIC", L"", WS_CHILD | WS_VISIBLE, 0, 0, 10, 10, hw, 0, 0, 0);
        hCombo = CreateWindowW(L"COMBOBOX", 0, WS_CHILD | WS_VISIBLE | WS_TABSTOP | CBS_DROPDOWNLIST | WS_VSCROLL,
                               0, 0, 10, 10, hw, (HMENU)(INT_PTR)ID_COMBO, 0, 0);
        hLang = CreateWindowW(L"COMBOBOX", 0, WS_CHILD | WS_VISIBLE | WS_TABSTOP | CBS_DROPDOWNLIST | WS_VSCROLL,
                              0, 0, 10, 10, hw, (HMENU)(INT_PTR)ID_LANG, 0, 0);
        hList = CreateWindowExW(WS_EX_CLIENTEDGE, WC_LISTVIEW, 0,
                                WS_CHILD | WS_VISIBLE | WS_TABSTOP | LVS_REPORT | LVS_SHOWSELALWAYS | LVS_SINGLESEL,
                                0, 0, 10, 10, hw, (HMENU)(INT_PTR)ID_LIST, 0, 0);
        hChk = CreateWindowW(L"BUTTON", L"",
                             WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX, 0, 0, 10, 10, hw, (HMENU)(INT_PTR)ID_ALL, 0, 0);
        hStatus = CreateWindowW(L"STATIC", L"", WS_CHILD | WS_VISIBLE, 0, 0, 10, 10, hw, 0, 0, 0);
        hBtnScan = CreateWindowW(L"BUTTON", L"", WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                                 0, 0, 10, 10, hw, (HMENU)(INT_PTR)ID_SCAN, 0, 0);
        hBtnKill = CreateWindowW(L"BUTTON", L"", WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                                 0, 0, 10, 10, hw, (HMENU)(INT_PTR)ID_KILL, 0, 0);
        hBtnClean = CreateWindowW(L"BUTTON", L"", WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                                  0, 0, 10, 10, hw, (HMENU)(INT_PTR)ID_CLEAN, 0, 0);
        memset(&ncm, 0, sizeof ncm);
        ncm.cbSize = sizeof ncm;
        SystemParametersInfoW(SPI_GETNONCLIENTMETRICS, sizeof ncm, &ncm, 0);
        g_font = CreateFontIndirectW(&ncm.lfMessageFont);
        ctl[0] = hLbl; ctl[1] = hCombo; ctl[2] = hList; ctl[3] = hStatus; ctl[4] = hBtnScan; ctl[5] = hBtnKill; ctl[6] = hBtnClean;
        ctl[7] = hChk; ctl[8] = hLang;
        for (i = 0; i < 9; i++) SendMessageW(ctl[i], WM_SETFONT, (WPARAM)g_font, TRUE);
        if (g_startall && IsElevated()) { g_all = 1; SendMessageW(hChk, BM_SETCHECK, BST_CHECKED, 0); }
        SendMessageW(hCombo, CB_SETCURSEL, 0, 0);
        for (i = 0; i < NLANG; i++) {
            wchar_t nm[32];
            MultiByteToWideChar(CP_UTF8, 0, g_lname[i], -1, nm, 32);
            SendMessageW(hLang, CB_ADDSTRING, 0, (LPARAM)nm);
        }
        SendMessageW(hLang, CB_SETCURSEL, g_lang, 0);
        ListView_SetExtendedListViewStyle(hList, LVS_EX_CHECKBOXES | LVS_EX_FULLROWSELECT | LVS_EX_DOUBLEBUFFER);
        memset(&lc, 0, sizeof lc);
        lc.mask = LVCF_TEXT | LVCF_WIDTH;
        lc.cx = S(320); lc.pszText = L"";  ListView_InsertColumn(hList, 0, &lc);
        lc.cx = S(100); lc.pszText = L"";  ListView_InsertColumn(hList, 1, &lc);
        lc.cx = S(90);  lc.pszText = L"";  ListView_InsertColumn(hList, 2, &lc);
        lc.cx = S(40);  lc.pszText = L"";  ListView_InsertColumn(hList, 3, &lc);
        ApplyLang();
        PostMessageW(hw, WM_COMMAND, ID_SCAN, 0);
        return 0;
    }
    case WM_SIZE: {
        int w = LOWORD(lp), h = HIWORD(lp), mg = S(10), bh = S(28), top = S(72), gap = S(8);
        int by = h - mg - bh, sy = by - gap - bh, lh = sy - gap - top, bw = (w - 2 * mg - 2 * gap) / 3;
        if (w == 0 || h == 0) return 0;
        MoveWindow(hLbl, mg, mg + S(4), S(70), S(22), TRUE);
        MoveWindow(hCombo, mg + S(74), mg, w - 2 * mg - S(74) - S(8) - S(130), S(240), TRUE);
        MoveWindow(hLang, w - mg - S(130), mg, S(130), S(240), TRUE);
        MoveWindow(hChk, mg, mg + S(32), w - 2 * mg, S(24), TRUE);
        MoveWindow(hList, mg, top, w - 2 * mg, lh, TRUE);
        MoveWindow(hStatus, mg, sy + S(4), w - 2 * mg, bh, TRUE);
        MoveWindow(hBtnScan, mg, by, bw, bh, TRUE);
        MoveWindow(hBtnKill, mg + bw + gap, by, bw, bh, TRUE);
        MoveWindow(hBtnClean, mg + 2 * (bw + gap), by, bw, bh, TRUE);
        ListView_SetColumnWidth(hList, 0, w - 2 * mg - S(100) - S(90) - S(40) - S(30));
        return 0;
    }
    case WM_COMMAND:
        switch (LOWORD(wp)) {
        case ID_COMBO: if (HIWORD(wp) == CBN_SELCHANGE) ApplyLevel(); break;
        case ID_LANG:
            if (HIWORD(wp) == CBN_SELCHANGE && !g_busy) {
                int l = (int)SendMessageW(hLang, CB_GETCURSEL, 0, 0);
                if (l >= 0 && l < NLANG && l != g_lang) {
                    g_pop = 1; ListView_DeleteAllItems(hList); g_pop = 0;
                    g_n = 0;                              /* подписи пунктов указывают в таблицу строк: пересобираем */
                    LoadLang(l);
                    ApplyLang();
                    g_refocus = 1;
                    StartScan();
                }
            }
            break;
        case ID_ALL: {
            int on = (SendMessageW(hChk, BM_GETCHECK, 0, 0) == BST_CHECKED);
            if (g_busy) { SendMessageW(hChk, BM_SETCHECK, on ? BST_UNCHECKED : BST_CHECKED, 0); break; }
            if (on && !IsElevated()) {
                SendMessageW(hChk, BM_SETCHECK, BST_UNCHECKED, 0);
                if (MessageBoxW(hw, TX(ST_ELEV), APPNAME, MB_YESNO | MB_ICONQUESTION) == IDYES) {
                    if ((INT_PTR)ShellExecuteW(hw, L"runas", g_exepath, L"/all", g_exedir, SW_SHOWNORMAL) > 32) DestroyWindow(hw);
                }
                break;
            }
            g_all = on;
            StartScan();
            break;
        }
        case ID_SCAN:  StartScan(); break;
        case ID_CLEAN: StartClean(); break;
        case ID_KILL: {
            int n;
            if (g_busy) break;
            SetCursor(LoadCursor(0, IDC_WAIT));
            n = CloseRoblox();
            SetCursor(LoadCursor(0, IDC_ARROW));
            if (n) { wchar_t t[80]; SetStatus(Fm(t, 80, ST_KILLED, n, 0, 0, 0)); }
            else SetStatus(TX(ST_NOPROC));
            break;
        }
        }
        return 0;
    case WM_NOTIFY: {
        NMHDR *nh = (NMHDR *)lp;
        if (nh->hwndFrom == hList && nh->code == LVN_ITEMCHANGED && !g_pop) {
            NMLISTVIEW *nl = (NMLISTVIEW *)lp;
            if ((nl->uChanged & LVIF_STATE) && ((nl->uNewState ^ nl->uOldState) & LVIS_STATEIMAGEMASK)) UpdateTotals();
        }
        return 0;
    }
    case WM_SCANDONE:
        SetBusy(0);
        Populate();
        return 0;
    case WM_CLEANDONE: {
        wchar_t msg[600], sz[40];
        Fmt(g_total, sz);
        SetBusy(0);
        Fm(msg, 600, ST_DONE, FA(sz), g_failed, g_pending, FA(g_failed ? TX(ST_DONE_BUSY) : L""));
        MessageBoxW(hw, msg, APPNAME, MB_OK | MB_ICONINFORMATION);
        StartScan();
        return 0;
    }
    case WM_CLOSE:
        if (g_busy) { MessageBoxW(hw, TX(ST_BUSYMSG), APPNAME, MB_OK | MB_ICONINFORMATION); return 0; }
        DestroyWindow(hw);
        return 0;
    case WM_DESTROY:
        UnloadHives();
        PostQuitMessage(0);
        return 0;
    }
    return DefWindowProcW(hw, m, wp, lp);
}

int WINAPI wWinMain(HINSTANCE hi, HINSTANCE hp, LPWSTR cl, int sc)
{
    INITCOMMONCONTROLSEX ic;
    WNDCLASSEXW wc;
    HDC dc;
    MSG msg;
    wchar_t *s;
    (void)hp; (void)sc;
    g_startall = (cl && wcsstr(cl, L"/all")) ? 1 : 0;
    g_items = (Item *)HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, sizeof(Item) * MAXITEMS);
    g_prof = (Prof *)HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, sizeof(Prof) * MAXPROF);
    g_run = (RunInfo *)HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, sizeof(RunInfo) * MAXRUN);
    g_sbuf = (wchar_t *)HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, SBUF_N * sizeof(wchar_t));
    if (!g_items || !g_prof || !g_run || !g_sbuf) return 1;
    LoadLang(DetectLang());
    ic.dwSize = sizeof ic; ic.dwICC = ICC_LISTVIEW_CLASSES;
    InitCommonControlsEx(&ic);
    dc = GetDC(0);
    g_dpi = GetDeviceCaps(dc, LOGPIXELSX);
    ReleaseDC(0, dc);
    GetModuleFileNameW(0, g_exedir, PL);
    wcsncpy(g_exepath, g_exedir, PL - 1);
    s = wcsrchr(g_exedir, L'\\');
    if (s) *s = 0;
    memset(&wc, 0, sizeof wc);
    wc.cbSize = sizeof wc;
    wc.lpfnWndProc = WndProc; wc.hInstance = hi;
    wc.hCursor = LoadCursor(0, IDC_ARROW);
    wc.hIcon = (HICON)LoadImageW(hi, MAKEINTRESOURCEW(1), IMAGE_ICON, GetSystemMetrics(SM_CXICON), GetSystemMetrics(SM_CYICON), LR_SHARED);
    wc.hIconSm = (HICON)LoadImageW(hi, MAKEINTRESOURCEW(1), IMAGE_ICON, GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON), LR_SHARED);
    wc.hbrBackground = (HBRUSH)(COLOR_BTNFACE + 1);
    wc.lpszClassName = L"RbxCleanWnd";
    RegisterClassExW(&wc);
    CreateWindowExW(0, L"RbxCleanWnd", APPNAME, WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                    CW_USEDEFAULT, CW_USEDEFAULT, S(760), S(540), 0, 0, hi, 0);
    while (GetMessageW(&msg, 0, 0, 0) > 0) { TranslateMessage(&msg); DispatchMessageW(&msg); }
    return (int)msg.wParam;
}
