/* lang.h - таблица строк интерфейса. Сгенерировано tools/genlang.py, руками не править. UTF-8. */
#ifndef RBX_LANG_H
#define RBX_LANG_H

enum {
    ST_LEVEL_LBL,
    ST_LV1,
    ST_LV2,
    ST_LV3,
    ST_LV4,
    ST_ALLPROF,
    ST_BTN_SCAN,
    ST_BTN_KILL,
    ST_BTN_CLEAN,
    ST_COL_WHAT,
    ST_COL_PROF,
    ST_COL_SIZE,
    ST_COL_LV,
    ST_SYSTEM,
    ST_REGISTRY,
    ST_NONE,
    ST_SELECTED,
    ST_SCANNING,
    ST_SCANFAIL,
    ST_CLEANFAIL,
    ST_CLOSING,
    ST_DELETING,
    ST_KILLED,
    ST_NOPROC,
    ST_NOSEL,
    ST_CONFIRM,
    ST_CONF_ALL,
    ST_CONF_DANGER,
    ST_DONE,
    ST_DONE_BUSY,
    ST_BUSYMSG,
    ST_ELEV,
    ST_UNIT_GB,
    ST_UNIT_MB,
    ST_UNIT_KB,
    ST_UNIT_B,
    ST_ADMIN,
    ST_OLDVER,
    ST_LOGS,
    ST_DOWNLOADS,
    ST_CACHE,
    ST_CACHEDB,
    ST_TEMP,
    ST_DUMPS,
    ST_LOCALSTORE,
    ST_CLIENTSET,
    ST_GBS,
    ST_GS,
    ST_PLUGINS,
    ST_AUTOSAVES,
    ST_DOCS,
    ST_DOCS_OD,
    ST_ROOTDIR,
    ST_REG,
    ST_REG_PROTO,
    ST_REG_UNINST,
    ST_STARTMENU,
    ST_DESK,
    ST_DESK_OD,
    ST_STARTUP_LNK,
    ST_RUN,
    ST_PFOLD,
    ST_PFALL,
    ST_STORE,
    ST_LAUNCHER,
    ST_STARTUP_STRAP,
    NSTR
};

#define NLANG 11
#define SBUF_N 2476          /* wchar_t: самый длинный языковой набор */
static const char *const g_lname[NLANG] = { "English", "Русский", "Polski", "Deutsch", "Español", "Português (BR)", "Français", "Türkçe", "中文", "日本語", "한국어" };
static const WORD g_lid[NLANG] = { LANG_ENGLISH, LANG_RUSSIAN, LANG_POLISH, LANG_GERMAN, LANG_SPANISH, LANG_PORTUGUESE, LANG_FRENCH, LANG_TURKISH, LANG_CHINESE, LANG_JAPANESE, LANG_KOREAN };

static const unsigned short g_off[NLANG][NSTR] = {
    { /* en */ 0, 7, 46, 95, 147, 203, 246, 251, 264, 279, 295, 303, 308, 311, 320, 329, 353, 387, 399, 425, 454, 482, 495, 526, 559, 577, 726, 751, 823, 907, 1022, 1064, 1157, 1172, 1187, 1196, 1204, 1230, 1273, 1285, 1314, 1343, 1373, 1398, 1417, 1450, 1471, 1502, 1518, 1545, 1574, 1620, 1658, 1698, 1711, 1733, 1766, 1792, 1813, 1837, 1885, 1911, 1932, 1966, 2013, 2039 },
    { /* ru */ 2061, 2077, 2147, 2242, 2315, 2405, 2507, 2530, 2552, 2588, 2614, 2629, 2642, 2648, 2665, 2678, 2719, 2772, 2792, 2857, 2912, 2956, 2973, 3021, 3076, 3110, 3372, 3434, 3564, 3726, 3926, 3973, 4167, 4184, 4201, 4212, 4221, 4275, 4357, 4381, 4425, 4463, 4509, 4553, 4582, 4644, 4711, 4769, 4809, 4855, 4915, 4988, 5038, 5092, 5109, 5143, 5190, 5231, 5277, 5303, 5371, 5414, 5448, 5486, 5543, 5582 },
    { /* pl */ 5624, 5632, 5691, 5744, 5795, 5856, 5913, 5920, 5935, 5956, 5978, 5985, 5993, 311, 5998, 6006, 6038, 6076, 6090, 6129, 6169, 6199, 6212, 6247, 6284, 6304, 6464, 6504, 6575, 6689, 6821, 6853, 6962, 6977, 1187, 1196, 6992, 7017, 7058, 7071, 7105, 7148, 7189, 7220, 7241, 7277, 7309, 7341, 7361, 7389, 7420, 7467, 7506, 7544, 7556, 7579, 7611, 7637, 7660, 7682, 7727, 7755, 7775, 7803, 7844, 7870 },
    { /* de */ 7892, 7899, 7953, 8009, 8079, 8141, 8197, 8205, 8220, 8239, 5978, 8257, 8265, 8270, 8279, 8293, 8323, 8362, 8373, 8413, 8460, 8495, 8508, 8539, 8572, 8592, 8754, 8783, 8869, 8956, 9107, 9141, 6962, 6977, 1187, 1196, 9251, 9287, 9330, 9348, 9377, 9408, 9447, 9480, 9503, 9538, 9572, 9608, 9630, 9658, 9696, 9743, 9782, 9823, 9841, 9869, 9910, 9936, 9961, 9989, 7727, 10040, 10063, 10095, 10144, 10179 },
    { /* es */ 10208, 10215, 10270, 10323, 10387, 10451, 10506, 10515, 10529, 10548, 10564, 10571, 10579, 10584, 10594, 10603, 10640, 10683, 10697, 10730, 10762, 10793, 10808, 10843, 10884, 10910, 11096, 11133, 11229, 11328, 11455, 11492, 6962, 6977, 1187, 1196, 11595, 11621, 11683, 11705, 11739, 11772, 11823, 11860, 11889, 11930, 11961, 11994, 12011, 12046, 12082, 12133, 12171, 12217, 12230, 12253, 12296, 12328, 12362, 12392, 12461, 12498, 12525, 12557, 12601, 12627 },
    { /* pt */ 12670, 12678, 12727, 12787, 12842, 12902, 12953, 12963, 12979, 12999, 10564, 13017, 13025, 10584, 10594, 13031, 13070, 13115, 13130, 13174, 13212, 13244, 13258, 13294, 13335, 13353, 13523, 13558, 13659, 13774, 13899, 13941, 6962, 6977, 1187, 1196, 14037, 14061, 14116, 14132, 14165, 14197, 14245, 14284, 14313, 14352, 14391, 14432, 14456, 14487, 14535, 14586, 14625, 12217, 12230, 14668, 14711, 14741, 14773, 14795, 14847, 14881, 14906, 14937, 14980, 15007 },
    { /* fr */ 15038, 15047, 15103, 15164, 15222, 15272, 15333, 15342, 15356, 15379, 5978, 15401, 10579, 15408, 15419, 15428, 15461, 15502, 15513, 15545, 15580, 15614, 15631, 15664, 15697, 15723, 15908, 15946, 16048, 16154, 16283, 16332, 16455, 16470, 16485, 16494, 16502, 16534, 16597, 16616, 16656, 16691, 16744, 16782, 16810, 16852, 16886, 16926, 16946, 16976, 17023, 17072, 17113, 17155, 17169, 17193, 17238, 17270, 17295, 17321, 17376, 17406, 17435, 17469, 17517, 17536 },
    { /* tr */ 17563, 17571, 17627, 17680, 17740, 17809, 17857, 17862, 17877, 17898, 5978, 17911, 17917, 17921, 17930, 17945, 17969, 18009, 18023, 18048, 18075, 18110, 18124, 18157, 18188, 18213, 18396, 18430, 18512, 18613, 18758, 18798, 6962, 6977, 1187, 1196, 18914, 18935, 18979, 19001, 19034, 19067, 19109, 19142, 19169, 19208, 19239, 19267, 19281, 19325, 19378, 19437, 19488, 19534, 19553, 19583, 19619, 19654, 19679, 19703, 19761, 19792, 19823, 19859, 19906, 19941 },
    { /* zh */ 19972, 19982, 20029, 20078, 20142, 20191, 20243, 20250, 20264, 20280, 20299, 20312, 20319, 20326, 20339, 20349, 20376, 20411, 20427, 20449, 20471, 20501, 20519, 20551, 20590, 20615, 20757, 20792, 20872, 20949, 21052, 21086, 1157, 1172, 1187, 1196, 21187, 21215, 21252, 21268, 21302, 21329, 21357, 21384, 21404, 21441, 21463, 21485, 21498, 21530, 21568, 21616, 21660, 21710, 21725, 21747, 21772, 21804, 21828, 21857, 21913, 21942, 21963, 22000, 22051, 22078 },
    { /* ja */ 22106, 22117, 22179, 22249, 22337, 22410, 22483, 22496, 22513, 22535, 22557, 22576, 308, 22586, 22601, 22617, 22670, 22707, 22726, 22775, 22833, 22871, 22885, 22929, 22983, 23020, 23227, 23282, 23399, 23519, 23719, 23774, 1157, 1172, 1187, 1196, 23914, 23945, 24015, 24043, 24095, 24137, 24198, 24234, 24269, 24327, 24367, 24404, 24417, 24470, 24520, 24603, 24656, 24729, 24749, 24785, 24839, 24888, 24935, 24972, 25054, 25094, 25127, 25172, 25232, 25280 },
    { /* ko */ 25331, 25339, 25388, 25450, 25524, 25580, 25633, 25640, 25654, 25675, 25689, 25699, 25706, 25713, 25725, 25741, 25782, 25814, 25828, 25866, 25904, 25947, 25962, 26002, 26053, 26087, 26290, 26326, 26426, 26531, 26688, 26747, 1157, 1172, 1187, 1196, 26892, 26919, 26975, 26998, 27039, 27070, 27113, 27141, 27165, 27213, 27246, 27274, 27288, 27324, 27361, 27412, 27454, 27501, 27521, 27554, 27588, 27617, 27649, 27678, 27738, 27776, 27798, 27837, 27889, 27914 },
};

static const char g_blob[] =
    "Level:\0"  /* 0 */
    "1 · Light — cache, logs, temp files\0"  /* 7 */
    "2 · Medium — + settings and local client data\0"  /* 46 */
    "3 · Full — + client, Studio, registry, shortcuts\0"  /* 95 */
    "4 · Radical — + Store version, third-party launchers\0"  /* 147 */
    "All user profiles (requires administrator)\0"  /* 203 */
    "Scan\0"  /* 246 */
    "Close Roblox\0"  /* 251 */
    "Clean selected\0"  /* 264 */
    "What is removed\0"  /* 279 */
    "Profile\0"  /* 295 */
    "Size\0"  /* 303 */
    "Lv\0"  /* 308 */
    "(system)\0"  /* 311 */
    "registry\0"  /* 320 */
    "No Roblox traces found.\0"  /* 329 */
    "Selected: %1!u!, will free ≈ %2\0"  /* 353 */
    "Scanning…\0"  /* 387 */
    "Could not start the scan.\0"  /* 399 */
    "Could not start the cleanup.\0"  /* 425 */
    "Closing Roblox processes…\0"  /* 454 */
    "Removing: %1\0"  /* 482 */
    "Roblox processes closed: %1!u!\0"  /* 495 */
    "No Roblox processes are running.\0"  /* 526 */
    "Nothing selected.\0"  /* 559 */
    "Items to remove: %1!u!\nWill free about: %2%3\n\nRoblox processes will be closed. Deletion is permanent (nothing goes to the Recycle Bin).%4\n\nContinue?\0"  /* 577 */
    "\nMode: all user profiles\0"  /* 726 */
    "\n\nWARNING: your Studio data (projects, plugins, autosaves) is selected!\0"  /* 751 */
    "Done. Freed about: %1\nCould not remove: %2!u!\nWill be removed after reboot: %3!u!%4\0"  /* 823 */
    "\n\nSome files are in use. Close the programs that hold them and run the cleanup again. Details are in rbxclean.log.\0"  /* 907 */
    "An operation is in progress, please wait.\0"  /* 1022 */
    "Cleaning other profiles requires administrator rights.\nRestart the program as administrator?\0"  /* 1064 */
    "%1!u!.%2!u! GB\0"  /* 1157 */
    "%1!u!.%2!u! MB\0"  /* 1172 */
    "%1!u! KB\0"  /* 1187 */
    "%1!u! B\0"  /* 1196 */
    " (requires administrator)\0"  /* 1204 */
    "Old client versions (the newest one stays)\0"  /* 1230 */
    "Client logs\0"  /* 1273 */
    "Client downloads (Downloads)\0"  /* 1285 */
    "Resource cache (rbx-storage)\0"  /* 1314 */
    "Resource cache database files\0"  /* 1343 */
    "Roblox temp files (Temp)\0"  /* 1373 */
    "Roblox crash dumps\0"  /* 1398 */
    "Client local data (LocalStorage)\0"  /* 1417 */
    "User client settings\0"  /* 1450 */
    "Graphics and controls settings\0"  /* 1471 */
    "Global settings\0"  /* 1502 */
    "Studio plugins (YOUR DATA)\0"  /* 1518 */
    "Studio autosaves (YOUR DATA)\0"  /* 1545 */
    "Documents\\Roblox: Studio projects (YOUR DATA)\0"  /* 1574 */
    "OneDrive\\Documents\\Roblox (YOUR DATA)\0"  /* 1620 */
    "Roblox folder: client, Studio, versions\0"  /* 1658 */
    "Registry: %1\0"  /* 1698 */
    "Registry: protocol %1\0"  /* 1711 */
    "Registry: uninstall entry for %1\0"  /* 1733 */
    "Start menu: Roblox folder\0"  /* 1766 */
    "Desktop shortcut: %1\0"  /* 1792 */
    "Shortcut (OneDrive): %1\0"  /* 1813 */
    "Startup: Roblox shortcuts in the Startup folder\0"  /* 1837 */
    "Startup (%1): %2 → %3%4\0"  /* 1885 */
    "Old versions in %1%2\0"  /* 1911 */
    "Roblox in %1: the entire client%2\0"  /* 1932 */
    "Roblox from Microsoft Store (package and data)\0"  /* 1966 */
    "%1 (third-party launcher)\0"  /* 2013 */
    "Startup: %1 shortcuts\0"  /* 2039 */
    "Уровень:\0"  /* 2061 */
    "1 · Лёгкая — кэш, логи, временные файлы\0"  /* 2077 */
    "2 · Средняя — + настройки и локальные данные клиента\0"  /* 2147 */
    "3 · Полная — + клиент, Studio, реестр, ярлыки\0"  /* 2242 */
    "4 · Радикальная — + Store-версия, сторонние лаунчеры\0"  /* 2315 */
    "Все профили пользователей (нужны права администратора)\0"  /* 2405 */
    "Сканировать\0"  /* 2507 */
    "Закрыть Roblox\0"  /* 2530 */
    "Очистить выбранное\0"  /* 2552 */
    "Что удаляется\0"  /* 2588 */
    "Профиль\0"  /* 2614 */
    "Размер\0"  /* 2629 */
    "Ур.\0"  /* 2642 */
    "(система)\0"  /* 2648 */
    "реестр\0"  /* 2665 */
    "Следов Roblox не найдено.\0"  /* 2678 */
    "Выбрано: %1!u!, освободится ≈ %2\0"  /* 2719 */
    "Сканирую…\0"  /* 2772 */
    "Не удалось запустить сканирование.\0"  /* 2792 */
    "Не удалось запустить очистку.\0"  /* 2857 */
    "Закрываю процессы Roblox…\0"  /* 2912 */
    "Удаляю: %1\0"  /* 2956 */
    "Закрыто процессов Roblox: %1!u!\0"  /* 2973 */
    "Запущенных процессов Roblox нет.\0"  /* 3021 */
    "Ничего не выбрано.\0"  /* 3076 */
    "Будет удалено объектов: %1!u!\nОсвободится примерно: %2%3\n\nПроцессы Roblox будут закрыты. Удаление необратимо (в корзину не отправляется).%4\n\nПродолжить?\0"  /* 3110 */
    "\nРежим: все профили пользователей\0"  /* 3372 */
    "\n\nВНИМАНИЕ: отмечены ваши данные Studio (проекты, плагины, автосохранения)!\0"  /* 3434 */
    "Готово. Освобождено примерно: %1\nНе удалось удалить: %2!u!\nУдалится после перезагрузки: %3!u!%4\0"  /* 3564 */
    "\n\nЧасть файлов занята. Закройте программы, которые их держат, и запустите очистку снова. Подробности в rbxclean.log.\0"  /* 3726 */
    "Идёт операция, подождите.\0"  /* 3926 */
    "Для чистки других профилей нужны права администратора.\nПерезапустить программу от имени администратора?\0"  /* 3973 */
    "%1!u!,%2!u! ГБ\0"  /* 4167 */
    "%1!u!,%2!u! МБ\0"  /* 4184 */
    "%1!u! КБ\0"  /* 4201 */
    "%1!u! Б\0"  /* 4212 */
    " (нужны права администратора)\0"  /* 4221 */
    "Старые версии клиента (самая новая остаётся)\0"  /* 4275 */
    "Логи клиента\0"  /* 4357 */
    "Загрузки клиента (Downloads)\0"  /* 4381 */
    "Кэш ресурсов (rbx-storage)\0"  /* 4425 */
    "Файлы базы кэша ресурсов\0"  /* 4463 */
    "Временные файлы Roblox (Temp)\0"  /* 4509 */
    "Дампы сбоев Roblox\0"  /* 4553 */
    "Локальные данные клиента (LocalStorage)\0"  /* 4582 */
    "Пользовательские настройки клиента\0"  /* 4644 */
    "Настройки графики и управления\0"  /* 4711 */
    "Глобальные настройки\0"  /* 4769 */
    "Плагины Studio (ВАШИ ДАННЫЕ)\0"  /* 4809 */
    "Автосохранения Studio (ВАШИ ДАННЫЕ)\0"  /* 4855 */
    "Документы\\Roblox: проекты Studio (ВАШИ ДАННЫЕ)\0"  /* 4915 */
    "OneDrive\\Documents\\Roblox (ВАШИ ДАННЫЕ)\0"  /* 4988 */
    "Папка Roblox: клиент, Studio, версии\0"  /* 5038 */
    "Реестр: %1\0"  /* 5092 */
    "Реестр: протокол %1\0"  /* 5109 */
    "Реестр: запись удаления %1\0"  /* 5143 */
    "Меню «Пуск»: папка Roblox\0"  /* 5190 */
    "Ярлык на рабочем столе: %1\0"  /* 5231 */
    "Ярлык (OneDrive): %1\0"  /* 5277 */
    "Автозагрузка: ярлыки Roblox в папке Startup\0"  /* 5303 */
    "Автозагрузка (%1): %2 → %3%4\0"  /* 5371 */
    "Старые версии в %1%2\0"  /* 5414 */
    "Roblox в %1: весь клиент%2\0"  /* 5448 */
    "Roblox из Microsoft Store (пакет и данные)\0"  /* 5486 */
    "%1 (сторонний лаунчер)\0"  /* 5543 */
    "Автозагрузка: ярлыки %1\0"  /* 5582 */
    "Poziom:\0"  /* 5624 */
    "1 · Lekki — pamięć podręczna, logi, pliki tymczasowe\0"  /* 5632 */
    "2 · Średni — + ustawienia i lokalne dane klienta\0"  /* 5691 */
    "3 · Pełny — + klient, Studio, rejestr, skróty\0"  /* 5744 */
    "4 · Radykalny — + wersja ze Sklepu, zewnętrzne launchery\0"  /* 5795 */
    "Wszystkie profile użytkowników (wymaga administratora)\0"  /* 5856 */
    "Skanuj\0"  /* 5913 */
    "Zamknij Roblox\0"  /* 5920 */
    "Wyczyść zaznaczone\0"  /* 5935 */
    "Co zostanie usunięte\0"  /* 5956 */
    "Profil\0"  /* 5978 */
    "Rozmiar\0"  /* 5985 */
    "Poz.\0"  /* 5993 */
    "rejestr\0"  /* 5998 */
    "Nie znaleziono śladów Roblox.\0"  /* 6006 */
    "Zaznaczono: %1!u!, zwolni się ≈ %2\0"  /* 6038 */
    "Skanowanie…\0"  /* 6076 */
    "Nie udało się uruchomić skanowania.\0"  /* 6090 */
    "Nie udało się uruchomić czyszczenia.\0"  /* 6129 */
    "Zamykanie procesów Roblox…\0"  /* 6169 */
    "Usuwanie: %1\0"  /* 6199 */
    "Zamknięto procesów Roblox: %1!u!\0"  /* 6212 */
    "Brak uruchomionych procesów Roblox.\0"  /* 6247 */
    "Nic nie zaznaczono.\0"  /* 6284 */
    "Elementów do usunięcia: %1!u!\nZwolni się około: %2%3\n\nProcesy Roblox zostaną zamknięte. Usuwanie jest trwałe (nic nie trafia do Kosza).%4\n\nKontynuować?\0"  /* 6304 */
    "\nTryb: wszystkie profile użytkowników\0"  /* 6464 */
    "\n\nUWAGA: zaznaczono Twoje dane Studio (projekty, wtyczki, autozapisy)!\0"  /* 6504 */
    "Gotowe. Zwolniono około: %1\nNie udało się usunąć: %2!u!\nZostanie usunięte po ponownym uruchomieniu: %3!u!%4\0"  /* 6575 */
    "\n\nCzęść plików jest używana. Zamknij programy, które je blokują, i uruchom czyszczenie ponownie. Szczegóły w rbxclean.log.\0"  /* 6689 */
    "Trwa operacja, proszę czekać.\0"  /* 6821 */
    "Czyszczenie innych profili wymaga uprawnień administratora.\nUruchomić program ponownie jako administrator?\0"  /* 6853 */
    "%1!u!,%2!u! GB\0"  /* 6962 */
    "%1!u!,%2!u! MB\0"  /* 6977 */
    " (wymaga administratora)\0"  /* 6992 */
    "Stare wersje klienta (najnowsza zostaje)\0"  /* 7017 */
    "Logi klienta\0"  /* 7058 */
    "Pobrane pliki klienta (Downloads)\0"  /* 7071 */
    "Pamięć podręczna zasobów (rbx-storage)\0"  /* 7105 */
    "Pliki bazy pamięci podręcznej zasobów\0"  /* 7148 */
    "Pliki tymczasowe Roblox (Temp)\0"  /* 7189 */
    "Zrzuty awarii Roblox\0"  /* 7220 */
    "Lokalne dane klienta (LocalStorage)\0"  /* 7241 */
    "Ustawienia użytkownika klienta\0"  /* 7277 */
    "Ustawienia grafiki i sterowania\0"  /* 7309 */
    "Ustawienia globalne\0"  /* 7341 */
    "Wtyczki Studio (TWOJE DANE)\0"  /* 7361 */
    "Autozapisy Studio (TWOJE DANE)\0"  /* 7389 */
    "Dokumenty\\Roblox: projekty Studio (TWOJE DANE)\0"  /* 7420 */
    "OneDrive\\Documents\\Roblox (TWOJE DANE)\0"  /* 7467 */
    "Folder Roblox: klient, Studio, wersje\0"  /* 7506 */
    "Rejestr: %1\0"  /* 7544 */
    "Rejestr: protokół %1\0"  /* 7556 */
    "Rejestr: wpis odinstalowania %1\0"  /* 7579 */
    "Menu Start: folder Roblox\0"  /* 7611 */
    "Skrót na pulpicie: %1\0"  /* 7637 */
    "Skrót (OneDrive): %1\0"  /* 7660 */
    "Autostart: skróty Roblox w folderze Startup\0"  /* 7682 */
    "Autostart (%1): %2 → %3%4\0"  /* 7727 */
    "Stare wersje w %1%2\0"  /* 7755 */
    "Roblox w %1: cały klient%2\0"  /* 7775 */
    "Roblox z Microsoft Store (pakiet i dane)\0"  /* 7803 */
    "%1 (zewnętrzny launcher)\0"  /* 7844 */
    "Autostart: skróty %1\0"  /* 7870 */
    "Stufe:\0"  /* 7892 */
    "1 · Leicht — Cache, Protokolle, temporäre Dateien\0"  /* 7899 */
    "2 · Mittel — + Einstellungen und lokale Client-Daten\0"  /* 7953 */
    "3 · Vollständig — + Client, Studio, Registrierung, Verknüpfungen\0"  /* 8009 */
    "4 · Radikal — + Store-Version, Launcher von Drittanbietern\0"  /* 8079 */
    "Alle Benutzerprofile (Administratorrechte erforderlich)\0"  /* 8141 */
    "Scannen\0"  /* 8197 */
    "Roblox beenden\0"  /* 8205 */
    "Auswahl bereinigen\0"  /* 8220 */
    "Was entfernt wird\0"  /* 8239 */
    "Größe\0"  /* 8257 */
    "Stf.\0"  /* 8265 */
    "(System)\0"  /* 8270 */
    "Registrierung\0"  /* 8279 */
    "Keine Roblox-Spuren gefunden.\0"  /* 8293 */
    "Ausgewählt: %1!u!, frei werden ≈ %2\0"  /* 8323 */
    "Scanne …\0"  /* 8362 */
    "Der Scan konnte nicht gestartet werden.\0"  /* 8373 */
    "Die Bereinigung konnte nicht gestartet werden.\0"  /* 8413 */
    "Roblox-Prozesse werden beendet …\0"  /* 8460 */
    "Entferne: %1\0"  /* 8495 */
    "Roblox-Prozesse beendet: %1!u!\0"  /* 8508 */
    "Es laufen keine Roblox-Prozesse.\0"  /* 8539 */
    "Nichts ausgewählt.\0"  /* 8572 */
    "Zu entfernende Objekte: %1!u!\nEs werden etwa %2 frei%3\n\nRoblox-Prozesse werden beendet. Das Löschen ist endgültig (nichts landet im Papierkorb).%4\n\nFortfahren?\0"  /* 8592 */
    "\nModus: alle Benutzerprofile\0"  /* 8754 */
    "\n\nACHTUNG: Ihre Studio-Daten (Projekte, Plugins, Autospeicherungen) sind ausgewählt!\0"  /* 8783 */
    "Fertig. Etwa %1 freigegeben\nNicht entfernt: %2!u!\nWird nach Neustart entfernt: %3!u!%4\0"  /* 8869 */
    "\n\nEinige Dateien sind in Benutzung. Schließen Sie die Programme, die sie blockieren, und starten Sie die Bereinigung erneut. Details in rbxclean.log.\0"  /* 8956 */
    "Ein Vorgang läuft, bitte warten.\0"  /* 9107 */
    "Zum Bereinigen anderer Profile sind Administratorrechte erforderlich.\nProgramm als Administrator neu starten?\0"  /* 9141 */
    " (Administratorrechte erforderlich)\0"  /* 9251 */
    "Alte Client-Versionen (die neueste bleibt)\0"  /* 9287 */
    "Client-Protokolle\0"  /* 9330 */
    "Client-Downloads (Downloads)\0"  /* 9348 */
    "Ressourcen-Cache (rbx-storage)\0"  /* 9377 */
    "Datenbankdateien des Ressourcen-Caches\0"  /* 9408 */
    "Temporäre Roblox-Dateien (Temp)\0"  /* 9447 */
    "Roblox-Absturzabbilder\0"  /* 9480 */
    "Lokale Client-Daten (LocalStorage)\0"  /* 9503 */
    "Benutzereinstellungen des Clients\0"  /* 9538 */
    "Grafik- und Steuerungseinstellungen\0"  /* 9572 */
    "Globale Einstellungen\0"  /* 9608 */
    "Studio-Plugins (IHRE DATEN)\0"  /* 9630 */
    "Studio-Autospeicherungen (IHRE DATEN)\0"  /* 9658 */
    "Dokumente\\Roblox: Studio-Projekte (IHRE DATEN)\0"  /* 9696 */
    "OneDrive\\Documents\\Roblox (IHRE DATEN)\0"  /* 9743 */
    "Roblox-Ordner: Client, Studio, Versionen\0"  /* 9782 */
    "Registrierung: %1\0"  /* 9823 */
    "Registrierung: Protokoll %1\0"  /* 9841 */
    "Registrierung: Deinstallationseintrag %1\0"  /* 9869 */
    "Startmenü: Roblox-Ordner\0"  /* 9910 */
    "Desktop-Verknüpfung: %1\0"  /* 9936 */
    "Verknüpfung (OneDrive): %1\0"  /* 9961 */
    "Autostart: Roblox-Verknüpfungen im Ordner Startup\0"  /* 9989 */
    "Alte Versionen in %1%2\0"  /* 10040 */
    "Roblox in %1: gesamter Client%2\0"  /* 10063 */
    "Roblox aus dem Microsoft Store (Paket und Daten)\0"  /* 10095 */
    "%1 (Launcher eines Drittanbieters)\0"  /* 10144 */
    "Autostart: %1-Verknüpfungen\0"  /* 10179 */
    "Nivel:\0"  /* 10208 */
    "1 · Ligera — caché, registros, archivos temporales\0"  /* 10215 */
    "2 · Media — + ajustes y datos locales del cliente\0"  /* 10270 */
    "3 · Completa — + cliente, Studio, registro, accesos directos\0"  /* 10323 */
    "4 · Radical — + versión de la Store, lanzadores de terceros\0"  /* 10387 */
    "Todos los perfiles de usuario (requiere administrador)\0"  /* 10451 */
    "Escanear\0"  /* 10506 */
    "Cerrar Roblox\0"  /* 10515 */
    "Limpiar selección\0"  /* 10529 */
    "Qué se elimina\0"  /* 10548 */
    "Perfil\0"  /* 10564 */
    "Tamaño\0"  /* 10571 */
    "Niv.\0"  /* 10579 */
    "(sistema)\0"  /* 10584 */
    "registro\0"  /* 10594 */
    "No se encontraron rastros de Roblox.\0"  /* 10603 */
    "Seleccionados: %1!u!, se liberarán ≈ %2\0"  /* 10640 */
    "Analizando…\0"  /* 10683 */
    "No se pudo iniciar el análisis.\0"  /* 10697 */
    "No se pudo iniciar la limpieza.\0"  /* 10730 */
    "Cerrando procesos de Roblox…\0"  /* 10762 */
    "Eliminando: %1\0"  /* 10793 */
    "Procesos de Roblox cerrados: %1!u!\0"  /* 10808 */
    "No hay procesos de Roblox en ejecución.\0"  /* 10843 */
    "No hay nada seleccionado.\0"  /* 10884 */
    "Elementos que se eliminarán: %1!u!\nSe liberarán aproximadamente: %2%3\n\nSe cerrarán los procesos de Roblox. La eliminación es permanente (no se envía a la Papelera).%4\n\n¿Continuar?\0"  /* 10910 */
    "\nModo: todos los perfiles de usuario\0"  /* 11096 */
    "\n\nATENCIÓN: están seleccionados tus datos de Studio (proyectos, complementos, autoguardados).\0"  /* 11133 */
    "Listo. Liberado aproximadamente: %1\nNo se pudo eliminar: %2!u!\nSe eliminará al reiniciar: %3!u!%4\0"  /* 11229 */
    "\n\nAlgunos archivos están en uso. Cierra los programas que los usan y vuelve a ejecutar la limpieza. Detalles en rbxclean.log.\0"  /* 11328 */
    "Hay una operación en curso, espera.\0"  /* 11455 */
    "Limpiar otros perfiles requiere permisos de administrador.\n¿Reiniciar el programa como administrador?\0"  /* 11492 */
    " (requiere administrador)\0"  /* 11595 */
    "Versiones antiguas del cliente (se conserva la más reciente)\0"  /* 11621 */
    "Registros del cliente\0"  /* 11683 */
    "Descargas del cliente (Downloads)\0"  /* 11705 */
    "Caché de recursos (rbx-storage)\0"  /* 11739 */
    "Archivos de base de datos de la caché de recursos\0"  /* 11772 */
    "Archivos temporales de Roblox (Temp)\0"  /* 11823 */
    "Volcados de fallos de Roblox\0"  /* 11860 */
    "Datos locales del cliente (LocalStorage)\0"  /* 11889 */
    "Ajustes de usuario del cliente\0"  /* 11930 */
    "Ajustes de gráficos y controles\0"  /* 11961 */
    "Ajustes globales\0"  /* 11994 */
    "Complementos de Studio (TUS DATOS)\0"  /* 12011 */
    "Autoguardados de Studio (TUS DATOS)\0"  /* 12046 */
    "Documentos\\Roblox: proyectos de Studio (TUS DATOS)\0"  /* 12082 */
    "OneDrive\\Documents\\Roblox (TUS DATOS)\0"  /* 12133 */
    "Carpeta de Roblox: cliente, Studio, versiones\0"  /* 12171 */
    "Registro: %1\0"  /* 12217 */
    "Registro: protocolo %1\0"  /* 12230 */
    "Registro: entrada de desinstalación de %1\0"  /* 12253 */
    "Menú Inicio: carpeta de Roblox\0"  /* 12296 */
    "Acceso directo del escritorio: %1\0"  /* 12328 */
    "Acceso directo (OneDrive): %1\0"  /* 12362 */
    "Inicio automático: accesos directos de Roblox en la carpeta Startup\0"  /* 12392 */
    "Inicio automático (%1): %2 → %3%4\0"  /* 12461 */
    "Versiones antiguas en %1%2\0"  /* 12498 */
    "Roblox en %1: todo el cliente%2\0"  /* 12525 */
    "Roblox de Microsoft Store (paquete y datos)\0"  /* 12557 */
    "%1 (lanzador de terceros)\0"  /* 12601 */
    "Inicio automático: accesos directos de %1\0"  /* 12627 */
    "Nível:\0"  /* 12670 */
    "1 · Leve — cache, logs, arquivos temporários\0"  /* 12678 */
    "2 · Média — + configurações e dados locais do cliente\0"  /* 12727 */
    "3 · Completa — + cliente, Studio, registro, atalhos\0"  /* 12787 */
    "4 · Radical — + versão da Store, launchers de terceiros\0"  /* 12842 */
    "Todos os perfis de usuário (requer administrador)\0"  /* 12902 */
    "Verificar\0"  /* 12953 */
    "Fechar o Roblox\0"  /* 12963 */
    "Limpar selecionados\0"  /* 12979 */
    "O que é removido\0"  /* 12999 */
    "Tamanho\0"  /* 13017 */
    "Nív.\0"  /* 13025 */
    "Nenhum vestígio do Roblox encontrado.\0"  /* 13031 */
    "Selecionados: %1!u!, serão liberados ≈ %2\0"  /* 13070 */
    "Verificando…\0"  /* 13115 */
    "Não foi possível iniciar a verificação.\0"  /* 13130 */
    "Não foi possível iniciar a limpeza.\0"  /* 13174 */
    "Fechando processos do Roblox…\0"  /* 13212 */
    "Removendo: %1\0"  /* 13244 */
    "Processos do Roblox fechados: %1!u!\0"  /* 13258 */
    "Nenhum processo do Roblox em execução.\0"  /* 13294 */
    "Nada selecionado.\0"  /* 13335 */
    "Itens a remover: %1!u!\nSerão liberados aproximadamente: %2%3\n\nOs processos do Roblox serão fechados. A exclusão é permanente (nada vai para a Lixeira).%4\n\nContinuar?\0"  /* 13353 */
    "\nModo: todos os perfis de usuário\0"  /* 13523 */
    "\n\nATENÇÃO: seus dados do Studio (projetos, plugins, salvamentos automáticos) estão selecionados!\0"  /* 13558 */
    "Concluído. Liberado aproximadamente: %1\nNão foi possível remover: %2!u!\nSerá removido após reiniciar: %3!u!%4\0"  /* 13659 */
    "\n\nAlguns arquivos estão em uso. Feche os programas que os utilizam e execute a limpeza novamente. Detalhes em rbxclean.log.\0"  /* 13774 */
    "Há uma operação em andamento, aguarde.\0"  /* 13899 */
    "Limpar outros perfis requer direitos de administrador.\nReiniciar o programa como administrador?\0"  /* 13941 */
    " (requer administrador)\0"  /* 14037 */
    "Versões antigas do cliente (a mais recente permanece)\0"  /* 14061 */
    "Logs do cliente\0"  /* 14116 */
    "Downloads do cliente (Downloads)\0"  /* 14132 */
    "Cache de recursos (rbx-storage)\0"  /* 14165 */
    "Arquivos de banco de dados do cache de recursos\0"  /* 14197 */
    "Arquivos temporários do Roblox (Temp)\0"  /* 14245 */
    "Despejos de falhas do Roblox\0"  /* 14284 */
    "Dados locais do cliente (LocalStorage)\0"  /* 14313 */
    "Configurações do usuário do cliente\0"  /* 14352 */
    "Configurações de gráficos e controles\0"  /* 14391 */
    "Configurações globais\0"  /* 14432 */
    "Plugins do Studio (SEUS DADOS)\0"  /* 14456 */
    "Salvamentos automáticos do Studio (SEUS DADOS)\0"  /* 14487 */
    "Documentos\\Roblox: projetos do Studio (SEUS DADOS)\0"  /* 14535 */
    "OneDrive\\Documents\\Roblox (SEUS DADOS)\0"  /* 14586 */
    "Pasta do Roblox: cliente, Studio, versões\0"  /* 14625 */
    "Registro: entrada de desinstalação de %1\0"  /* 14668 */
    "Menu Iniciar: pasta do Roblox\0"  /* 14711 */
    "Atalho da área de trabalho: %1\0"  /* 14741 */
    "Atalho (OneDrive): %1\0"  /* 14773 */
    "Inicialização: atalhos do Roblox na pasta Startup\0"  /* 14795 */
    "Inicialização (%1): %2 → %3%4\0"  /* 14847 */
    "Versões antigas em %1%2\0"  /* 14881 */
    "Roblox em %1: todo o cliente%2\0"  /* 14906 */
    "Roblox da Microsoft Store (pacote e dados)\0"  /* 14937 */
    "%1 (launcher de terceiros)\0"  /* 14980 */
    "Inicialização: atalhos do %1\0"  /* 15007 */
    "Niveau :\0"  /* 15038 */
    "1 · Légère — cache, journaux, fichiers temporaires\0"  /* 15047 */
    "2 · Moyenne — + paramètres et données locales du client\0"  /* 15103 */
    "3 · Complète — + client, Studio, registre, raccourcis\0"  /* 15164 */
    "4 · Radicale — + version Store, lanceurs tiers\0"  /* 15222 */
    "Tous les profils utilisateurs (droits administrateur requis)\0"  /* 15272 */
    "Analyser\0"  /* 15333 */
    "Fermer Roblox\0"  /* 15342 */
    "Nettoyer la sélection\0"  /* 15356 */
    "Éléments supprimés\0"  /* 15379 */
    "Taille\0"  /* 15401 */
    "(système)\0"  /* 15408 */
    "registre\0"  /* 15419 */
    "Aucune trace de Roblox trouvée.\0"  /* 15428 */
    "Sélectionnés : %1!u!, libérera ≈ %2\0"  /* 15461 */
    "Analyse…\0"  /* 15502 */
    "Impossible de lancer l'analyse.\0"  /* 15513 */
    "Impossible de lancer le nettoyage.\0"  /* 15545 */
    "Fermeture des processus Roblox…\0"  /* 15580 */
    "Suppression : %1\0"  /* 15614 */
    "Processus Roblox fermés : %1!u!\0"  /* 15631 */
    "Aucun processus Roblox en cours.\0"  /* 15664 */
    "Rien n'est sélectionné.\0"  /* 15697 */
    "Éléments à supprimer : %1!u!\nEspace libéré environ : %2%3\n\nLes processus Roblox seront fermés. La suppression est définitive (rien n'est envoyé à la Corbeille).%4\n\nContinuer ?\0"  /* 15723 */
    "\nMode : tous les profils utilisateurs\0"  /* 15908 */
    "\n\nATTENTION : vos données Studio (projets, plugins, sauvegardes automatiques) sont sélectionnées !\0"  /* 15946 */
    "Terminé. Espace libéré environ : %1\nNon supprimés : %2!u!\nSeront supprimés au redémarrage : %3!u!%4\0"  /* 16048 */
    "\n\nCertains fichiers sont utilisés. Fermez les programmes qui les bloquent et relancez le nettoyage. Détails dans rbxclean.log.\0"  /* 16154 */
    "Une opération est en cours, veuillez patienter.\0"  /* 16283 */
    "Le nettoyage des autres profils nécessite les droits administrateur.\nRedémarrer le programme en tant qu'administrateur ?\0"  /* 16332 */
    "%1!u!,%2!u! Go\0"  /* 16455 */
    "%1!u!,%2!u! Mo\0"  /* 16470 */
    "%1!u! Ko\0"  /* 16485 */
    "%1!u! o\0"  /* 16494 */
    " (droits administrateur requis)\0"  /* 16502 */
    "Anciennes versions du client (la plus récente est conservée)\0"  /* 16534 */
    "Journaux du client\0"  /* 16597 */
    "Téléchargements du client (Downloads)\0"  /* 16616 */
    "Cache des ressources (rbx-storage)\0"  /* 16656 */
    "Fichiers de base de données du cache des ressources\0"  /* 16691 */
    "Fichiers temporaires de Roblox (Temp)\0"  /* 16744 */
    "Vidages d'erreurs de Roblox\0"  /* 16782 */
    "Données locales du client (LocalStorage)\0"  /* 16810 */
    "Paramètres utilisateur du client\0"  /* 16852 */
    "Paramètres graphiques et des commandes\0"  /* 16886 */
    "Paramètres globaux\0"  /* 16926 */
    "Plugins Studio (VOS DONNÉES)\0"  /* 16946 */
    "Sauvegardes automatiques Studio (VOS DONNÉES)\0"  /* 16976 */
    "Documents\\Roblox : projets Studio (VOS DONNÉES)\0"  /* 17023 */
    "OneDrive\\Documents\\Roblox (VOS DONNÉES)\0"  /* 17072 */
    "Dossier Roblox : client, Studio, versions\0"  /* 17113 */
    "Registre : %1\0"  /* 17155 */
    "Registre : protocole %1\0"  /* 17169 */
    "Registre : entrée de désinstallation de %1\0"  /* 17193 */
    "Menu Démarrer : dossier Roblox\0"  /* 17238 */
    "Raccourci du Bureau : %1\0"  /* 17270 */
    "Raccourci (OneDrive) : %1\0"  /* 17295 */
    "Démarrage : raccourcis Roblox dans le dossier Startup\0"  /* 17321 */
    "Démarrage (%1) : %2 → %3%4\0"  /* 17376 */
    "Anciennes versions dans %1%2\0"  /* 17406 */
    "Roblox dans %1 : tout le client%2\0"  /* 17435 */
    "Roblox du Microsoft Store (package et données)\0"  /* 17469 */
    "%1 (lanceur tiers)\0"  /* 17517 */
    "Démarrage : raccourcis %1\0"  /* 17536 */
    "Düzey:\0"  /* 17563 */
    "1 · Hafif — önbellek, günlükler, geçici dosyalar\0"  /* 17571 */
    "2 · Orta — + ayarlar ve istemcinin yerel verileri\0"  /* 17627 */
    "3 · Tam — + istemci, Studio, kayıt defteri, kısayollar\0"  /* 17680 */
    "4 · Radikal — + Store sürümü, üçüncü taraf başlatıcılar\0"  /* 17740 */
    "Tüm kullanıcı profilleri (yönetici gerekir)\0"  /* 17809 */
    "Tara\0"  /* 17857 */
    "Roblox'u kapat\0"  /* 17862 */
    "Seçilenleri temizle\0"  /* 17877 */
    "Silinecekler\0"  /* 17898 */
    "Boyut\0"  /* 17911 */
    "Dz.\0"  /* 17917 */
    "(sistem)\0"  /* 17921 */
    "kayıt defteri\0"  /* 17930 */
    "Roblox izi bulunamadı.\0"  /* 17945 */
    "Seçilen: %1!u!, açılacak alan ≈ %2\0"  /* 17969 */
    "Taranıyor…\0"  /* 18009 */
    "Tarama başlatılamadı.\0"  /* 18023 */
    "Temizlik başlatılamadı.\0"  /* 18048 */
    "Roblox işlemleri kapatılıyor…\0"  /* 18075 */
    "Siliniyor: %1\0"  /* 18110 */
    "Kapatılan Roblox işlemi: %1!u!\0"  /* 18124 */
    "Çalışan Roblox işlemi yok.\0"  /* 18157 */
    "Hiçbir şey seçilmedi.\0"  /* 18188 */
    "Silinecek öğe sayısı: %1!u!\nYaklaşık boşalacak alan: %2%3\n\nRoblox işlemleri kapatılacak. Silme geri alınamaz (Geri Dönüşüm Kutusu'na gönderilmez).%4\n\nDevam edilsin mi?\0"  /* 18213 */
    "\nKip: tüm kullanıcı profilleri\0"  /* 18396 */
    "\n\nDİKKAT: Studio verileriniz (projeler, eklentiler, otomatik kayıtlar) seçili!\0"  /* 18430 */
    "Tamamlandı. Yaklaşık boşalan alan: %1\nSilinemeyen: %2!u!\nYeniden başlatınca silinecek: %3!u!%4\0"  /* 18512 */
    "\n\nBazı dosyalar kullanımda. Bunları kullanan programları kapatıp temizliği yeniden çalıştırın. Ayrıntılar rbxclean.log dosyasında.\0"  /* 18613 */
    "Bir işlem sürüyor, lütfen bekleyin.\0"  /* 18758 */
    "Diğer profilleri temizlemek için yönetici hakları gerekir.\nProgram yönetici olarak yeniden başlatılsın mı?\0"  /* 18798 */
    " (yönetici gerekir)\0"  /* 18914 */
    "Eski istemci sürümleri (en yenisi kalır)\0"  /* 18935 */
    "İstemci günlükleri\0"  /* 18979 */
    "İstemci indirmeleri (Downloads)\0"  /* 19001 */
    "Kaynak önbelleği (rbx-storage)\0"  /* 19034 */
    "Kaynak önbelleği veritabanı dosyaları\0"  /* 19067 */
    "Roblox geçici dosyaları (Temp)\0"  /* 19109 */
    "Roblox çökme dökümleri\0"  /* 19142 */
    "İstemci yerel verileri (LocalStorage)\0"  /* 19169 */
    "İstemci kullanıcı ayarları\0"  /* 19208 */
    "Grafik ve kontrol ayarları\0"  /* 19239 */
    "Genel ayarlar\0"  /* 19267 */
    "Studio eklentileri (SİZİN VERİLERİNİZ)\0"  /* 19281 */
    "Studio otomatik kayıtları (SİZİN VERİLERİNİZ)\0"  /* 19325 */
    "Belgeler\\Roblox: Studio projeleri (SİZİN VERİLERİNİZ)\0"  /* 19378 */
    "OneDrive\\Documents\\Roblox (SİZİN VERİLERİNİZ)\0"  /* 19437 */
    "Roblox klasörü: istemci, Studio, sürümler\0"  /* 19488 */
    "Kayıt defteri: %1\0"  /* 19534 */
    "Kayıt defteri: %1 protokolü\0"  /* 19553 */
    "Kayıt defteri: %1 kaldırma kaydı\0"  /* 19583 */
    "Başlat menüsü: Roblox klasörü\0"  /* 19619 */
    "Masaüstü kısayolu: %1\0"  /* 19654 */
    "Kısayol (OneDrive): %1\0"  /* 19679 */
    "Başlangıç: Startup klasöründeki Roblox kısayolları\0"  /* 19703 */
    "Başlangıç (%1): %2 → %3%4\0"  /* 19761 */
    "%1 içindeki eski sürümler%2\0"  /* 19792 */
    "%1 içindeki Roblox: tüm istemci%2\0"  /* 19823 */
    "Microsoft Store'daki Roblox (paket ve veriler)\0"  /* 19859 */
    "%1 (üçüncü taraf başlatıcı)\0"  /* 19906 */
    "Başlangıç: %1 kısayolları\0"  /* 19941 */
    "级别：\0"  /* 19972 */
    "1 · 轻度 — 缓存、日志、临时文件\0"  /* 19982 */
    "2 · 中度 — + 设置和客户端本地数据\0"  /* 20029 */
    "3 · 完全 — + 客户端、Studio、注册表、快捷方式\0"  /* 20078 */
    "4 · 彻底 — + 商店版、第三方启动器\0"  /* 20142 */
    "所有用户配置文件（需要管理员权限）\0"  /* 20191 */
    "扫描\0"  /* 20243 */
    "关闭 Roblox\0"  /* 20250 */
    "清理所选项\0"  /* 20264 */
    "将删除的内容\0"  /* 20280 */
    "配置文件\0"  /* 20299 */
    "大小\0"  /* 20312 */
    "级别\0"  /* 20319 */
    "（系统）\0"  /* 20326 */
    "注册表\0"  /* 20339 */
    "未发现 Roblox 残留。\0"  /* 20349 */
    "已选 %1!u! 项，约可释放 %2\0"  /* 20376 */
    "正在扫描…\0"  /* 20411 */
    "无法启动扫描。\0"  /* 20427 */
    "无法启动清理。\0"  /* 20449 */
    "正在关闭 Roblox 进程…\0"  /* 20471 */
    "正在删除：%1\0"  /* 20501 */
    "已关闭 Roblox 进程：%1!u!\0"  /* 20519 */
    "没有正在运行的 Roblox 进程。\0"  /* 20551 */
    "未选择任何项目。\0"  /* 20590 */
    "将删除项目数：%1!u!\n约可释放：%2%3\n\n将关闭 Roblox 进程。删除不可恢复（不会进入回收站）。%4\n\n是否继续？\0"  /* 20615 */
    "\n模式：所有用户配置文件\0"  /* 20757 */
    "\n\n注意：已选中您的 Studio 数据（项目、插件、自动保存）！\0"  /* 20792 */
    "完成。约释放：%1\n无法删除：%2!u!\n将在重启后删除：%3!u!%4\0"  /* 20872 */
    "\n\n部分文件正被占用。请关闭占用它们的程序后重新清理。详情见 rbxclean.log。\0"  /* 20949 */
    "操作正在进行，请稍候。\0"  /* 21052 */
    "清理其他用户配置文件需要管理员权限。\n是否以管理员身份重新启动程序？\0"  /* 21086 */
    "（需要管理员权限）\0"  /* 21187 */
    "旧版客户端（保留最新版）\0"  /* 21215 */
    "客户端日志\0"  /* 21252 */
    "客户端下载文件 (Downloads)\0"  /* 21268 */
    "资源缓存 (rbx-storage)\0"  /* 21302 */
    "资源缓存数据库文件\0"  /* 21329 */
    "Roblox 临时文件 (Temp)\0"  /* 21357 */
    "Roblox 崩溃转储\0"  /* 21384 */
    "客户端本地数据 (LocalStorage)\0"  /* 21404 */
    "客户端用户设置\0"  /* 21441 */
    "图形和控制设置\0"  /* 21463 */
    "全局设置\0"  /* 21485 */
    "Studio 插件（您的数据）\0"  /* 21498 */
    "Studio 自动保存（您的数据）\0"  /* 21530 */
    "文档\\Roblox：Studio 项目（您的数据）\0"  /* 21568 */
    "OneDrive\\Documents\\Roblox（您的数据）\0"  /* 21616 */
    "Roblox 文件夹：客户端、Studio、各版本\0"  /* 21660 */
    "注册表：%1\0"  /* 21710 */
    "注册表：%1 协议\0"  /* 21725 */
    "注册表：%1 卸载项\0"  /* 21747 */
    "开始菜单：Roblox 文件夹\0"  /* 21772 */
    "桌面快捷方式：%1\0"  /* 21804 */
    "快捷方式 (OneDrive)：%1\0"  /* 21828 */
    "自启动：Startup 文件夹中的 Roblox 快捷方式\0"  /* 21857 */
    "自启动 (%1)：%2 → %3%4\0"  /* 21913 */
    "%1 中的旧版本%2\0"  /* 21942 */
    "%1 中的 Roblox：整个客户端%2\0"  /* 21963 */
    "Microsoft Store 版 Roblox（程序包和数据）\0"  /* 22000 */
    "%1（第三方启动器）\0"  /* 22051 */
    "自启动：%1 快捷方式\0"  /* 22078 */
    "レベル:\0"  /* 22106 */
    "1 · 軽め — キャッシュ、ログ、一時ファイル\0"  /* 22117 */
    "2 · 標準 — + 設定とクライアントのローカルデータ\0"  /* 22179 */
    "3 · 完全 — + クライアント、Studio、レジストリ、ショートカット\0"  /* 22249 */
    "4 · 徹底 — + ストア版、サードパーティ製ランチャー\0"  /* 22337 */
    "すべてのユーザープロファイル（管理者権限が必要）\0"  /* 22410 */
    "スキャン\0"  /* 22483 */
    "Roblox を終了\0"  /* 22496 */
    "選択項目を削除\0"  /* 22513 */
    "削除される項目\0"  /* 22535 */
    "プロファイル\0"  /* 22557 */
    "サイズ\0"  /* 22576 */
    "(システム)\0"  /* 22586 */
    "レジストリ\0"  /* 22601 */
    "Roblox の痕跡は見つかりませんでした。\0"  /* 22617 */
    "選択: %1!u! 件、約 %2 を解放\0"  /* 22670 */
    "スキャン中…\0"  /* 22707 */
    "スキャンを開始できませんでした。\0"  /* 22726 */
    "クリーンアップを開始できませんでした。\0"  /* 22775 */
    "Roblox のプロセスを終了中…\0"  /* 22833 */
    "削除中: %1\0"  /* 22871 */
    "終了した Roblox プロセス: %1!u! 個\0"  /* 22885 */
    "実行中の Roblox プロセスはありません。\0"  /* 22929 */
    "何も選択されていません。\0"  /* 22983 */
    "削除する項目: %1!u! 件\n解放される容量: 約 %2%3\n\nRoblox のプロセスを終了します。削除は元に戻せません（ごみ箱には移動されません）。%4\n\n続行しますか？\0"  /* 23020 */
    "\nモード: すべてのユーザープロファイル\0"  /* 23227 */
    "\n\n注意: Studio のデータ（プロジェクト、プラグイン、自動保存）が選択されています！\0"  /* 23282 */
    "完了しました。解放された容量: 約 %1\n削除できなかった項目: %2!u!\n再起動後に削除: %3!u!%4\0"  /* 23399 */
    "\n\n一部のファイルが使用中です。使用しているプログラムを閉じて、もう一度クリーンアップしてください。詳細は rbxclean.log を参照してください。\0"  /* 23519 */
    "処理中です。しばらくお待ちください。\0"  /* 23719 */
    "他のプロファイルを削除するには管理者権限が必要です。\n管理者としてプログラムを再起動しますか？\0"  /* 23774 */
    "（管理者権限が必要）\0"  /* 23914 */
    "古いクライアントバージョン（最新版は残します）\0"  /* 23945 */
    "クライアントのログ\0"  /* 24015 */
    "クライアントのダウンロード (Downloads)\0"  /* 24043 */
    "リソースキャッシュ (rbx-storage)\0"  /* 24095 */
    "リソースキャッシュのデータベースファイル\0"  /* 24137 */
    "Roblox の一時ファイル (Temp)\0"  /* 24198 */
    "Roblox のクラッシュダンプ\0"  /* 24234 */
    "クライアントのローカルデータ (LocalStorage)\0"  /* 24269 */
    "クライアントのユーザー設定\0"  /* 24327 */
    "グラフィックと操作の設定\0"  /* 24367 */
    "全体設定\0"  /* 24404 */
    "Studio のプラグイン（あなたのデータ）\0"  /* 24417 */
    "Studio の自動保存（あなたのデータ）\0"  /* 24470 */
    "ドキュメント\\Roblox: Studio のプロジェクト（あなたのデータ）\0"  /* 24520 */
    "OneDrive\\Documents\\Roblox（あなたのデータ）\0"  /* 24603 */
    "Roblox フォルダー: クライアント、Studio、各バージョン\0"  /* 24656 */
    "レジストリ: %1\0"  /* 24729 */
    "レジストリ: %1 プロトコル\0"  /* 24749 */
    "レジストリ: %1 のアンインストール情報\0"  /* 24785 */
    "スタートメニュー: Roblox フォルダー\0"  /* 24839 */
    "デスクトップのショートカット: %1\0"  /* 24888 */
    "ショートカット (OneDrive): %1\0"  /* 24935 */
    "スタートアップ: Startup フォルダー内の Roblox ショートカット\0"  /* 24972 */
    "スタートアップ (%1): %2 → %3%4\0"  /* 25054 */
    "%1 内の古いバージョン%2\0"  /* 25094 */
    "%1 内の Roblox: クライアント全体%2\0"  /* 25127 */
    "Microsoft Store 版 Roblox（パッケージとデータ）\0"  /* 25172 */
    "%1（サードパーティ製ランチャー）\0"  /* 25232 */
    "スタートアップ: %1 のショートカット\0"  /* 25280 */
    "단계:\0"  /* 25331 */
    "1 · 가벼움 — 캐시, 로그, 임시 파일\0"  /* 25339 */
    "2 · 보통 — + 설정 및 클라이언트 로컬 데이터\0"  /* 25388 */
    "3 · 전체 — + 클라이언트, Studio, 레지스트리, 바로 가기\0"  /* 25450 */
    "4 · 철저 — + 스토어 버전, 서드파티 런처\0"  /* 25524 */
    "모든 사용자 프로필 (관리자 권한 필요)\0"  /* 25580 */
    "검사\0"  /* 25633 */
    "Roblox 종료\0"  /* 25640 */
    "선택 항목 정리\0"  /* 25654 */
    "삭제 대상\0"  /* 25675 */
    "프로필\0"  /* 25689 */
    "크기\0"  /* 25699 */
    "단계\0"  /* 25706 */
    "(시스템)\0"  /* 25713 */
    "레지스트리\0"  /* 25725 */
    "Roblox 흔적을 찾지 못했습니다.\0"  /* 25741 */
    "선택: %1!u!개, 약 %2 확보\0"  /* 25782 */
    "검사 중…\0"  /* 25814 */
    "검사를 시작할 수 없습니다.\0"  /* 25828 */
    "정리를 시작할 수 없습니다.\0"  /* 25866 */
    "Roblox 프로세스를 종료하는 중…\0"  /* 25904 */
    "삭제 중: %1\0"  /* 25947 */
    "종료한 Roblox 프로세스: %1!u!개\0"  /* 25962 */
    "실행 중인 Roblox 프로세스가 없습니다.\0"  /* 26002 */
    "선택된 항목이 없습니다.\0"  /* 26053 */
    "삭제할 항목: %1!u!개\n확보되는 공간: 약 %2%3\n\nRoblox 프로세스가 종료됩니다. 삭제는 되돌릴 수 없습니다 (휴지통으로 이동하지 않음).%4\n\n계속하시겠습니까?\0"  /* 26087 */
    "\n모드: 모든 사용자 프로필\0"  /* 26290 */
    "\n\n주의: Studio 데이터(프로젝트, 플러그인, 자동 저장)가 선택되어 있습니다!\0"  /* 26326 */
    "완료되었습니다. 확보된 공간: 약 %1\n삭제하지 못함: %2!u!\n재부팅 후 삭제: %3!u!%4\0"  /* 26426 */
    "\n\n일부 파일이 사용 중입니다. 해당 프로그램을 닫고 정리를 다시 실행하세요. 자세한 내용은 rbxclean.log를 확인하세요.\0"  /* 26531 */
    "작업이 진행 중입니다. 잠시 기다려 주세요.\0"  /* 26688 */
    "다른 프로필을 정리하려면 관리자 권한이 필요합니다.\n관리자 권한으로 프로그램을 다시 시작하시겠습니까?\0"  /* 26747 */
    " (관리자 권한 필요)\0"  /* 26892 */
    "이전 클라이언트 버전 (최신 버전은 유지)\0"  /* 26919 */
    "클라이언트 로그\0"  /* 26975 */
    "클라이언트 다운로드 (Downloads)\0"  /* 26998 */
    "리소스 캐시 (rbx-storage)\0"  /* 27039 */
    "리소스 캐시 데이터베이스 파일\0"  /* 27070 */
    "Roblox 임시 파일 (Temp)\0"  /* 27113 */
    "Roblox 크래시 덤프\0"  /* 27141 */
    "클라이언트 로컬 데이터 (LocalStorage)\0"  /* 27165 */
    "클라이언트 사용자 설정\0"  /* 27213 */
    "그래픽 및 조작 설정\0"  /* 27246 */
    "전역 설정\0"  /* 27274 */
    "Studio 플러그인 (내 데이터)\0"  /* 27288 */
    "Studio 자동 저장 (내 데이터)\0"  /* 27324 */
    "문서\\Roblox: Studio 프로젝트 (내 데이터)\0"  /* 27361 */
    "OneDrive\\Documents\\Roblox (내 데이터)\0"  /* 27412 */
    "Roblox 폴더: 클라이언트, Studio, 버전\0"  /* 27454 */
    "레지스트리: %1\0"  /* 27501 */
    "레지스트리: %1 프로토콜\0"  /* 27521 */
    "레지스트리: %1 제거 항목\0"  /* 27554 */
    "시작 메뉴: Roblox 폴더\0"  /* 27588 */
    "바탕 화면 바로 가기: %1\0"  /* 27617 */
    "바로 가기 (OneDrive): %1\0"  /* 27649 */
    "시작 프로그램: Startup 폴더의 Roblox 바로 가기\0"  /* 27678 */
    "시작 프로그램 (%1): %2 → %3%4\0"  /* 27738 */
    "%1의 이전 버전%2\0"  /* 27776 */
    "%1의 Roblox: 클라이언트 전체%2\0"  /* 27798 */
    "Microsoft Store의 Roblox (패키지 및 데이터)\0"  /* 27837 */
    "%1 (서드파티 런처)\0"  /* 27889 */
    "시작 프로그램: %1 바로 가기\0"  /* 27914 */;

#endif
