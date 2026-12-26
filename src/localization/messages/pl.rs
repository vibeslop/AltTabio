//! Polish UI translations.
pub(super) const ENTRIES: &[(&str, &str)] = &[
    (
        "Autostart was not enabled because non-elevated processes can replace {path}. Move AltTabio to an administrator-writable-only folder first.",
        "Nie włączono autostartu, ponieważ procesy bez uprawnień administratora mogą zastąpić {path}. Najpierw przenieś AltTabio do folderu zapisywalnego tylko dla administratorów.",
    ),
    (
        "The installation path contains a reparse point: {path}. Use a protected folder without links or mounted folders.",
        "Ścieżka instalacji zawiera punkt ponownej analizy: {path}. Użyj chronionego folderu bez łączy ani zamontowanych folderów.",
    ),
    (
        "The new input-hook settings could not be activated. {error}",
        "Nie udało się zastosować nowych ustawień przechwytywania wejścia. {error}",
    ),
    (
        "The previous input hooks could not be restored. {error}",
        "Nie udało się przywrócić poprzednich ustawień przechwytywania wejścia. {error}",
    ),
    (
        "Settings rollback also failed: {error}",
        "Przywracanie ustawień również nie powiodło się: {error}",
    ),
    (
        "Autostart rollback also failed: {error}",
        "Przywracanie autostartu również nie powiodło się: {error}",
    ),
    (
        concat!("AltTabio\nVersion ", env!("CARGO_PKG_VERSION")),
        concat!("AltTabio\nWersja ", env!("CARGO_PKG_VERSION")),
    ),
    ("Technical details", "Szczegóły techniczne"),
    (
        "Could not watch window events: {error}\n\nLive window-list updates and Remote Desktop passthrough tracking are disabled until AltTabio is restarted.",
        "Nie można monitorować zdarzeń okien: {error}\n\nAktualizacje listy okien na żywo i śledzenie przekazywania wejścia do Pulpitu zdalnego są wyłączone do ponownego uruchomienia AltTabio.",
    ),
    (
        "Could not start reliable live window-list updates: {error}\n\nThe window event watcher has been disabled.",
        "Nie udało się uruchomić niezawodnych aktualizacji listy okien na żywo: {error}\n\nMonitorowanie zdarzeń okien zostało wyłączone.",
    ),
    ("No matching windows", "Brak pasujących okien"),
    ("Settings", "Ustawienia"),
    ("AltTabio Settings", "Ustawienia AltTabio"),
    ("General", "Ogólne"),
    ("Switching", "Przełączanie"),
    ("Appearance", "Wygląd"),
    ("Display", "Ekran"),
    ("Experimental", "Eksperymentalne"),
    ("About", "O programie"),
    (
        "Startup, language, and updates.",
        "Uruchamianie, język i aktualizacje.",
    ),
    (
        "Choose how you move between windows.",
        "Wybierz sposób przełączania między oknami.",
    ),
    ("The look of your switcher.", "Wygląd przełącznika okien."),
    (
        "Windows across your monitors.",
        "Okna na Twoich monitorach.",
    ),
    (
        "These features may not work reliably.",
        "Te funkcje mogą działać niestabilnie.",
    ),
    ("Language", "Język"),
    ("System", "Systemowy"),
    ("Auto", "Systemowy"),
    ("Light", "Jasny"),
    ("Dark", "Ciemny"),
    ("Theme", "Motyw"),
    ("App icon", "Ikona aplikacji"),
    ("Azure", "Lazur"),
    ("Copper", "Miedź"),
    ("Ember", "Żar"),
    ("Indigo", "Indygo"),
    ("Orchid", "Orchidea"),
    ("Rosewood", "Palisander"),
    ("Vermilion", "Cynober"),
    ("Violet", "Fiolet"),
    ("Keyboard", "Klawiatura"),
    ("Mouse", "Mysz"),
    ("Window list", "Lista okien"),
    ("Preview", "Podgląd"),
    ("Start at sign-in", "Uruchamiaj przy logowaniu"),
    ("Replace Alt+Tab", "Zastąp Alt+Tab"),
    ("Replace Win+Tab", "Zastąp Win+Tab"),
    ("Type to search", "Wpisz, aby wyszukać"),
    ("Switch when Alt is released", "Przełącz po puszczeniu Alt"),
    ("Select on hover", "Zaznacz po najechaniu"),
    ("Automatic updates", "Automatyczne aktualizacje"),
    ("Text and icon size", "Rozmiar tekstu i ikon"),
    ("Compact list", "Zwarta lista"),
    ("Large icons", "Duże ikony"),
    ("Number shortcuts", "Skróty cyfrowe"),
    ("App names under titles", "Nazwy aplikacji pod tytułami"),
    ("Visible borders", "Widoczne obramowanie"),
    ("Live window preview", "Podgląd okna na żywo"),
    (
        "Preview in desktop position",
        "Podgląd w pozycji na pulpicie",
    ),
    (
        "Only show windows on the current monitor",
        "Tylko okna na bieżącym monitorze",
    ),
    (
        "Right-button + scroll switching",
        "Przełączanie PPM + kółko",
    ),
    (
        "Check for and install updates automatically.",
        "Automatycznie sprawdzaj i instaluj aktualizacje.",
    ),
    (
        "Find a window by typing while the switcher is open.",
        "Wpisz tekst w przełączniku, aby znaleźć okno.",
    ),
    (
        "Select a window when the pointer moves over it.",
        "Zaznacz okno po najechaniu kursorem.",
    ),
    (
        "Show the window where it sits on the desktop.",
        "Pokaż okno w jego miejscu na pulpicie.",
    ),
    (
        "Hold RMB and scroll up or down to switch windows.",
        "Przytrzymaj PPM i przewijaj, aby zmienić okno.",
    ),
    (
        "In some applications, the switcher may open slowly or fail to open. May also interfere with context menus or mouse gestures.",
        "W niektórych aplikacjach przełącznik może otwierać się wolno lub nie otwierać wcale. Może też zakłócać menu kontekstowe i gesty myszy.",
    ),
    (
        "Open-source window switcher for Windows.",
        "Przełącznik okien open source dla systemu Windows.",
    ),
    ("Version {version}", "Wersja {version}"),
    ("MIT License", "Licencja MIT"),
    ("Save changes", "Zapisz"),
    ("Cancel", "Anuluj"),
    ("Close", "Zamknij"),
    ("Open Switcher", "Otwórz przełącznik"),
    ("About AltTabio", "O AltTabio"),
    ("Check for Updates...", "Sprawdź aktualizacje..."),
    ("Update status...", "Stan aktualizacji..."),
    ("Exit", "Zakończ"),
    ("Close\tF4", "Zamknij\tF4"),
    ("Minimize\tF5", "Minimalizuj\tF5"),
    ("Maximize\tF6", "Maksymalizuj\tF6"),
    ("Restore\tF7", "Przywróć\tF7"),
    ("Terminate\tF8", "Zakończ proces\tF8"),
    ("Run\tF9", "Uruchom\tF9"),
    ("AltTabio updates", "Aktualizacje AltTabio"),
    ("Hide details", "Ukryj szczegóły"),
    (
        "AltTabio will restart when the update is ready.",
        "AltTabio uruchomi się ponownie, gdy aktualizacja będzie gotowa.",
    ),
    (
        "Automatic updates are on. AltTabio will restart when you’re away.",
        "Automatyczne aktualizacje są włączone. AltTabio uruchomi się ponownie podczas Twojej nieobecności.",
    ),
    (
        "Restart AltTabio when you’re ready to finish the update.",
        "Uruchom ponownie AltTabio, aby zakończyć aktualizację.",
    ),
    ("Checking for updates…", "Sprawdzanie aktualizacji…"),
    (
        "Looking for a newer version of AltTabio.",
        "Wyszukiwanie nowszej wersji AltTabio.",
    ),
    (
        "Installed version {version}",
        "Zainstalowana wersja {version}",
    ),
    ("You’re up to date", "Masz najnowszą wersję"),
    (
        "AltTabio {version} is the latest version.",
        "AltTabio {version} to najnowsza wersja.",
    ),
    ("Checked just now", "Sprawdzono przed chwilą"),
    ("Checked {minutes} min ago", "Sprawdzono {minutes} min temu"),
    ("Check again", "Sprawdź ponownie"),
    (
        "AltTabio {version} is available",
        "Dostępna jest wersja AltTabio {version}",
    ),
    (
        "You have version {version}. Installing this update will restart AltTabio.",
        "Masz wersję {version}. Instalacja uruchomi ponownie AltTabio.",
    ),
    (
        "Your settings will be kept.",
        "Twoje ustawienia zostaną zachowane.",
    ),
    ("Install and restart", "Zainstaluj i uruchom ponownie"),
    ("Later", "Później"),
    ("Downloading update…", "Pobieranie aktualizacji…"),
    (
        "You can hide this window. The update will continue.",
        "Możesz ukryć to okno. Aktualizacja będzie kontynuowana.",
    ),
    (
        "{received} MB of {total} MB  ({percent}%)",
        "{received} MB z {total} MB  ({percent}%)",
    ),
    ("Hide", "Ukryj"),
    ("Verifying update…", "Weryfikowanie aktualizacji…"),
    (
        "Checking the download before installing it.",
        "Sprawdzanie pobranych plików przed instalacją.",
    ),
    ("Preparing update…", "Przygotowywanie aktualizacji…"),
    (
        "Getting ready to restart AltTabio.",
        "Przygotowywanie ponownego uruchomienia AltTabio.",
    ),
    (
        "Update ready to install",
        "Aktualizacja gotowa do instalacji",
    ),
    (
        "AltTabio {version} has been downloaded and verified.",
        "Wersja AltTabio {version} została pobrana i zweryfikowana.",
    ),
    (
        "If you choose Later, AltTabio will restart when you’re away.",
        "Jeśli wybierzesz „Później”, AltTabio uruchomi się ponownie podczas Twojej nieobecności.",
    ),
    (
        "Restart AltTabio to finish installing it. Your settings will be kept.",
        "Uruchom ponownie AltTabio, aby zakończyć instalację. Twoje ustawienia zostaną zachowane.",
    ),
    ("Restart now", "Uruchom ponownie teraz"),
    ("Restarting AltTabio…", "Ponowne uruchamianie AltTabio…"),
    (
        "The update is ready. AltTabio will reopen shortly.",
        "Aktualizacja jest gotowa. AltTabio otworzy się wkrótce ponownie.",
    ),
    (
        "Couldn’t check for updates",
        "Nie udało się sprawdzić aktualizacji",
    ),
    (
        "Couldn’t download update",
        "Nie udało się pobrać aktualizacji",
    ),
    (
        "Couldn’t verify the update",
        "Nie udało się zweryfikować aktualizacji",
    ),
    (
        "Couldn’t prepare the update",
        "Nie udało się przygotować aktualizacji",
    ),
    (
        "Couldn’t restart AltTabio",
        "Nie udało się ponownie uruchomić AltTabio",
    ),
    (
        "The update check didn’t finish. Try again in a moment.",
        "Sprawdzanie aktualizacji nie zakończyło się. Spróbuj ponownie za chwilę.",
    ),
    (
        "The download didn’t finish. You can try again.",
        "Pobieranie nie zakończyło się. Możesz spróbować ponownie.",
    ),
    (
        "The download didn’t pass the security checks. The update wasn’t installed.",
        "Pobrane pliki nie przeszły kontroli bezpieczeństwa. Aktualizacja nie została zainstalowana.",
    ),
    (
        "There was a problem reading or saving the update files. Check disk space and folder permissions, then try again.",
        "Wystąpił problem z odczytem lub zapisem plików aktualizacji. Sprawdź miejsce na dysku oraz uprawnienia folderu i spróbuj ponownie.",
    ),
    (
        "AltTabio couldn’t prepare the restart. You can try again.",
        "Program AltTabio nie mógł przygotować ponownego uruchomienia. Możesz spróbować ponownie.",
    ),
    (
        "You’re still on version {version}.",
        "Nadal używasz wersji {version}.",
    ),
    ("Try again", "Spróbuj ponownie"),
    ("Retry and restart", "Ponów i uruchom ponownie"),
    ("View releases", "Zobacz wydania"),
    ("Retry restart", "Ponów restart"),
    (
        "Can’t install this update",
        "Nie można zainstalować aktualizacji",
    ),
    (
        "AltTabio {version} is available, but this folder allows other apps to replace AltTabio.",
        "Wersja AltTabio {version} jest dostępna, ale ten folder pozwala innym aplikacjom zastąpić AltTabio.",
    ),
    (
        "AltTabio {version} is available, but the installation folder could not be checked.",
        "Wersja AltTabio {version} jest dostępna, ale nie można sprawdzić folderu instalacji.",
    ),
    (
        "Install the release in a folder only administrators can change.",
        "Zainstaluj wydanie w folderze, który mogą zmieniać tylko administratorzy.",
    ),
    ("You’re using a local build", "Używasz lokalnej kompilacji"),
    (
        "This copy doesn’t update itself from published releases.",
        "Ta kopia nie aktualizuje się z opublikowanych wydań.",
    ),
    (
        "Install a published release to use automatic updates.",
        "Zainstaluj opublikowane wydanie, aby korzystać z automatycznych aktualizacji.",
    ),
    (
        "AltTabio could not complete this action.",
        "Program AltTabio nie mógł wykonać tej operacji.",
    ),
    (
        "Could not read settings from {path}: {error}",
        "Nie można odczytać ustawień z {path}: {error}",
    ),
    (
        "Could not save settings to {path}: {error}",
        "Nie można zapisać ustawień w {path}: {error}",
    ),
    (
        "Could not open settings: {error}",
        "Nie można otworzyć ustawień: {error}",
    ),
    (
        "Could not select the Settings page: {error}",
        "Nie można wybrać strony ustawień: {error}",
    ),
    (
        "Autostart status could not be read. {error}",
        "Nie można odczytać stanu autostartu. {error}",
    ),
    (
        "Could not update the tray icon. {error}",
        "Nie można zaktualizować ikony w zasobniku. {error}",
    ),
    (
        "Could not update the overlay theme. {error}",
        "Nie można zaktualizować motywu przełącznika. {error}",
    ),
];
