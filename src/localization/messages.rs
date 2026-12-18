//! English source messages and their Russian and Simplified Chinese translations.
use super::Language;

macro_rules! messages {
    ($(($en:expr, $ru:expr, $zh:expr)),+ $(,)?) => {
        pub(super) fn translate(language: Language, source: &str) -> &str {
            match language {
                Language::Russian => match source { $($en => $ru,)+ _ => source },
                Language::SimplifiedChinese => match source { $($en => $zh,)+ _ => source },
                Language::System | Language::English => source,
            }
        }
        #[cfg(test)]
        const MESSAGES: &[(&str, &str, &str)] = &[$(($en, $ru, $zh),)+];
    };
}

messages! {
    ("Autostart was not enabled because non-elevated processes can replace {path}. Move AltTabio to an administrator-writable-only folder first.", "Автозапуск не включён: процессы без прав администратора могут заменить {path}. Сначала переместите AltTabio в папку, которую могут изменять только администраторы.", "未启用自动启动，因为非管理员进程可以替换 {path}。请先将 AltTabio 移至仅管理员可以修改的文件夹。"),
    ("The installation path contains a reparse point: {path}. Use a protected folder without links or mounted folders.", "Путь установки содержит точку повторной обработки: {path}. Используйте защищённую папку без ссылок и подключённых папок.", "安装路径包含重解析点：{path}。请使用不含链接或挂载文件夹的受保护文件夹。"),
    ("The new input-hook settings could not be activated. {error}", "Не удалось применить новые настройки перехвата ввода. {error}", "无法启用新的输入钩子设置。{error}"),
    ("The previous input hooks could not be restored. {error}", "Не удалось восстановить прежние перехватчики ввода. {error}", "无法恢复原有的输入钩子。{error}"),
    ("Settings rollback also failed: {error}", "Также не удалось восстановить настройки: {error}", "还原设置也失败了：{error}"),
    ("Autostart rollback also failed: {error}", "Также не удалось восстановить автозапуск: {error}", "还原自动启动设置也失败了：{error}"),
    (concat!("AltTabio\nVersion ", env!("CARGO_PKG_VERSION")), concat!("AltTabio\nВерсия ", env!("CARGO_PKG_VERSION")), concat!("AltTabio\n版本 ", env!("CARGO_PKG_VERSION"))),
    ("Technical details", "Технические подробности", "技术详情"),
    ("Could not watch window events: {error}\n\nLive window-list updates and Remote Desktop passthrough tracking are disabled until AltTabio is restarted.", "Не удалось отслеживать события окон: {error}\n\nОбновление списка окон в реальном времени и отслеживание режима передачи ввода в Удалённый рабочий стол отключены до перезапуска AltTabio.", "无法监视窗口事件：{error}\n\n窗口列表实时更新和远程桌面输入直通状态跟踪已禁用，直到重新启动 AltTabio。"),
    ("Could not start reliable live window-list updates: {error}\n\nThe window event watcher has been disabled.", "Не удалось запустить надёжное обновление списка окон в реальном времени: {error}\n\nОтслеживание событий окон отключено.", "无法启动可靠的窗口列表实时更新：{error}\n\n窗口事件监视已禁用。"),
    ("Enter to switch", "Enter для перехода", "按回车键切换"),
    ("No matching windows", "Нет подходящих окон", "没有匹配的窗口"),
    ("Settings", "Настройки", "设置"),
    ("AltTabio Settings", "Настройки AltTabio", "AltTabio 设置"),
    ("General", "Общие", "常规"),
    ("Switching", "Переключение", "切换"),
    ("Appearance", "Внешний вид", "外观"),
    ("Display", "Мониторы", "显示器"),
    ("Experimental", "Эксперименты", "实验性功能"),
    ("About", "О программе", "关于"),
    ("Startup, language, and updates.", "Запуск, язык и обновления.", "启动、语言和更新。"),
    ("Choose how you move between windows.", "Выберите способ переключения окон.", "选择窗口切换方式。"),
    ("The look of your switcher.", "Внешний вид переключателя окон.", "切换器的外观。"),
    ("Windows across your monitors.", "Окна на ваших мониторах.", "多显示器窗口设置。"),
    ("These features may not work reliably.", "Эти функции могут работать нестабильно.", "这些功能可能不够稳定。"),
    ("Language", "Язык", "语言"),
    ("System", "Системный", "跟随系统"),
    ("Auto", "Системная", "跟随系统"),
    ("Light", "Светлая", "浅色"),
    ("Dark", "Тёмная", "深色"),
    ("Theme", "Тема", "主题"),
    ("App icon", "Значок приложения", "应用图标"),
    ("Azure", "Лазурный", "天蓝"),
    ("Copper", "Медный", "铜色"),
    ("Ember", "Угли", "余烬"),
    ("Indigo", "Индиго", "靛蓝"),
    ("Orchid", "Орхидея", "兰紫"),
    ("Rosewood", "Палисандр", "玫瑰木"),
    ("Vermilion", "Киноварь", "朱红"),
    ("Violet", "Фиолетовый", "紫罗兰"),
    ("Keyboard", "Клавиатура", "键盘"),
    ("Mouse", "Мышь", "鼠标"),
    ("Window list", "Список окон", "窗口列表"),
    ("Preview", "Предпросмотр", "预览"),
    ("Start at sign-in", "Запускать при входе в систему", "登录时启动"),
    ("Replace Alt+Tab", "Заменить Alt+Tab", "替换 Alt+Tab"),
    ("Replace Win+Tab", "Заменить Win+Tab", "替换 Win+Tab"),
    ("Type to search", "Поиск вводом текста", "键入以搜索"),
    ("Switch when Alt is released", "Переключать при отпускании Alt", "松开 Alt 时切换"),
    ("Select on hover", "Выбирать при наведении", "悬停时选中"),
    ("Automatic updates", "Автообновление", "自动更新"),
    ("Text and icon size", "Размер текста и значков", "文字和图标大小"),
    ("Compact list", "Компактный список", "紧凑列表"),
    ("Large icons", "Крупные значки", "大图标"),
    ("Number shortcuts", "Выбор цифрами", "数字快捷键"),
    ("App names under titles", "Имена приложений под заголовками", "在标题下显示应用名称"),
    ("Visible borders", "Видимые границы", "显示边框"),
    ("Live window preview", "Предпросмотр окон в реальном времени", "实时窗口预览"),
    ("Preview in desktop position", "Предпросмотр в позиции на рабочем столе", "按桌面位置预览"),
    ("Only show windows on the current monitor", "Только окна текущего монитора", "仅显示当前显示器上的窗口"),
    ("Right-button + scroll switching", "Переключение ПКМ + колесо", "右键加滚轮切换"),
    ("Check for and install updates automatically.", "Автоматически проверять и устанавливать обновления.", "自动检查并安装更新。"),
    ("Find a window by typing while the switcher is open.", "Введите текст в переключателе, чтобы найти окно.", "切换器打开时，键入文字即可查找窗口。"),
    ("Select a window when the pointer moves over it.", "Выбирать окно при наведении указателя.", "指针移到窗口上时选中该窗口。"),
    ("Show the window where it sits on the desktop.", "Показывать окно в его позиции на рабочем столе.", "在窗口实际的桌面位置显示预览。"),
    ("Hold RMB and scroll up or down to switch windows.", "Удерживайте ПКМ и крутите колесо для смены окон.", "按住鼠标右键并上下滚动以切换窗口。"),
    ("In some applications, the switcher may open slowly or fail to open. May also interfere with context menus or mouse gestures.", "В некоторых приложениях переключатель может открываться медленно или не открываться. Возможны помехи контекстным меню и жестам мыши.", "在某些应用中，切换器可能打开缓慢或无法打开。也可能影响右键菜单或鼠标手势。"),
    ("Open-source window switcher for Windows.", "Переключатель окон для Windows с открытым исходным кодом.", "适用于 Windows 的开源窗口切换器。"),
    ("Version {version}", "Версия {version}", "版本 {version}"),
    ("MIT License", "Лицензия MIT", "MIT 许可证"),
    ("Save changes", "Сохранить", "保存更改"),
    ("Cancel", "Отмена", "取消"),
    ("Close", "Закрыть", "关闭"),
    ("Open Switcher", "Открыть переключатель", "打开切换器"),
    ("About AltTabio", "Об AltTabio", "关于 AltTabio"),
    ("Check for Updates...", "Проверить обновления...", "检查更新..."),
    ("Update status...", "Состояние обновления...", "更新状态..."),
    ("Exit", "Выход", "退出"),
    ("Close\tF4", "Закрыть\tF4", "关闭\tF4"),
    ("Minimize\tF5", "Свернуть\tF5", "最小化\tF5"),
    ("Maximize\tF6", "Развернуть\tF6", "最大化\tF6"),
    ("Restore\tF7", "Восстановить\tF7", "还原\tF7"),
    ("Terminate\tF8", "Завершить процесс\tF8", "结束进程\tF8"),
    ("Run\tF9", "Запустить\tF9", "运行\tF9"),
    ("AltTabio updates", "Обновления AltTabio", "AltTabio 更新"),
    ("Hide details", "Скрыть подробности", "隐藏详细信息"),
    ("AltTabio will restart when the update is ready.", "AltTabio перезапустится, когда обновление будет готово.", "更新准备就绪后，AltTabio 将重新启动。"),
    ("Automatic updates are on. AltTabio will restart when you’re away.", "Автообновление включено. AltTabio перезапустится, когда вы не будете пользоваться компьютером.", "已开启自动更新。AltTabio 将在电脑空闲时重新启动。"),
    ("Restart AltTabio when you’re ready to finish the update.", "Перезапустите AltTabio, когда будете готовы завершить обновление.", "准备好完成更新时，请重新启动 AltTabio。"),
    ("Checking for updates…", "Проверка обновлений…", "正在检查更新…"),
    ("Looking for a newer version of AltTabio.", "Поиск новой версии AltTabio.", "正在查找 AltTabio 的新版本。"),
    ("Installed version {version}", "Установлена версия {version}", "已安装版本 {version}"),
    ("You’re up to date", "Установлена последняя версия", "已是最新版本"),
    ("AltTabio {version} is the latest version.", "AltTabio {version} — последняя версия.", "AltTabio {version} 是最新版本。"),
    ("Checked just now", "Только что проверено", "刚刚检查过"),
    ("Checked {minutes} min ago", "Проверено {minutes} мин. назад", "{minutes} 分钟前检查"),
    ("Check again", "Проверить снова", "再次检查"),
    ("AltTabio {version} is available", "Доступна AltTabio {version}", "AltTabio {version} 已可用"),
    ("You have version {version}. Installing this update will restart AltTabio.", "У вас версия {version}. При установке обновления AltTabio перезапустится.", "当前版本为 {version}。安装此更新将重新启动 AltTabio。"),
    ("Your settings will be kept.", "Ваши настройки сохранятся.", "您的设置将被保留。"),
    ("Install and restart", "Установить и перезапустить", "安装并重启"),
    ("Later", "Позже", "稍后"),
    ("Downloading update…", "Загрузка обновления…", "正在下载更新…"),
    ("You can hide this window. The update will continue.", "Это окно можно скрыть. Обновление продолжится.", "您可以隐藏此窗口，更新将继续。"),
    ("{received} MB of {total} MB  ({percent}%)", "{received} МБ из {total} МБ  ({percent}%)", "{received} MB / {total} MB  ({percent}%)"),
    ("Hide", "Скрыть", "隐藏"),
    ("Verifying update…", "Проверка обновления…", "正在验证更新…"),
    ("Checking the download before installing it.", "Проверка загруженных файлов перед установкой.", "正在安装前验证下载的文件。"),
    ("Preparing update…", "Подготовка обновления…", "正在准备更新…"),
    ("Getting ready to restart AltTabio.", "Подготовка к перезапуску AltTabio.", "正在准备重新启动 AltTabio。"),
    ("Update ready to install", "Обновление готово к установке", "更新已准备就绪"),
    ("AltTabio {version} has been downloaded and verified.", "AltTabio {version} загружена и проверена.", "AltTabio {version} 已下载并验证。"),
    ("If you choose Later, AltTabio will restart when you’re away.", "Если выбрать «Позже», AltTabio перезапустится, когда вы не будете пользоваться компьютером.", "如果选择“稍后”，AltTabio 将在电脑空闲时重新启动。"),
    ("Restart AltTabio to finish installing it. Your settings will be kept.", "Перезапустите AltTabio для завершения установки. Ваши настройки сохранятся.", "重新启动 AltTabio 以完成安装。您的设置将被保留。"),
    ("Restart now", "Перезапустить", "立即重启"),
    ("Restarting AltTabio…", "Перезапуск AltTabio…", "正在重新启动 AltTabio…"),
    ("The update is ready. AltTabio will reopen shortly.", "Обновление готово. AltTabio скоро запустится снова.", "更新已准备就绪。AltTabio 即将重新打开。"),
    ("Couldn’t check for updates", "Не удалось проверить обновления", "无法检查更新"),
    ("Couldn’t download update", "Не удалось загрузить обновление", "无法下载更新"),
    ("Couldn’t verify the update", "Не удалось проверить обновление", "无法验证更新"),
    ("Couldn’t prepare the update", "Не удалось подготовить обновление", "无法准备更新"),
    ("Couldn’t restart AltTabio", "Не удалось перезапустить AltTabio", "无法重新启动 AltTabio"),
    ("The update check didn’t finish. Try again in a moment.", "Проверка обновлений не завершена. Повторите попытку чуть позже.", "更新检查未完成。请稍后重试。"),
    ("The download didn’t finish. You can try again.", "Загрузка не завершена. Повторите попытку.", "下载未完成。您可以重试。"),
    ("The download didn’t pass the security checks. The update wasn’t installed.", "Загруженные файлы не прошли проверку безопасности. Обновление не установлено.", "下载的文件未通过安全检查。更新未安装。"),
    ("There was a problem reading or saving the update files. Check disk space and folder permissions, then try again.", "Не удалось прочитать или сохранить файлы обновления. Проверьте свободное место и права доступа к папке, затем повторите попытку.", "读取或保存更新文件时出现问题。请检查磁盘空间和文件夹权限，然后重试。"),
    ("AltTabio couldn’t prepare the restart. You can try again.", "AltTabio не удалось подготовить перезапуск. Повторите попытку.", "AltTabio 无法准备重启。您可以重试。"),
    ("You’re still on version {version}.", "У вас по-прежнему версия {version}.", "您仍在使用版本 {version}。"),
    ("Try again", "Повторить", "重试"),
    ("Retry and restart", "Повторить и перезапустить", "重试并重启"),
    ("View releases", "Открыть выпуски", "查看发布版本"),
    ("Retry restart", "Повторить перезапуск", "重试重启"),
    ("Can’t install this update", "Не удалось установить обновление", "无法安装此更新"),
    ("AltTabio {version} is available, but this folder allows other apps to replace AltTabio.", "Доступна AltTabio {version}, но эта папка позволяет другим приложениям заменять AltTabio.", "AltTabio {version} 已可用，但此文件夹允许其他应用替换 AltTabio。"),
    ("AltTabio {version} is available, but the installation folder could not be checked.", "Доступна AltTabio {version}, но не удалось проверить папку установки.", "AltTabio {version} 已可用，但无法检查安装文件夹。"),
    ("Install the release in a folder only administrators can change.", "Установите выпуск в папку, которую могут изменять только администраторы.", "请将发布版本安装到仅管理员可以修改的文件夹中。"),
    ("You’re using a local build", "Вы используете локальную сборку", "您正在使用本地构建版本"),
    ("This copy doesn’t update itself from published releases.", "Эта копия не обновляется из опубликованных выпусков.", "此版本不会从已发布的版本自动更新。"),
    ("Install a published release to use automatic updates.", "Для автообновления установите опубликованный выпуск.", "请安装正式发布版本以使用自动更新。"),
    ("AltTabio could not complete this action.", "AltTabio не удалось выполнить это действие.", "AltTabio 无法完成此操作。"),
    ("Could not read settings from {path}: {error}", "Не удалось прочитать настройки из {path}: {error}", "无法从 {path} 读取设置：{error}"),
    ("Could not save settings to {path}: {error}", "Не удалось сохранить настройки в {path}: {error}", "无法将设置保存到 {path}：{error}"),
    ("Could not open settings: {error}", "Не удалось открыть настройки: {error}", "无法打开设置：{error}"),
    ("Could not select the Settings page: {error}", "Не удалось выбрать страницу настроек: {error}", "无法选择设置页面：{error}"),
    ("Autostart status could not be read. {error}", "Не удалось прочитать состояние автозапуска. {error}", "无法读取自动启动状态。{error}"),
    ("Could not update the tray icon. {error}", "Не удалось обновить значок в трее. {error}", "无法更新托盘图标。{error}"),
    ("Could not update the overlay theme. {error}", "Не удалось обновить тему переключателя. {error}", "无法更新切换器主题。{error}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn placeholders(text: &str) -> BTreeSet<&str> {
        text.split('{')
            .skip(1)
            .filter_map(|part| part.split_once('}').map(|(key, _)| key))
            .collect()
    }

    #[test]
    fn every_translation_is_complete_unique_and_preserves_placeholders() {
        let mut sources = BTreeSet::new();
        for &(en, ru, zh) in MESSAGES {
            assert!(sources.insert(en), "duplicate source: {en}");
            for translated in [ru, zh] {
                assert!(!translated.trim().is_empty(), "missing translation: {en}");
                assert_eq!(
                    placeholders(en),
                    placeholders(translated),
                    "placeholders for {en}"
                );
            }
        }
    }
}
