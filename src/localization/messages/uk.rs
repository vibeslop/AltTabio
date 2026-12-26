//! Ukrainian UI translations.
pub(super) const ENTRIES: &[(&str, &str)] = &[
    (
        "Autostart was not enabled because non-elevated processes can replace {path}. Move AltTabio to an administrator-writable-only folder first.",
        "Автозапуск не ввімкнено: процеси без прав адміністратора можуть замінити {path}. Спочатку перемістіть AltTabio до папки, яку можуть змінювати лише адміністратори.",
    ),
    (
        "The installation path contains a reparse point: {path}. Use a protected folder without links or mounted folders.",
        "Шлях встановлення містить точку повторного аналізу: {path}. Використовуйте захищену папку без посилань і підключених папок.",
    ),
    (
        "The new input-hook settings could not be activated. {error}",
        "Не вдалося застосувати нові налаштування перехоплення вводу. {error}",
    ),
    (
        "The previous input hooks could not be restored. {error}",
        "Не вдалося відновити попередні перехоплювачі вводу. {error}",
    ),
    (
        "Settings rollback also failed: {error}",
        "Також не вдалося відновити налаштування: {error}",
    ),
    (
        "Autostart rollback also failed: {error}",
        "Також не вдалося відновити автозапуск: {error}",
    ),
    (
        concat!("AltTabio\nVersion ", env!("CARGO_PKG_VERSION")),
        concat!("AltTabio\nВерсія ", env!("CARGO_PKG_VERSION")),
    ),
    ("Technical details", "Технічні подробиці"),
    (
        "Could not watch window events: {error}\n\nLive window-list updates and Remote Desktop passthrough tracking are disabled until AltTabio is restarted.",
        "Не вдалося відстежувати події вікон: {error}\n\nОновлення списку вікон у реальному часі та відстеження передавання вводу до Віддаленого робочого столу вимкнено до перезапуску AltTabio.",
    ),
    (
        "Could not start reliable live window-list updates: {error}\n\nThe window event watcher has been disabled.",
        "Не вдалося запустити надійне оновлення списку вікон у реальному часі: {error}\n\nВідстеження подій вікон вимкнено.",
    ),
    ("No matching windows", "Немає відповідних вікон"),
    ("Settings", "Налаштування"),
    ("AltTabio Settings", "Налаштування AltTabio"),
    ("General", "Загальні"),
    ("Switching", "Перемикання"),
    ("Appearance", "Вигляд"),
    ("Display", "Монітори"),
    ("Experimental", "Експерименти"),
    ("About", "Про програму"),
    (
        "Startup, language, and updates.",
        "Запуск, мова та оновлення.",
    ),
    (
        "Choose how you move between windows.",
        "Виберіть спосіб перемикання вікон.",
    ),
    (
        "The look of your switcher.",
        "Зовнішній вигляд перемикача вікон.",
    ),
    ("Windows across your monitors.", "Вікна на ваших моніторах."),
    (
        "These features may not work reliably.",
        "Ці функції можуть працювати нестабільно.",
    ),
    ("Language", "Мова"),
    ("System", "Системна"),
    ("Auto", "Системна"),
    ("Light", "Світла"),
    ("Dark", "Темна"),
    ("Theme", "Тема"),
    ("App icon", "Значок програми"),
    ("Azure", "Лазуровий"),
    ("Copper", "Мідний"),
    ("Ember", "Жар"),
    ("Indigo", "Індиго"),
    ("Orchid", "Орхідея"),
    ("Rosewood", "Палісандр"),
    ("Vermilion", "Кіновар"),
    ("Violet", "Фіолетовий"),
    ("Keyboard", "Клавіатура"),
    ("Mouse", "Миша"),
    ("Window list", "Список вікон"),
    ("Preview", "Попередній перегляд"),
    ("Start at sign-in", "Запускати під час входу"),
    ("Replace Alt+Tab", "Замінити Alt+Tab"),
    ("Replace Win+Tab", "Замінити Win+Tab"),
    ("Type to search", "Пошук введенням тексту"),
    (
        "Switch when Alt is released",
        "Перемикати після відпускання Alt",
    ),
    ("Select on hover", "Вибирати при наведенні"),
    ("Automatic updates", "Автооновлення"),
    ("Text and icon size", "Розмір тексту та значків"),
    ("Compact list", "Компактний список"),
    ("Large icons", "Великі значки"),
    ("Number shortcuts", "Вибір цифрами"),
    ("App names under titles", "Назви програм під заголовками"),
    ("Visible borders", "Видимі межі"),
    ("Live window preview", "Перегляд вікон у реальному часі"),
    (
        "Preview in desktop position",
        "Перегляд у позиції на робочому столі",
    ),
    (
        "Only show windows on the current monitor",
        "Лише вікна поточного монітора",
    ),
    (
        "Right-button + scroll switching",
        "Перемикання ПКМ + колесо",
    ),
    (
        "Check for and install updates automatically.",
        "Автоматично перевіряти та встановлювати оновлення.",
    ),
    (
        "Find a window by typing while the switcher is open.",
        "Введіть текст у перемикачі, щоб знайти вікно.",
    ),
    (
        "Select a window when the pointer moves over it.",
        "Вибирати вікно при наведенні вказівника.",
    ),
    (
        "Show the window where it sits on the desktop.",
        "Показувати вікно на його місці на робочому столі.",
    ),
    (
        "Hold RMB and scroll up or down to switch windows.",
        "Утримуйте ПКМ і крутіть колесо для зміни вікон.",
    ),
    (
        "In some applications, the switcher may open slowly or fail to open. May also interfere with context menus or mouse gestures.",
        "У деяких програмах перемикач може відкриватися повільно або не відкриватися. Можливі перешкоди контекстним меню та жестам миші.",
    ),
    (
        "Open-source window switcher for Windows.",
        "Перемикач вікон із відкритим кодом для Windows.",
    ),
    ("Version {version}", "Версія {version}"),
    ("MIT License", "Ліцензія MIT"),
    ("Save changes", "Зберегти"),
    ("Cancel", "Скасувати"),
    ("Close", "Закрити"),
    ("Open Switcher", "Відкрити перемикач"),
    ("About AltTabio", "Про AltTabio"),
    ("Check for Updates...", "Перевірити оновлення..."),
    ("Update status...", "Стан оновлення..."),
    ("Exit", "Вихід"),
    ("Close\tF4", "Закрити\tF4"),
    ("Minimize\tF5", "Згорнути\tF5"),
    ("Maximize\tF6", "Розгорнути\tF6"),
    ("Restore\tF7", "Відновити\tF7"),
    ("Terminate\tF8", "Завершити процес\tF8"),
    ("Run\tF9", "Запустити\tF9"),
    ("AltTabio updates", "Оновлення AltTabio"),
    ("Hide details", "Сховати подробиці"),
    (
        "AltTabio will restart when the update is ready.",
        "AltTabio перезапуститься, коли оновлення буде готове.",
    ),
    (
        "Automatic updates are on. AltTabio will restart when you’re away.",
        "Автооновлення ввімкнено. AltTabio перезапуститься, коли ви не користуватиметеся ПК.",
    ),
    (
        "Restart AltTabio when you’re ready to finish the update.",
        "Перезапустіть AltTabio, коли будете готові завершити оновлення.",
    ),
    ("Checking for updates…", "Перевірка оновлень…"),
    (
        "Looking for a newer version of AltTabio.",
        "Пошук новішої версії AltTabio.",
    ),
    (
        "Installed version {version}",
        "Встановлена версія {version}",
    ),
    ("You’re up to date", "Встановлено останню версію"),
    (
        "AltTabio {version} is the latest version.",
        "AltTabio {version} — остання версія.",
    ),
    ("Checked just now", "Щойно перевірено"),
    ("Checked {minutes} min ago", "Перевірено {minutes} хв тому"),
    ("Check again", "Перевірити знову"),
    (
        "AltTabio {version} is available",
        "Доступна версія AltTabio {version}",
    ),
    (
        "You have version {version}. Installing this update will restart AltTabio.",
        "У вас версія {version}. Встановлення оновлення перезапустить AltTabio.",
    ),
    (
        "Your settings will be kept.",
        "Ваші налаштування збережуться.",
    ),
    ("Install and restart", "Встановити й перезапустити"),
    ("Later", "Пізніше"),
    ("Downloading update…", "Завантаження оновлення…"),
    (
        "You can hide this window. The update will continue.",
        "Це вікно можна сховати. Оновлення продовжиться.",
    ),
    (
        "{received} MB of {total} MB  ({percent}%)",
        "{received} МБ із {total} МБ  ({percent}%)",
    ),
    ("Hide", "Сховати"),
    ("Verifying update…", "Перевірка цілісності…"),
    (
        "Checking the download before installing it.",
        "Перевірка завантажених файлів перед встановленням.",
    ),
    ("Preparing update…", "Підготовка оновлення…"),
    (
        "Getting ready to restart AltTabio.",
        "Підготовка до перезапуску AltTabio.",
    ),
    (
        "Update ready to install",
        "Оновлення готове до встановлення",
    ),
    (
        "AltTabio {version} has been downloaded and verified.",
        "AltTabio {version} завантажено й перевірено.",
    ),
    (
        "If you choose Later, AltTabio will restart when you’re away.",
        "Якщо вибрати «Пізніше», AltTabio перезапуститься, коли ви не користуватиметеся ПК.",
    ),
    (
        "Restart AltTabio to finish installing it. Your settings will be kept.",
        "Перезапустіть AltTabio для завершення встановлення. Ваші налаштування збережуться.",
    ),
    ("Restart now", "Перезапустити зараз"),
    ("Restarting AltTabio…", "Перезапуск AltTabio…"),
    (
        "The update is ready. AltTabio will reopen shortly.",
        "Оновлення готове. AltTabio невдовзі відкриється знову.",
    ),
    (
        "Couldn’t check for updates",
        "Не вдалося перевірити оновлення",
    ),
    (
        "Couldn’t download update",
        "Не вдалося завантажити оновлення",
    ),
    (
        "Couldn’t verify the update",
        "Не вдалося підтвердити оновлення",
    ),
    (
        "Couldn’t prepare the update",
        "Не вдалося підготувати оновлення",
    ),
    (
        "Couldn’t restart AltTabio",
        "Не вдалося перезапустити AltTabio",
    ),
    (
        "The update check didn’t finish. Try again in a moment.",
        "Перевірку оновлень не завершено. Спробуйте ще раз трохи згодом.",
    ),
    (
        "The download didn’t finish. You can try again.",
        "Завантаження не завершено. Спробуйте ще раз.",
    ),
    (
        "The download didn’t pass the security checks. The update wasn’t installed.",
        "Завантажені файли не пройшли перевірку безпеки. Оновлення не встановлено.",
    ),
    (
        "There was a problem reading or saving the update files. Check disk space and folder permissions, then try again.",
        "Не вдалося прочитати або зберегти файли оновлення. Перевірте вільне місце та права доступу до папки й спробуйте ще раз.",
    ),
    (
        "AltTabio couldn’t prepare the restart. You can try again.",
        "Не вдалося підготувати перезапуск AltTabio. Спробуйте ще раз.",
    ),
    (
        "You’re still on version {version}.",
        "У вас досі версія {version}.",
    ),
    ("Try again", "Повторити"),
    ("Retry and restart", "Повторити й перезапустити"),
    ("View releases", "Відкрити випуски"),
    ("Retry restart", "Повторити перезапуск"),
    (
        "Can’t install this update",
        "Неможливо встановити оновлення",
    ),
    (
        "AltTabio {version} is available, but this folder allows other apps to replace AltTabio.",
        "Доступна версія AltTabio {version}, але ця папка дозволяє іншим програмам замінювати AltTabio.",
    ),
    (
        "AltTabio {version} is available, but the installation folder could not be checked.",
        "Доступна версія AltTabio {version}, але не вдалося перевірити папку встановлення.",
    ),
    (
        "Install the release in a folder only administrators can change.",
        "Встановіть випуск у папку, яку можуть змінювати лише адміністратори.",
    ),
    (
        "You’re using a local build",
        "Ви використовуєте локальну збірку",
    ),
    (
        "This copy doesn’t update itself from published releases.",
        "Ця копія не оновлюється з опублікованих випусків.",
    ),
    (
        "Install a published release to use automatic updates.",
        "Для автооновлення встановіть опублікований випуск.",
    ),
    (
        "AltTabio could not complete this action.",
        "Не вдалося виконати цю дію в AltTabio.",
    ),
    (
        "Could not read settings from {path}: {error}",
        "Не вдалося прочитати налаштування з {path}: {error}",
    ),
    (
        "Could not save settings to {path}: {error}",
        "Не вдалося зберегти налаштування до {path}: {error}",
    ),
    (
        "Could not open settings: {error}",
        "Не вдалося відкрити налаштування: {error}",
    ),
    (
        "Could not select the Settings page: {error}",
        "Не вдалося вибрати сторінку налаштувань: {error}",
    ),
    (
        "Autostart status could not be read. {error}",
        "Не вдалося прочитати стан автозапуску. {error}",
    ),
    (
        "Could not update the tray icon. {error}",
        "Не вдалося оновити значок у треї. {error}",
    ),
    (
        "Could not update the overlay theme. {error}",
        "Не вдалося оновити тему перемикача. {error}",
    ),
];
