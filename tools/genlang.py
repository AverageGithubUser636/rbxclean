# -*- coding: utf-8 -*-
# Generator for src/lang_table.rs: the UI string table (Rust).
# Language order: en, ru, pl, de, es, pt-BR, fr, tr, zh, ja, ko.
# Placeholders: %1..%4 for text/numbers, %1!u! for numbers. Do not use a bare % in normal text.
# Usage: python tools/genlang.py [src/lang_table.rs] [11]
import re
import sys
LANGS = [("en", "English", "LANG_ENGLISH"), ("ru", "Русский", "LANG_RUSSIAN"), ("pl", "Polski", "LANG_POLISH"),
         ("de", "Deutsch", "LANG_GERMAN"), ("es", "Español", "LANG_SPANISH"), ("pt", "Português (BR)", "LANG_PORTUGUESE"),
         ("fr", "Français", "LANG_FRENCH"), ("tr", "Türkçe", "LANG_TURKISH"), ("zh", "中文", "LANG_CHINESE"),
         ("ja", "日本語", "LANG_JAPANESE"), ("ko", "한국어", "LANG_KOREAN")]
# порядок значений: en, ru, pl, de, es, pt, fr, tr, zh, ja, ko
S = []
def add(key, *v):
    assert len(v) == 11, (key, len(v))
    S.append((key, v))

add("LEVEL_LBL", "Level:", "Уровень:", "Poziom:", "Stufe:", "Nivel:", "Nível:", "Niveau :", "Düzey:", "级别：", "レベル:", "단계:")
add("LV1", "1 · Light — cache, logs, temp files", "1 · Лёгкая — кэш, логи, временные файлы", "1 · Lekki — pamięć podręczna, logi, pliki tymczasowe",
    "1 · Leicht — Cache, Protokolle, temporäre Dateien", "1 · Ligera — caché, registros, archivos temporales", "1 · Leve — cache, logs, arquivos temporários",
    "1 · Légère — cache, journaux, fichiers temporaires", "1 · Hafif — önbellek, günlükler, geçici dosyalar", "1 · 轻度 — 缓存、日志、临时文件",
    "1 · 軽め — キャッシュ、ログ、一時ファイル", "1 · 가벼움 — 캐시, 로그, 임시 파일")
add("LV2", "2 · Medium — + settings and local client data", "2 · Средняя — + настройки и локальные данные клиента", "2 · Średni — + ustawienia i lokalne dane klienta",
    "2 · Mittel — + Einstellungen und lokale Client-Daten", "2 · Media — + ajustes y datos locales del cliente", "2 · Média — + configurações e dados locais do cliente",
    "2 · Moyenne — + paramètres et données locales du client", "2 · Orta — + ayarlar ve istemcinin yerel verileri", "2 · 中度 — + 设置和客户端本地数据",
    "2 · 標準 — + 設定とクライアントのローカルデータ", "2 · 보통 — + 설정 및 클라이언트 로컬 데이터")
add("LV3", "3 · Full — + client, Studio, registry, shortcuts", "3 · Полная — + клиент, Studio, реестр, ярлыки", "3 · Pełny — + klient, Studio, rejestr, skróty",
    "3 · Vollständig — + Client, Studio, Registrierung, Verknüpfungen", "3 · Completa — + cliente, Studio, registro, accesos directos", "3 · Completa — + cliente, Studio, registro, atalhos",
    "3 · Complète — + client, Studio, registre, raccourcis", "3 · Tam — + istemci, Studio, kayıt defteri, kısayollar", "3 · 完全 — + 客户端、Studio、注册表、快捷方式",
    "3 · 完全 — + クライアント、Studio、レジストリ、ショートカット", "3 · 전체 — + 클라이언트, Studio, 레지스트리, 바로 가기")
add("LV4", "4 · Radical — + Store version, third-party launchers", "4 · Радикальная — + Store-версия, сторонние лаунчеры", "4 · Radykalny — + wersja ze Sklepu, zewnętrzne launchery",
    "4 · Radikal — + Store-Version, Launcher von Drittanbietern", "4 · Radical — + versión de la Store, lanzadores de terceros", "4 · Radical — + versão da Store, launchers de terceiros",
    "4 · Radicale — + version Store, lanceurs tiers", "4 · Radikal — + Store sürümü, üçüncü taraf başlatıcılar", "4 · 彻底 — + 商店版、第三方启动器",
    "4 · 徹底 — + ストア版、サードパーティ製ランチャー", "4 · 철저 — + 스토어 버전, 서드파티 런처")
add("ALLPROF", "All user profiles (requires administrator)", "Все профили пользователей (нужны права администратора)", "Wszystkie profile użytkowników (wymaga administratora)",
    "Alle Benutzerprofile (Administratorrechte erforderlich)", "Todos los perfiles de usuario (requiere administrador)", "Todos os perfis de usuário (requer administrador)",
    "Tous les profils utilisateurs (droits administrateur requis)", "Tüm kullanıcı profilleri (yönetici gerekir)", "所有用户配置文件（需要管理员权限）",
    "すべてのユーザープロファイル（管理者権限が必要）", "모든 사용자 프로필 (관리자 권한 필요)")
add("BTN_SCAN", "Scan", "Сканировать", "Skanuj", "Scannen", "Escanear", "Verificar", "Analyser", "Tara", "扫描", "スキャン", "검사")
add("BTN_KILL", "Close Roblox", "Закрыть Roblox", "Zamknij Roblox", "Roblox beenden", "Cerrar Roblox", "Fechar o Roblox", "Fermer Roblox", "Roblox'u kapat", "关闭 Roblox", "Roblox を終了", "Roblox 종료")
add("BTN_CLEAN", "Clean selected", "Очистить выбранное", "Wyczyść zaznaczone", "Auswahl bereinigen", "Limpiar selección", "Limpar selecionados", "Nettoyer la sélection", "Seçilenleri temizle", "清理所选项", "選択項目を削除", "선택 항목 정리")
add("COL_WHAT", "What is removed", "Что удаляется", "Co zostanie usunięte", "Was entfernt wird", "Qué se elimina", "O que é removido", "Éléments supprimés", "Silinecekler", "将删除的内容", "削除される項目", "삭제 대상")
add("COL_PROF", "Profile", "Профиль", "Profil", "Profil", "Perfil", "Perfil", "Profil", "Profil", "配置文件", "プロファイル", "프로필")
add("COL_SIZE", "Size", "Размер", "Rozmiar", "Größe", "Tamaño", "Tamanho", "Taille", "Boyut", "大小", "サイズ", "크기")
add("COL_LV", "Lv", "Ур.", "Poz.", "Stf.", "Niv.", "Nív.", "Niv.", "Dz.", "级别", "Lv", "단계")
add("SYSTEM", "(system)", "(система)", "(system)", "(System)", "(sistema)", "(sistema)", "(système)", "(sistem)", "（系统）", "(システム)", "(시스템)")
add("REGISTRY", "registry", "реестр", "rejestr", "Registrierung", "registro", "registro", "registre", "kayıt defteri", "注册表", "レジストリ", "레지스트리")
add("NONE", "No Roblox traces found.", "Следов Roblox не найдено.", "Nie znaleziono śladów Roblox.", "Keine Roblox-Spuren gefunden.", "No se encontraron rastros de Roblox.",
    "Nenhum vestígio do Roblox encontrado.", "Aucune trace de Roblox trouvée.", "Roblox izi bulunamadı.", "未发现 Roblox 残留。", "Roblox の痕跡は見つかりませんでした。", "Roblox 흔적을 찾지 못했습니다.")
add("SELECTED", "Selected: %1!u!, will free ≈ %2", "Выбрано: %1!u!, освободится ≈ %2", "Zaznaczono: %1!u!, zwolni się ≈ %2", "Ausgewählt: %1!u!, frei werden ≈ %2",
    "Seleccionados: %1!u!, se liberarán ≈ %2", "Selecionados: %1!u!, serão liberados ≈ %2", "Sélectionnés : %1!u!, libérera ≈ %2", "Seçilen: %1!u!, açılacak alan ≈ %2",
    "已选 %1!u! 项，约可释放 %2", "選択: %1!u! 件、約 %2 を解放", "선택: %1!u!개, 약 %2 확보")
add("SCANNING", "Scanning…", "Сканирую…", "Skanowanie…", "Scanne …", "Analizando…", "Verificando…", "Analyse…", "Taranıyor…", "正在扫描…", "スキャン中…", "검사 중…")
add("SCANFAIL", "Could not start the scan.", "Не удалось запустить сканирование.", "Nie udało się uruchomić skanowania.", "Der Scan konnte nicht gestartet werden.",
    "No se pudo iniciar el análisis.", "Não foi possível iniciar a verificação.", "Impossible de lancer l'analyse.", "Tarama başlatılamadı.", "无法启动扫描。", "スキャンを開始できませんでした。", "검사를 시작할 수 없습니다.")
add("CLEANFAIL", "Could not start the cleanup.", "Не удалось запустить очистку.", "Nie udało się uruchomić czyszczenia.", "Die Bereinigung konnte nicht gestartet werden.",
    "No se pudo iniciar la limpieza.", "Não foi possível iniciar a limpeza.", "Impossible de lancer le nettoyage.", "Temizlik başlatılamadı.", "无法启动清理。", "クリーンアップを開始できませんでした。", "정리를 시작할 수 없습니다.")
add("CLOSING", "Closing Roblox processes…", "Закрываю процессы Roblox…", "Zamykanie procesów Roblox…", "Roblox-Prozesse werden beendet …", "Cerrando procesos de Roblox…",
    "Fechando processos do Roblox…", "Fermeture des processus Roblox…", "Roblox işlemleri kapatılıyor…", "正在关闭 Roblox 进程…", "Roblox のプロセスを終了中…", "Roblox 프로세스를 종료하는 중…")
add("DELETING", "Removing: %1", "Удаляю: %1", "Usuwanie: %1", "Entferne: %1", "Eliminando: %1", "Removendo: %1", "Suppression : %1", "Siliniyor: %1", "正在删除：%1", "削除中: %1", "삭제 중: %1")
add("KILLED", "Roblox processes closed: %1!u!", "Закрыто процессов Roblox: %1!u!", "Zamknięto procesów Roblox: %1!u!", "Roblox-Prozesse beendet: %1!u!", "Procesos de Roblox cerrados: %1!u!",
    "Processos do Roblox fechados: %1!u!", "Processus Roblox fermés : %1!u!", "Kapatılan Roblox işlemi: %1!u!", "已关闭 Roblox 进程：%1!u!", "終了した Roblox プロセス: %1!u! 個", "종료한 Roblox 프로세스: %1!u!개")
add("NOPROC", "No Roblox processes are running.", "Запущенных процессов Roblox нет.", "Brak uruchomionych procesów Roblox.", "Es laufen keine Roblox-Prozesse.", "No hay procesos de Roblox en ejecución.",
    "Nenhum processo do Roblox em execução.", "Aucun processus Roblox en cours.", "Çalışan Roblox işlemi yok.", "没有正在运行的 Roblox 进程。", "実行中の Roblox プロセスはありません。", "실행 중인 Roblox 프로세스가 없습니다.")
add("NOSEL", "Nothing selected.", "Ничего не выбрано.", "Nic nie zaznaczono.", "Nichts ausgewählt.", "No hay nada seleccionado.", "Nada selecionado.", "Rien n'est sélectionné.", "Hiçbir şey seçilmedi.", "未选择任何项目。", "何も選択されていません。", "선택된 항목이 없습니다.")
add("CONFIRM",
    "Items to remove: %1!u!\nWill free about: %2%3\n\nRoblox processes will be closed. Deletion is permanent (nothing goes to the Recycle Bin).%4\n\nContinue?",
    "Будет удалено объектов: %1!u!\nОсвободится примерно: %2%3\n\nПроцессы Roblox будут закрыты. Удаление необратимо (в корзину не отправляется).%4\n\nПродолжить?",
    "Elementów do usunięcia: %1!u!\nZwolni się około: %2%3\n\nProcesy Roblox zostaną zamknięte. Usuwanie jest trwałe (nic nie trafia do Kosza).%4\n\nKontynuować?",
    "Zu entfernende Objekte: %1!u!\nEs werden etwa %2 frei%3\n\nRoblox-Prozesse werden beendet. Das Löschen ist endgültig (nichts landet im Papierkorb).%4\n\nFortfahren?",
    "Elementos que se eliminarán: %1!u!\nSe liberarán aproximadamente: %2%3\n\nSe cerrarán los procesos de Roblox. La eliminación es permanente (no se envía a la Papelera).%4\n\n¿Continuar?",
    "Itens a remover: %1!u!\nSerão liberados aproximadamente: %2%3\n\nOs processos do Roblox serão fechados. A exclusão é permanente (nada vai para a Lixeira).%4\n\nContinuar?",
    "Éléments à supprimer : %1!u!\nEspace libéré environ : %2%3\n\nLes processus Roblox seront fermés. La suppression est définitive (rien n'est envoyé à la Corbeille).%4\n\nContinuer ?",
    "Silinecek öğe sayısı: %1!u!\nYaklaşık boşalacak alan: %2%3\n\nRoblox işlemleri kapatılacak. Silme geri alınamaz (Geri Dönüşüm Kutusu'na gönderilmez).%4\n\nDevam edilsin mi?",
    "将删除项目数：%1!u!\n约可释放：%2%3\n\n将关闭 Roblox 进程。删除不可恢复（不会进入回收站）。%4\n\n是否继续？",
    "削除する項目: %1!u! 件\n解放される容量: 約 %2%3\n\nRoblox のプロセスを終了します。削除は元に戻せません（ごみ箱には移動されません）。%4\n\n続行しますか？",
    "삭제할 항목: %1!u!개\n확보되는 공간: 약 %2%3\n\nRoblox 프로세스가 종료됩니다. 삭제는 되돌릴 수 없습니다 (휴지통으로 이동하지 않음).%4\n\n계속하시겠습니까?")
add("CONF_ALL", "\nMode: all user profiles", "\nРежим: все профили пользователей", "\nTryb: wszystkie profile użytkowników", "\nModus: alle Benutzerprofile", "\nModo: todos los perfiles de usuario",
    "\nModo: todos os perfis de usuário", "\nMode : tous les profils utilisateurs", "\nKip: tüm kullanıcı profilleri", "\n模式：所有用户配置文件", "\nモード: すべてのユーザープロファイル", "\n모드: 모든 사용자 프로필")
add("CONF_DANGER", "\n\nWARNING: your Studio data (projects, plugins, autosaves) is selected!", "\n\nВНИМАНИЕ: отмечены ваши данные Studio (проекты, плагины, автосохранения)!",
    "\n\nUWAGA: zaznaczono Twoje dane Studio (projekty, wtyczki, autozapisy)!", "\n\nACHTUNG: Ihre Studio-Daten (Projekte, Plugins, Autospeicherungen) sind ausgewählt!",
    "\n\nATENCIÓN: están seleccionados tus datos de Studio (proyectos, complementos, autoguardados).", "\n\nATENÇÃO: seus dados do Studio (projetos, plugins, salvamentos automáticos) estão selecionados!",
    "\n\nATTENTION : vos données Studio (projets, plugins, sauvegardes automatiques) sont sélectionnées !", "\n\nDİKKAT: Studio verileriniz (projeler, eklentiler, otomatik kayıtlar) seçili!",
    "\n\n注意：已选中您的 Studio 数据（项目、插件、自动保存）！", "\n\n注意: Studio のデータ（プロジェクト、プラグイン、自動保存）が選択されています！", "\n\n주의: Studio 데이터(프로젝트, 플러그인, 자동 저장)가 선택되어 있습니다!")
add("DONE", "Done. Freed about: %1\nCould not remove: %2!u!\nWill be removed after reboot: %3!u!%4", "Готово. Освобождено примерно: %1\nНе удалось удалить: %2!u!\nУдалится после перезагрузки: %3!u!%4",
    "Gotowe. Zwolniono około: %1\nNie udało się usunąć: %2!u!\nZostanie usunięte po ponownym uruchomieniu: %3!u!%4", "Fertig. Etwa %1 freigegeben\nNicht entfernt: %2!u!\nWird nach Neustart entfernt: %3!u!%4",
    "Listo. Liberado aproximadamente: %1\nNo se pudo eliminar: %2!u!\nSe eliminará al reiniciar: %3!u!%4", "Concluído. Liberado aproximadamente: %1\nNão foi possível remover: %2!u!\nSerá removido após reiniciar: %3!u!%4",
    "Terminé. Espace libéré environ : %1\nNon supprimés : %2!u!\nSeront supprimés au redémarrage : %3!u!%4", "Tamamlandı. Yaklaşık boşalan alan: %1\nSilinemeyen: %2!u!\nYeniden başlatınca silinecek: %3!u!%4",
    "完成。约释放：%1\n无法删除：%2!u!\n将在重启后删除：%3!u!%4", "完了しました。解放された容量: 約 %1\n削除できなかった項目: %2!u!\n再起動後に削除: %3!u!%4", "완료되었습니다. 확보된 공간: 약 %1\n삭제하지 못함: %2!u!\n재부팅 후 삭제: %3!u!%4")
add("DONE_BUSY", "\n\nSome files are in use. Close the programs that hold them and run the cleanup again. Details are in rbxclean.log.",
    "\n\nЧасть файлов занята. Закройте программы, которые их держат, и запустите очистку снова. Подробности в rbxclean.log.",
    "\n\nCzęść plików jest używana. Zamknij programy, które je blokują, i uruchom czyszczenie ponownie. Szczegóły w rbxclean.log.",
    "\n\nEinige Dateien sind in Benutzung. Schließen Sie die Programme, die sie blockieren, und starten Sie die Bereinigung erneut. Details in rbxclean.log.",
    "\n\nAlgunos archivos están en uso. Cierra los programas que los usan y vuelve a ejecutar la limpieza. Detalles en rbxclean.log.",
    "\n\nAlguns arquivos estão em uso. Feche os programas que os utilizam e execute a limpeza novamente. Detalhes em rbxclean.log.",
    "\n\nCertains fichiers sont utilisés. Fermez les programmes qui les bloquent et relancez le nettoyage. Détails dans rbxclean.log.",
    "\n\nBazı dosyalar kullanımda. Bunları kullanan programları kapatıp temizliği yeniden çalıştırın. Ayrıntılar rbxclean.log dosyasında.",
    "\n\n部分文件正被占用。请关闭占用它们的程序后重新清理。详情见 rbxclean.log。",
    "\n\n一部のファイルが使用中です。使用しているプログラムを閉じて、もう一度クリーンアップしてください。詳細は rbxclean.log を参照してください。",
    "\n\n일부 파일이 사용 중입니다. 해당 프로그램을 닫고 정리를 다시 실행하세요. 자세한 내용은 rbxclean.log를 확인하세요.")
add("BUSYMSG", "An operation is in progress, please wait.", "Идёт операция, подождите.", "Trwa operacja, proszę czekać.", "Ein Vorgang läuft, bitte warten.", "Hay una operación en curso, espera.",
    "Há uma operação em andamento, aguarde.", "Une opération est en cours, veuillez patienter.", "Bir işlem sürüyor, lütfen bekleyin.", "操作正在进行，请稍候。", "処理中です。しばらくお待ちください。", "작업이 진행 중입니다. 잠시 기다려 주세요.")
add("ELEV", "Cleaning other profiles requires administrator rights.\nRestart the program as administrator?", "Для чистки других профилей нужны права администратора.\nПерезапустить программу от имени администратора?",
    "Czyszczenie innych profili wymaga uprawnień administratora.\nUruchomić program ponownie jako administrator?", "Zum Bereinigen anderer Profile sind Administratorrechte erforderlich.\nProgramm als Administrator neu starten?",
    "Limpiar otros perfiles requiere permisos de administrador.\n¿Reiniciar el programa como administrador?", "Limpar outros perfis requer direitos de administrador.\nReiniciar o programa como administrador?",
    "Le nettoyage des autres profils nécessite les droits administrateur.\nRedémarrer le programme en tant qu'administrateur ?", "Diğer profilleri temizlemek için yönetici hakları gerekir.\nProgram yönetici olarak yeniden başlatılsın mı?",
    "清理其他用户配置文件需要管理员权限。\n是否以管理员身份重新启动程序？", "他のプロファイルを削除するには管理者権限が必要です。\n管理者としてプログラムを再起動しますか？", "다른 프로필을 정리하려면 관리자 권한이 필요합니다.\n관리자 권한으로 프로그램을 다시 시작하시겠습니까?")
add("UNIT_GB", "%1!u!.%2!u! GB", "%1!u!,%2!u! ГБ", "%1!u!,%2!u! GB", "%1!u!,%2!u! GB", "%1!u!,%2!u! GB", "%1!u!,%2!u! GB", "%1!u!,%2!u! Go", "%1!u!,%2!u! GB", "%1!u!.%2!u! GB", "%1!u!.%2!u! GB", "%1!u!.%2!u! GB")
add("UNIT_MB", "%1!u!.%2!u! MB", "%1!u!,%2!u! МБ", "%1!u!,%2!u! MB", "%1!u!,%2!u! MB", "%1!u!,%2!u! MB", "%1!u!,%2!u! MB", "%1!u!,%2!u! Mo", "%1!u!,%2!u! MB", "%1!u!.%2!u! MB", "%1!u!.%2!u! MB", "%1!u!.%2!u! MB")
add("UNIT_KB", "%1!u! KB", "%1!u! КБ", "%1!u! KB", "%1!u! KB", "%1!u! KB", "%1!u! KB", "%1!u! Ko", "%1!u! KB", "%1!u! KB", "%1!u! KB", "%1!u! KB")
add("UNIT_B", "%1!u! B", "%1!u! Б", "%1!u! B", "%1!u! B", "%1!u! B", "%1!u! B", "%1!u! o", "%1!u! B", "%1!u! B", "%1!u! B", "%1!u! B")
add("ADMIN", " (requires administrator)", " (нужны права администратора)", " (wymaga administratora)", " (Administratorrechte erforderlich)", " (requiere administrador)", " (requer administrador)",
    " (droits administrateur requis)", " (yönetici gerekir)", "（需要管理员权限）", "（管理者権限が必要）", " (관리자 권한 필요)")
# --- подписи пунктов ---
add("OLDVER", "Old client versions (the newest one stays)", "Старые версии клиента (самая новая остаётся)", "Stare wersje klienta (najnowsza zostaje)", "Alte Client-Versionen (die neueste bleibt)",
    "Versiones antiguas del cliente (se conserva la más reciente)", "Versões antigas do cliente (a mais recente permanece)", "Anciennes versions du client (la plus récente est conservée)",
    "Eski istemci sürümleri (en yenisi kalır)", "旧版客户端（保留最新版）", "古いクライアントバージョン（最新版は残します）", "이전 클라이언트 버전 (최신 버전은 유지)")
add("LOGS", "Client logs", "Логи клиента", "Logi klienta", "Client-Protokolle", "Registros del cliente", "Logs do cliente", "Journaux du client", "İstemci günlükleri", "客户端日志", "クライアントのログ", "클라이언트 로그")
add("DOWNLOADS", "Client downloads (Downloads)", "Загрузки клиента (Downloads)", "Pobrane pliki klienta (Downloads)", "Client-Downloads (Downloads)", "Descargas del cliente (Downloads)",
    "Downloads do cliente (Downloads)", "Téléchargements du client (Downloads)", "İstemci indirmeleri (Downloads)", "客户端下载文件 (Downloads)", "クライアントのダウンロード (Downloads)", "클라이언트 다운로드 (Downloads)")
add("CACHE", "Resource cache (rbx-storage)", "Кэш ресурсов (rbx-storage)", "Pamięć podręczna zasobów (rbx-storage)", "Ressourcen-Cache (rbx-storage)", "Caché de recursos (rbx-storage)",
    "Cache de recursos (rbx-storage)", "Cache des ressources (rbx-storage)", "Kaynak önbelleği (rbx-storage)", "资源缓存 (rbx-storage)", "リソースキャッシュ (rbx-storage)", "리소스 캐시 (rbx-storage)")
add("CACHEDB", "Resource cache database files", "Файлы базы кэша ресурсов", "Pliki bazy pamięci podręcznej zasobów", "Datenbankdateien des Ressourcen-Caches", "Archivos de base de datos de la caché de recursos",
    "Arquivos de banco de dados do cache de recursos", "Fichiers de base de données du cache des ressources", "Kaynak önbelleği veritabanı dosyaları", "资源缓存数据库文件", "リソースキャッシュのデータベースファイル", "리소스 캐시 데이터베이스 파일")
add("TEMP", "Roblox temp files (Temp)", "Временные файлы Roblox (Temp)", "Pliki tymczasowe Roblox (Temp)", "Temporäre Roblox-Dateien (Temp)", "Archivos temporales de Roblox (Temp)",
    "Arquivos temporários do Roblox (Temp)", "Fichiers temporaires de Roblox (Temp)", "Roblox geçici dosyaları (Temp)", "Roblox 临时文件 (Temp)", "Roblox の一時ファイル (Temp)", "Roblox 임시 파일 (Temp)")
add("DUMPS", "Roblox crash dumps", "Дампы сбоев Roblox", "Zrzuty awarii Roblox", "Roblox-Absturzabbilder", "Volcados de fallos de Roblox", "Despejos de falhas do Roblox", "Vidages d'erreurs de Roblox",
    "Roblox çökme dökümleri", "Roblox 崩溃转储", "Roblox のクラッシュダンプ", "Roblox 크래시 덤프")
add("LOCALSTORE", "Client local data (LocalStorage)", "Локальные данные клиента (LocalStorage)", "Lokalne dane klienta (LocalStorage)", "Lokale Client-Daten (LocalStorage)", "Datos locales del cliente (LocalStorage)",
    "Dados locais do cliente (LocalStorage)", "Données locales du client (LocalStorage)", "İstemci yerel verileri (LocalStorage)", "客户端本地数据 (LocalStorage)", "クライアントのローカルデータ (LocalStorage)", "클라이언트 로컬 데이터 (LocalStorage)")
add("CLIENTSET", "User client settings", "Пользовательские настройки клиента", "Ustawienia użytkownika klienta", "Benutzereinstellungen des Clients", "Ajustes de usuario del cliente",
    "Configurações do usuário do cliente", "Paramètres utilisateur du client", "İstemci kullanıcı ayarları", "客户端用户设置", "クライアントのユーザー設定", "클라이언트 사용자 설정")
add("GBS", "Graphics and controls settings", "Настройки графики и управления", "Ustawienia grafiki i sterowania", "Grafik- und Steuerungseinstellungen", "Ajustes de gráficos y controles",
    "Configurações de gráficos e controles", "Paramètres graphiques et des commandes", "Grafik ve kontrol ayarları", "图形和控制设置", "グラフィックと操作の設定", "그래픽 및 조작 설정")
add("GS", "Global settings", "Глобальные настройки", "Ustawienia globalne", "Globale Einstellungen", "Ajustes globales", "Configurações globais", "Paramètres globaux", "Genel ayarlar", "全局设置", "全体設定", "전역 설정")
add("PLUGINS", "Studio plugins (YOUR DATA)", "Плагины Studio (ВАШИ ДАННЫЕ)", "Wtyczki Studio (TWOJE DANE)", "Studio-Plugins (IHRE DATEN)", "Complementos de Studio (TUS DATOS)", "Plugins do Studio (SEUS DADOS)",
    "Plugins Studio (VOS DONNÉES)", "Studio eklentileri (SİZİN VERİLERİNİZ)", "Studio 插件（您的数据）", "Studio のプラグイン（あなたのデータ）", "Studio 플러그인 (내 데이터)")
add("AUTOSAVES", "Studio autosaves (YOUR DATA)", "Автосохранения Studio (ВАШИ ДАННЫЕ)", "Autozapisy Studio (TWOJE DANE)", "Studio-Autospeicherungen (IHRE DATEN)", "Autoguardados de Studio (TUS DATOS)",
    "Salvamentos automáticos do Studio (SEUS DADOS)", "Sauvegardes automatiques Studio (VOS DONNÉES)", "Studio otomatik kayıtları (SİZİN VERİLERİNİZ)", "Studio 自动保存（您的数据）", "Studio の自動保存（あなたのデータ）", "Studio 자동 저장 (내 데이터)")
add("DOCS", "Documents\\Roblox: Studio projects (YOUR DATA)", "Документы\\Roblox: проекты Studio (ВАШИ ДАННЫЕ)", "Dokumenty\\Roblox: projekty Studio (TWOJE DANE)", "Dokumente\\Roblox: Studio-Projekte (IHRE DATEN)",
    "Documentos\\Roblox: proyectos de Studio (TUS DATOS)", "Documentos\\Roblox: projetos do Studio (SEUS DADOS)", "Documents\\Roblox : projets Studio (VOS DONNÉES)", "Belgeler\\Roblox: Studio projeleri (SİZİN VERİLERİNİZ)",
    "文档\\Roblox：Studio 项目（您的数据）", "ドキュメント\\Roblox: Studio のプロジェクト（あなたのデータ）", "문서\\Roblox: Studio 프로젝트 (내 데이터)")
add("DOCS_OD", "OneDrive\\Documents\\Roblox (YOUR DATA)", "OneDrive\\Documents\\Roblox (ВАШИ ДАННЫЕ)", "OneDrive\\Documents\\Roblox (TWOJE DANE)", "OneDrive\\Documents\\Roblox (IHRE DATEN)",
    "OneDrive\\Documents\\Roblox (TUS DATOS)", "OneDrive\\Documents\\Roblox (SEUS DADOS)", "OneDrive\\Documents\\Roblox (VOS DONNÉES)", "OneDrive\\Documents\\Roblox (SİZİN VERİLERİNİZ)",
    "OneDrive\\Documents\\Roblox（您的数据）", "OneDrive\\Documents\\Roblox（あなたのデータ）", "OneDrive\\Documents\\Roblox (내 데이터)")
add("ROOTDIR", "Roblox folder: client, Studio, versions", "Папка Roblox: клиент, Studio, версии", "Folder Roblox: klient, Studio, wersje", "Roblox-Ordner: Client, Studio, Versionen", "Carpeta de Roblox: cliente, Studio, versiones",
    "Pasta do Roblox: cliente, Studio, versões", "Dossier Roblox : client, Studio, versions", "Roblox klasörü: istemci, Studio, sürümler", "Roblox 文件夹：客户端、Studio、各版本", "Roblox フォルダー: クライアント、Studio、各バージョン", "Roblox 폴더: 클라이언트, Studio, 버전")
add("REG", "Registry: %1", "Реестр: %1", "Rejestr: %1", "Registrierung: %1", "Registro: %1", "Registro: %1", "Registre : %1", "Kayıt defteri: %1", "注册表：%1", "レジストリ: %1", "레지스트리: %1")
add("REG_PROTO", "Registry: protocol %1", "Реестр: протокол %1", "Rejestr: protokół %1", "Registrierung: Protokoll %1", "Registro: protocolo %1", "Registro: protocolo %1", "Registre : protocole %1",
    "Kayıt defteri: %1 protokolü", "注册表：%1 协议", "レジストリ: %1 プロトコル", "레지스트리: %1 프로토콜")
add("REG_UNINST", "Registry: uninstall entry for %1", "Реестр: запись удаления %1", "Rejestr: wpis odinstalowania %1", "Registrierung: Deinstallationseintrag %1", "Registro: entrada de desinstalación de %1",
    "Registro: entrada de desinstalação de %1", "Registre : entrée de désinstallation de %1", "Kayıt defteri: %1 kaldırma kaydı", "注册表：%1 卸载项", "レジストリ: %1 のアンインストール情報", "레지스트리: %1 제거 항목")
add("STARTMENU", "Start menu: Roblox folder", "Меню «Пуск»: папка Roblox", "Menu Start: folder Roblox", "Startmenü: Roblox-Ordner", "Menú Inicio: carpeta de Roblox", "Menu Iniciar: pasta do Roblox",
    "Menu Démarrer : dossier Roblox", "Başlat menüsü: Roblox klasörü", "开始菜单：Roblox 文件夹", "スタートメニュー: Roblox フォルダー", "시작 메뉴: Roblox 폴더")
add("DESK", "Desktop shortcut: %1", "Ярлык на рабочем столе: %1", "Skrót na pulpicie: %1", "Desktop-Verknüpfung: %1", "Acceso directo del escritorio: %1", "Atalho da área de trabalho: %1",
    "Raccourci du Bureau : %1", "Masaüstü kısayolu: %1", "桌面快捷方式：%1", "デスクトップのショートカット: %1", "바탕 화면 바로 가기: %1")
add("DESK_OD", "Shortcut (OneDrive): %1", "Ярлык (OneDrive): %1", "Skrót (OneDrive): %1", "Verknüpfung (OneDrive): %1", "Acceso directo (OneDrive): %1", "Atalho (OneDrive): %1",
    "Raccourci (OneDrive) : %1", "Kısayol (OneDrive): %1", "快捷方式 (OneDrive)：%1", "ショートカット (OneDrive): %1", "바로 가기 (OneDrive): %1")
add("STARTUP_LNK", "Startup: Roblox shortcuts in the Startup folder", "Автозагрузка: ярлыки Roblox в папке Startup", "Autostart: skróty Roblox w folderze Startup", "Autostart: Roblox-Verknüpfungen im Ordner Startup",
    "Inicio automático: accesos directos de Roblox en la carpeta Startup", "Inicialização: atalhos do Roblox na pasta Startup", "Démarrage : raccourcis Roblox dans le dossier Startup",
    "Başlangıç: Startup klasöründeki Roblox kısayolları", "自启动：Startup 文件夹中的 Roblox 快捷方式", "スタートアップ: Startup フォルダー内の Roblox ショートカット", "시작 프로그램: Startup 폴더의 Roblox 바로 가기")
add("RUN", "Startup (%1): %2 → %3%4", "Автозагрузка (%1): %2 → %3%4", "Autostart (%1): %2 → %3%4", "Autostart (%1): %2 → %3%4", "Inicio automático (%1): %2 → %3%4", "Inicialização (%1): %2 → %3%4",
    "Démarrage (%1) : %2 → %3%4", "Başlangıç (%1): %2 → %3%4", "自启动 (%1)：%2 → %3%4", "スタートアップ (%1): %2 → %3%4", "시작 프로그램 (%1): %2 → %3%4")
add("PFOLD", "Old versions in %1%2", "Старые версии в %1%2", "Stare wersje w %1%2", "Alte Versionen in %1%2", "Versiones antiguas en %1%2", "Versões antigas em %1%2", "Anciennes versions dans %1%2",
    "%1 içindeki eski sürümler%2", "%1 中的旧版本%2", "%1 内の古いバージョン%2", "%1의 이전 버전%2")
add("PFALL", "Roblox in %1: the entire client%2", "Roblox в %1: весь клиент%2", "Roblox w %1: cały klient%2", "Roblox in %1: gesamter Client%2", "Roblox en %1: todo el cliente%2", "Roblox em %1: todo o cliente%2",
    "Roblox dans %1 : tout le client%2", "%1 içindeki Roblox: tüm istemci%2", "%1 中的 Roblox：整个客户端%2", "%1 内の Roblox: クライアント全体%2", "%1의 Roblox: 클라이언트 전체%2")
add("STORE", "Roblox from Microsoft Store (package and data)", "Roblox из Microsoft Store (пакет и данные)", "Roblox z Microsoft Store (pakiet i dane)", "Roblox aus dem Microsoft Store (Paket und Daten)",
    "Roblox de Microsoft Store (paquete y datos)", "Roblox da Microsoft Store (pacote e dados)", "Roblox du Microsoft Store (package et données)", "Microsoft Store'daki Roblox (paket ve veriler)",
    "Microsoft Store 版 Roblox（程序包和数据）", "Microsoft Store 版 Roblox（パッケージとデータ）", "Microsoft Store의 Roblox (패키지 및 데이터)")
add("LAUNCHER", "%1 (third-party launcher)", "%1 (сторонний лаунчер)", "%1 (zewnętrzny launcher)", "%1 (Launcher eines Drittanbieters)", "%1 (lanzador de terceros)", "%1 (launcher de terceiros)",
    "%1 (lanceur tiers)", "%1 (üçüncü taraf başlatıcı)", "%1（第三方启动器）", "%1（サードパーティ製ランチャー）", "%1 (서드파티 런처)")
add("STARTUP_STRAP", "Startup: %1 shortcuts", "Автозагрузка: ярлыки %1", "Autostart: skróty %1", "Autostart: %1-Verknüpfungen", "Inicio automático: accesos directos de %1", "Inicialização: atalhos do %1",
    "Démarrage : raccourcis %1", "Başlangıç: %1 kısayolları", "自启动：%1 快捷方式", "スタートアップ: %1 のショートカット", "시작 프로그램: %1 바로 가기")

# Windows PRIMARYLANGID values (winnt.h LANG_*)
LANGIDS = {
    "LANG_ENGLISH": 0x09, "LANG_RUSSIAN": 0x19, "LANG_POLISH": 0x15, "LANG_GERMAN": 0x07,
    "LANG_SPANISH": 0x0A, "LANG_PORTUGUESE": 0x16, "LANG_FRENCH": 0x0C, "LANG_TURKISH": 0x1F,
    "LANG_CHINESE": 0x04, "LANG_JAPANESE": 0x11, "LANG_KOREAN": 0x12,
}
PH = re.compile(r"%([1-9])(!u!)?")

def rstr(s):
    return '"%s"' % (s.replace("\\", "\\\\").replace('"', '\\"')
                     .replace("\n", "\\n").replace("\r", "\\r").replace("\t", "\\t"))

def check_placeholders():
    base = {k: sorted(PH.findall(v[0])) for k, v in S}
    for k, v in S:
        for i in range(1, len(v)):
            got = sorted(PH.findall(v[i]))
            if got != base[k]:
                raise SystemExit("placeholder mismatch: %s / %s: %r != %r" % (k, LANGS[i][0], got, base[k]))

def main(path, nlang):
    check_placeholders()
    langs = LANGS[:nlang]
    out = ["// lang_table.rs - UI string table. Generated by tools/genlang.py; do not edit by hand.",
           "// Languages: %s" % ", ".join(l[0] for l in langs),
           "#![allow(dead_code)]", "",
           "pub struct LangDef {", "    pub code: &'static str,",
           "    pub name: &'static str,", "    pub lang_id: u16,", "}", "",
           "pub const NLANG: usize = %d;" % len(langs),
           "pub const NSTR: usize = %d;" % len(S), "",
           "pub static LANGS: [LangDef; NLANG] = ["]
    for l in langs:
        out += [
            "    LangDef {",
            "        code: %s," % rstr(l[0]),
            "        name: %s," % rstr(l[1]),
            "        lang_id: 0x%02X," % LANGIDS[l[2]],
            "    },",
        ]
    out += ["];", "", "/// String identifiers: index into a row of `STRINGS`.", "pub mod sid {"]
    for i, (k, _) in enumerate(S):
        out.append("    pub const %s: usize = %d;" % (k, i))
    out += ["}", "", "pub static STRINGS: [[&str; NSTR]; NLANG] = ["]
    for i, l in enumerate(langs):
        out.append("    [")
        out.append("        // %s" % l[0])
        for k, v in S:
            out.append("        %s," % rstr(v[i]))
        out.append("    ],")
    out += ["];", ""]
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(out))
    print("keys", len(S), "langs", len(langs), "->", path)

if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "src/lang_table.rs",
         int(sys.argv[2]) if len(sys.argv) > 2 else len(LANGS))
