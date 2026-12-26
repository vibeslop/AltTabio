//! Russian UI translations.
pub(super) const ENTRIES: &[(&str, &str)] = &[
    (
        "Autostart was not enabled because non-elevated processes can replace {path}. Move AltTabio to an administrator-writable-only folder first.",
        "Автозапуск не включён: процессы без прав администратора могут заменить {path}. Сначала переместите AltTabio в папку, которую могут изменять только администраторы.",
    ),
    (
        "The installation path contains a reparse point: {path}. Use a protected folder without links or mounted folders.",
        "Путь установки содержит точку повторной обработки: {path}. Используйте защищённую папку без ссылок и подключённых папок.",
    ),
    (
        "The new input-hook settings could not be activated. {error}",
        "Не удалось применить новые настройки перехвата ввода. {error}",
    ),
    (
        "The previous input hooks could not be restored. {error}",
        "Не удалось восстановить прежние перехватчики ввода. {error}",
    ),
    (
        "Settings rollback also failed: {error}",
        "Также не удалось восстановить настройки: {error}",
    ),
    (
        "Autostart rollback also failed: {error}",
        "Также не удалось восстановить автозапуск: {error}",
    ),
    (
        concat!("AltTabio\nVersion ", env!("CARGO_PKG_VERSION")),
        concat!("AltTabio\nВерсия ", env!("CARGO_PKG_VERSION")),
    ),
    ("Technical details", "Технические подробности"),
    (
        "Could not watch window events: {error}\n\nLive window-list updates and Remote Desktop passthrough tracking are disabled until AltTabio is restarted.",
        "Не удалось отслеживать события окон: {error}\n\nОбновление списка окон в реальном времени и отслеживание режима передачи ввода в Удалённый рабочий стол отключены до перезапуска AltTabio.",
    ),
    (
        "Could not start reliable live window-list updates: {error}\n\nThe window event watcher has been disabled.",
        "Не удалось запустить надёжное обновление списка окон в реальном времени: {error}\n\nОтслеживание событий окон отключено.",
    ),
    ("No matching windows", "Нет подходящих окон"),
    ("Settings", "Настройки"),
    ("AltTabio Settings", "Настройки AltTabio"),
    ("General", "Общие"),
    ("Switching", "Переключение"),
    ("Appearance", "Внешний вид"),
    ("Display", "Мониторы"),
    ("Experimental", "Эксперименты"),
    ("About", "О программе"),
    (
        "Startup, language, and updates.",
        "Запуск, язык и обновления.",
    ),
    (
        "Choose how you move between windows.",
        "Выберите способ переключения окон.",
    ),
    (
        "The look of your switcher.",
        "Внешний вид переключателя окон.",
    ),
    ("Windows across your monitors.", "Окна на ваших мониторах."),
    (
        "These features may not work reliably.",
        "Эти функции могут работать нестабильно.",
    ),
    ("Language", "Язык"),
    ("System", "Системный"),
    ("Auto", "Системная"),
    ("Light", "Светлая"),
    ("Dark", "Тёмная"),
    ("Theme", "Тема"),
    ("App icon", "Значок приложения"),
    ("Azure", "Лазурный"),
    ("Copper", "Медный"),
    ("Ember", "Угли"),
    ("Indigo", "Индиго"),
    ("Orchid", "Орхидея"),
    ("Rosewood", "Палисандр"),
    ("Vermilion", "Киноварь"),
    ("Violet", "Фиолетовый"),
    ("Keyboard", "Клавиатура"),
    ("Mouse", "Мышь"),
    ("Window list", "Список окон"),
    ("Preview", "Предпросмотр"),
    ("Start at sign-in", "Запускать при входе в систему"),
    ("Replace Alt+Tab", "Заменить Alt+Tab"),
    ("Replace Win+Tab", "Заменить Win+Tab"),
    ("Type to search", "Поиск вводом текста"),
    (
        "Switch when Alt is released",
        "Переключать при отпускании Alt",
    ),
    ("Select on hover", "Выбирать при наведении"),
    ("Automatic updates", "Автообновление"),
    ("Text and icon size", "Размер текста и значков"),
    ("Compact list", "Компактный список"),
    ("Large icons", "Крупные значки"),
    ("Number shortcuts", "Выбор цифрами"),
    ("App names under titles", "Имена приложений под заголовками"),
    ("Visible borders", "Видимые границы"),
    (
        "Live window preview",
        "Предпросмотр окон в реальном времени",
    ),
    (
        "Preview in desktop position",
        "Предпросмотр в позиции на рабочем столе",
    ),
    (
        "Only show windows on the current monitor",
        "Только окна текущего монитора",
    ),
    (
        "Right-button + scroll switching",
        "Переключение ПКМ + колесо",
    ),
    (
        "Check for and install updates automatically.",
        "Автоматически проверять и устанавливать обновления.",
    ),
    (
        "Find a window by typing while the switcher is open.",
        "Введите текст в переключателе, чтобы найти окно.",
    ),
    (
        "Select a window when the pointer moves over it.",
        "Выбирать окно при наведении указателя.",
    ),
    (
        "Show the window where it sits on the desktop.",
        "Показывать окно в его позиции на рабочем столе.",
    ),
    (
        "Hold RMB and scroll up or down to switch windows.",
        "Удерживайте ПКМ и крутите колесо для смены окон.",
    ),
    (
        "In some applications, the switcher may open slowly or fail to open. May also interfere with context menus or mouse gestures.",
        "В некоторых приложениях переключатель может открываться медленно или не открываться. Возможны помехи контекстным меню и жестам мыши.",
    ),
    (
        "Open-source window switcher for Windows.",
        "Переключатель окон для Windows с открытым исходным кодом.",
    ),
    ("Version {version}", "Версия {version}"),
    ("MIT License", "Лицензия MIT"),
    ("Save changes", "Сохранить"),
    ("Cancel", "Отмена"),
    ("Close", "Закрыть"),
    ("Open Switcher", "Открыть переключатель"),
    ("About AltTabio", "Об AltTabio"),
    ("Check for Updates...", "Проверить обновления..."),
    ("Update status...", "Состояние обновления..."),
    ("Exit", "Выход"),
    ("Close\tF4", "Закрыть\tF4"),
    ("Minimize\tF5", "Свернуть\tF5"),
    ("Maximize\tF6", "Развернуть\tF6"),
    ("Restore\tF7", "Восстановить\tF7"),
    ("Terminate\tF8", "Завершить процесс\tF8"),
    ("Run\tF9", "Запустить\tF9"),
    ("AltTabio updates", "Обновления AltTabio"),
    ("Hide details", "Скрыть подробности"),
    (
        "AltTabio will restart when the update is ready.",
        "AltTabio перезапустится, когда обновление будет готово.",
    ),
    (
        "Automatic updates are on. AltTabio will restart when you’re away.",
        "Автообновление включено. AltTabio перезапустится, когда вы не будете пользоваться компьютером.",
    ),
    (
        "Restart AltTabio when you’re ready to finish the update.",
        "Перезапустите AltTabio, когда будете готовы завершить обновление.",
    ),
    ("Checking for updates…", "Проверка обновлений…"),
    (
        "Looking for a newer version of AltTabio.",
        "Поиск новой версии AltTabio.",
    ),
    (
        "Installed version {version}",
        "Установлена версия {version}",
    ),
    ("You’re up to date", "Установлена последняя версия"),
    (
        "AltTabio {version} is the latest version.",
        "AltTabio {version} — последняя версия.",
    ),
    ("Checked just now", "Только что проверено"),
    ("Checked {minutes} min ago", "Проверено {minutes} мин назад"),
    ("Check again", "Проверить снова"),
    (
        "AltTabio {version} is available",
        "Доступна версия AltTabio {version}",
    ),
    (
        "You have version {version}. Installing this update will restart AltTabio.",
        "У вас версия {version}. При установке обновления AltTabio перезапустится.",
    ),
    ("Your settings will be kept.", "Ваши настройки сохранятся."),
    ("Install and restart", "Установить и перезапустить"),
    ("Later", "Позже"),
    ("Downloading update…", "Загрузка обновления…"),
    (
        "You can hide this window. The update will continue.",
        "Это окно можно скрыть. Обновление продолжится.",
    ),
    (
        "{received} MB of {total} MB  ({percent}%)",
        "{received} МБ из {total} МБ  ({percent}%)",
    ),
    ("Hide", "Скрыть"),
    ("Verifying update…", "Проверка подлинности…"),
    (
        "Checking the download before installing it.",
        "Проверка загруженных файлов перед установкой.",
    ),
    ("Preparing update…", "Подготовка обновления…"),
    (
        "Getting ready to restart AltTabio.",
        "Подготовка к перезапуску AltTabio.",
    ),
    ("Update ready to install", "Обновление готово к установке"),
    (
        "AltTabio {version} has been downloaded and verified.",
        "Версия AltTabio {version} загружена и проверена.",
    ),
    (
        "If you choose Later, AltTabio will restart when you’re away.",
        "Если выбрать «Позже», AltTabio перезапустится, когда вы не будете пользоваться компьютером.",
    ),
    (
        "Restart AltTabio to finish installing it. Your settings will be kept.",
        "Перезапустите AltTabio для завершения установки. Ваши настройки сохранятся.",
    ),
    ("Restart now", "Перезапустить сейчас"),
    ("Restarting AltTabio…", "Перезапуск AltTabio…"),
    (
        "The update is ready. AltTabio will reopen shortly.",
        "Обновление готово. AltTabio скоро запустится снова.",
    ),
    (
        "Couldn’t check for updates",
        "Не удалось проверить обновления",
    ),
    (
        "Couldn’t download update",
        "Не удалось загрузить обновление",
    ),
    (
        "Couldn’t verify the update",
        "Не удалось подтвердить обновление",
    ),
    (
        "Couldn’t prepare the update",
        "Не удалось подготовить обновление",
    ),
    (
        "Couldn’t restart AltTabio",
        "Не удалось перезапустить AltTabio",
    ),
    (
        "The update check didn’t finish. Try again in a moment.",
        "Проверка обновлений не завершена. Повторите попытку чуть позже.",
    ),
    (
        "The download didn’t finish. You can try again.",
        "Загрузка не завершена. Повторите попытку.",
    ),
    (
        "The download didn’t pass the security checks. The update wasn’t installed.",
        "Загруженные файлы не прошли проверку безопасности. Обновление не установлено.",
    ),
    (
        "There was a problem reading or saving the update files. Check disk space and folder permissions, then try again.",
        "Не удалось прочитать или сохранить файлы обновления. Проверьте свободное место и права доступа к папке, затем повторите попытку.",
    ),
    (
        "AltTabio couldn’t prepare the restart. You can try again.",
        "Не удалось подготовить перезапуск AltTabio. Повторите попытку.",
    ),
    (
        "You’re still on version {version}.",
        "У вас по-прежнему версия {version}.",
    ),
    ("Try again", "Повторить"),
    ("Retry and restart", "Повторить и перезапустить"),
    ("View releases", "Открыть выпуски"),
    ("Retry restart", "Повторить перезапуск"),
    (
        "Can’t install this update",
        "Невозможно установить обновление",
    ),
    (
        "AltTabio {version} is available, but this folder allows other apps to replace AltTabio.",
        "Доступна версия AltTabio {version}, но эта папка позволяет другим приложениям заменять AltTabio.",
    ),
    (
        "AltTabio {version} is available, but the installation folder could not be checked.",
        "Доступна версия AltTabio {version}, но не удалось проверить папку установки.",
    ),
    (
        "Install the release in a folder only administrators can change.",
        "Установите выпуск в папку, которую могут изменять только администраторы.",
    ),
    (
        "You’re using a local build",
        "Вы используете локальную сборку",
    ),
    (
        "This copy doesn’t update itself from published releases.",
        "Эта копия не обновляется из опубликованных выпусков.",
    ),
    (
        "Install a published release to use automatic updates.",
        "Для автообновления установите опубликованный выпуск.",
    ),
    (
        "AltTabio could not complete this action.",
        "Не удалось выполнить это действие в AltTabio.",
    ),
    (
        "Could not read settings from {path}: {error}",
        "Не удалось прочитать настройки из {path}: {error}",
    ),
    (
        "Could not save settings to {path}: {error}",
        "Не удалось сохранить настройки в {path}: {error}",
    ),
    (
        "Could not open settings: {error}",
        "Не удалось открыть настройки: {error}",
    ),
    (
        "Could not select the Settings page: {error}",
        "Не удалось выбрать страницу настроек: {error}",
    ),
    (
        "Autostart status could not be read. {error}",
        "Не удалось прочитать состояние автозапуска. {error}",
    ),
    (
        "Could not update the tray icon. {error}",
        "Не удалось обновить значок в трее. {error}",
    ),
    (
        "Could not update the overlay theme. {error}",
        "Не удалось обновить тему переключателя. {error}",
    ),
];
