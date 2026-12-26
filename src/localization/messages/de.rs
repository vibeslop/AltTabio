//! German UI translations.
pub(super) const ENTRIES: &[(&str, &str)] = &[
    (
        "Autostart was not enabled because non-elevated processes can replace {path}. Move AltTabio to an administrator-writable-only folder first.",
        "Autostart wurde nicht aktiviert, da Prozesse ohne Administratorrechte {path} ersetzen können. Verschieben Sie AltTabio zuerst in einen nur für Administratoren beschreibbaren Ordner.",
    ),
    (
        "The installation path contains a reparse point: {path}. Use a protected folder without links or mounted folders.",
        "Der Installationspfad enthält einen Analysepunkt: {path}. Verwenden Sie einen geschützten Ordner ohne Links oder eingebundene Ordner.",
    ),
    (
        "The new input-hook settings could not be activated. {error}",
        "Die neuen Eingabe-Hook-Einstellungen konnten nicht aktiviert werden. {error}",
    ),
    (
        "The previous input hooks could not be restored. {error}",
        "Die vorherigen Eingabe-Hooks konnten nicht wiederhergestellt werden. {error}",
    ),
    (
        "Settings rollback also failed: {error}",
        "Die Wiederherstellung der Einstellungen ist ebenfalls fehlgeschlagen: {error}",
    ),
    (
        "Autostart rollback also failed: {error}",
        "Die Wiederherstellung des Autostarts ist ebenfalls fehlgeschlagen: {error}",
    ),
    (
        concat!("AltTabio\nVersion ", env!("CARGO_PKG_VERSION")),
        concat!("AltTabio\nVersion ", env!("CARGO_PKG_VERSION")),
    ),
    ("Technical details", "Technische Details"),
    (
        "Could not watch window events: {error}\n\nLive window-list updates and Remote Desktop passthrough tracking are disabled until AltTabio is restarted.",
        "Fensterereignisse konnten nicht überwacht werden: {error}\n\nLive-Aktualisierungen der Fensterliste und die Überwachung der Remotedesktop-Durchleitung bleiben bis zum Neustart von AltTabio deaktiviert.",
    ),
    (
        "Could not start reliable live window-list updates: {error}\n\nThe window event watcher has been disabled.",
        "Zuverlässige Live-Aktualisierungen der Fensterliste konnten nicht gestartet werden: {error}\n\nDie Fensterereignis-Überwachung wurde deaktiviert.",
    ),
    ("No matching windows", "Keine passenden Fenster"),
    ("Settings", "Einstellungen"),
    ("AltTabio Settings", "AltTabio-Einstellungen"),
    ("General", "Allgemein"),
    ("Switching", "Wechseln"),
    ("Appearance", "Darstellung"),
    ("Display", "Anzeige"),
    ("Experimental", "Experimentell"),
    ("About", "Über"),
    (
        "Startup, language, and updates.",
        "Start, Sprache und Updates.",
    ),
    (
        "Choose how you move between windows.",
        "Wählen Sie, wie Sie zwischen Fenstern wechseln.",
    ),
    (
        "The look of your switcher.",
        "Das Aussehen Ihres Umschalters.",
    ),
    (
        "Windows across your monitors.",
        "Fenster auf Ihren Monitoren.",
    ),
    (
        "These features may not work reliably.",
        "Diese Funktionen arbeiten möglicherweise unzuverlässig.",
    ),
    ("Language", "Sprache"),
    ("System", "System"),
    ("Auto", "System"),
    ("Light", "Hell"),
    ("Dark", "Dunkel"),
    ("Theme", "Design"),
    ("App icon", "App-Symbol"),
    ("Azure", "Azur"),
    ("Copper", "Kupfer"),
    ("Ember", "Glut"),
    ("Indigo", "Indigo"),
    ("Orchid", "Orchidee"),
    ("Rosewood", "Palisander"),
    ("Vermilion", "Zinnober"),
    ("Violet", "Violett"),
    ("Keyboard", "Tastatur"),
    ("Mouse", "Maus"),
    ("Window list", "Fensterliste"),
    ("Preview", "Vorschau"),
    ("Start at sign-in", "Bei Anmeldung starten"),
    ("Replace Alt+Tab", "Alt+Tab ersetzen"),
    ("Replace Win+Tab", "Win+Tab ersetzen"),
    ("Type to search", "Zum Suchen tippen"),
    (
        "Switch when Alt is released",
        "Beim Loslassen von Alt wechseln",
    ),
    ("Select on hover", "Beim Zeigen auswählen"),
    ("Automatic updates", "Automatische Updates"),
    ("Text and icon size", "Text- und Symbolgröße"),
    ("Compact list", "Kompakte Liste"),
    ("Large icons", "Große Symbole"),
    ("Number shortcuts", "Zifferntasten"),
    ("App names under titles", "App-Namen unter Titeln"),
    ("Visible borders", "Sichtbare Rahmen"),
    ("Live window preview", "Live-Fenstervorschau"),
    (
        "Preview in desktop position",
        "Vorschau an Desktop-Position",
    ),
    (
        "Only show windows on the current monitor",
        "Nur Fenster auf dem aktuellen Monitor",
    ),
    (
        "Right-button + scroll switching",
        "Rechte Maustaste + Mausrad",
    ),
    (
        "Check for and install updates automatically.",
        "Updates automatisch suchen und installieren.",
    ),
    (
        "Find a window by typing while the switcher is open.",
        "Tippen Sie im geöffneten Umschalter zum Suchen.",
    ),
    (
        "Select a window when the pointer moves over it.",
        "Fenster beim Daraufzeigen mit dem Zeiger auswählen.",
    ),
    (
        "Show the window where it sits on the desktop.",
        "Fenster an seiner Position auf dem Desktop zeigen.",
    ),
    (
        "Hold RMB and scroll up or down to switch windows.",
        "Rechte Maustaste halten und zum Wechseln scrollen.",
    ),
    (
        "In some applications, the switcher may open slowly or fail to open. May also interfere with context menus or mouse gestures.",
        "In manchen Programmen öffnet sich der Umschalter langsam oder gar nicht. Kontextmenüs und Mausgesten können beeinträchtigt werden.",
    ),
    (
        "Open-source window switcher for Windows.",
        "Open-Source-Fensterumschalter für Windows.",
    ),
    ("Version {version}", "Version {version}"),
    ("MIT License", "MIT-Lizenz"),
    ("Save changes", "Speichern"),
    ("Cancel", "Abbrechen"),
    ("Close", "Schließen"),
    ("Open Switcher", "Umschalter öffnen"),
    ("About AltTabio", "Über AltTabio"),
    ("Check for Updates...", "Nach Updates suchen..."),
    ("Update status...", "Update-Status..."),
    ("Exit", "Beenden"),
    ("Close\tF4", "Schließen\tF4"),
    ("Minimize\tF5", "Minimieren\tF5"),
    ("Maximize\tF6", "Maximieren\tF6"),
    ("Restore\tF7", "Wiederherstellen\tF7"),
    ("Terminate\tF8", "Prozess beenden\tF8"),
    ("Run\tF9", "Ausführen\tF9"),
    ("AltTabio updates", "AltTabio-Updates"),
    ("Hide details", "Details ausblenden"),
    (
        "AltTabio will restart when the update is ready.",
        "AltTabio wird neu gestartet, sobald das Update bereit ist.",
    ),
    (
        "Automatic updates are on. AltTabio will restart when you’re away.",
        "Automatische Updates sind aktiv. AltTabio startet neu, wenn Sie abwesend sind.",
    ),
    (
        "Restart AltTabio when you’re ready to finish the update.",
        "Starten Sie AltTabio neu, um das Update abzuschließen.",
    ),
    ("Checking for updates…", "Suche nach Updates…"),
    (
        "Looking for a newer version of AltTabio.",
        "Es wird nach einer neueren Version von AltTabio gesucht.",
    ),
    (
        "Installed version {version}",
        "Installierte Version {version}",
    ),
    ("You’re up to date", "AltTabio ist aktuell"),
    (
        "AltTabio {version} is the latest version.",
        "AltTabio {version} ist die neueste Version.",
    ),
    ("Checked just now", "Gerade eben geprüft"),
    ("Checked {minutes} min ago", "Vor {minutes} Min. geprüft"),
    ("Check again", "Erneut prüfen"),
    (
        "AltTabio {version} is available",
        "AltTabio {version} ist verfügbar",
    ),
    (
        "You have version {version}. Installing this update will restart AltTabio.",
        "Sie nutzen Version {version}. Durch die Installation wird AltTabio neu gestartet.",
    ),
    (
        "Your settings will be kept.",
        "Ihre Einstellungen bleiben erhalten.",
    ),
    ("Install and restart", "Installieren und neu starten"),
    ("Later", "Später"),
    ("Downloading update…", "Update wird heruntergeladen…"),
    (
        "You can hide this window. The update will continue.",
        "Sie können dieses Fenster ausblenden. Das Update läuft weiter.",
    ),
    (
        "{received} MB of {total} MB  ({percent}%)",
        "{received} MB von {total} MB  ({percent}%)",
    ),
    ("Hide", "Ausblenden"),
    ("Verifying update…", "Update wird überprüft…"),
    (
        "Checking the download before installing it.",
        "Der Download wird vor der Installation geprüft.",
    ),
    ("Preparing update…", "Update wird vorbereitet…"),
    (
        "Getting ready to restart AltTabio.",
        "Neustart von AltTabio wird vorbereitet.",
    ),
    ("Update ready to install", "Update bereit zur Installation"),
    (
        "AltTabio {version} has been downloaded and verified.",
        "AltTabio {version} wurde heruntergeladen und geprüft.",
    ),
    (
        "If you choose Later, AltTabio will restart when you’re away.",
        "Wenn Sie „Später“ wählen, startet AltTabio neu, wenn Sie abwesend sind.",
    ),
    (
        "Restart AltTabio to finish installing it. Your settings will be kept.",
        "Starten Sie AltTabio neu, um die Installation abzuschließen. Ihre Einstellungen bleiben erhalten.",
    ),
    ("Restart now", "Jetzt neu starten"),
    ("Restarting AltTabio…", "AltTabio wird neu gestartet…"),
    (
        "The update is ready. AltTabio will reopen shortly.",
        "Das Update ist bereit. AltTabio öffnet sich gleich wieder.",
    ),
    (
        "Couldn’t check for updates",
        "Updates konnten nicht geprüft werden",
    ),
    (
        "Couldn’t download update",
        "Update konnte nicht heruntergeladen werden",
    ),
    (
        "Couldn’t verify the update",
        "Update konnte nicht überprüft werden",
    ),
    (
        "Couldn’t prepare the update",
        "Update konnte nicht vorbereitet werden",
    ),
    (
        "Couldn’t restart AltTabio",
        "AltTabio konnte nicht neu gestartet werden",
    ),
    (
        "The update check didn’t finish. Try again in a moment.",
        "Die Update-Prüfung wurde nicht abgeschlossen. Versuchen Sie es gleich erneut.",
    ),
    (
        "The download didn’t finish. You can try again.",
        "Der Download wurde nicht abgeschlossen. Versuchen Sie es erneut.",
    ),
    (
        "The download didn’t pass the security checks. The update wasn’t installed.",
        "Der Download hat die Sicherheitsprüfung nicht bestanden. Das Update wurde nicht installiert.",
    ),
    (
        "There was a problem reading or saving the update files. Check disk space and folder permissions, then try again.",
        "Fehler beim Lesen oder Speichern der Update-Dateien. Prüfen Sie Speicherplatz und Ordnerberechtigungen und versuchen Sie es erneut.",
    ),
    (
        "AltTabio couldn’t prepare the restart. You can try again.",
        "AltTabio konnte den Neustart nicht vorbereiten. Versuchen Sie es erneut.",
    ),
    (
        "You’re still on version {version}.",
        "Sie verwenden weiterhin Version {version}.",
    ),
    ("Try again", "Erneut versuchen"),
    ("Retry and restart", "Wiederholen und neu starten"),
    ("View releases", "Releases anzeigen"),
    ("Retry restart", "Neustart wiederholen"),
    (
        "Can’t install this update",
        "Update kann nicht installiert werden",
    ),
    (
        "AltTabio {version} is available, but this folder allows other apps to replace AltTabio.",
        "AltTabio {version} ist verfügbar, aber andere Apps können AltTabio in diesem Ordner ersetzen.",
    ),
    (
        "AltTabio {version} is available, but the installation folder could not be checked.",
        "AltTabio {version} ist verfügbar, aber der Installationsordner konnte nicht geprüft werden.",
    ),
    (
        "Install the release in a folder only administrators can change.",
        "Installieren Sie das Release in einem Ordner, den nur Administratoren ändern können.",
    ),
    (
        "You’re using a local build",
        "Sie verwenden einen lokalen Build",
    ),
    (
        "This copy doesn’t update itself from published releases.",
        "Diese Kopie aktualisiert sich nicht über veröffentlichte Releases.",
    ),
    (
        "Install a published release to use automatic updates.",
        "Installieren Sie ein veröffentlichtes Release für automatische Updates.",
    ),
    (
        "AltTabio could not complete this action.",
        "AltTabio konnte diese Aktion nicht ausführen.",
    ),
    (
        "Could not read settings from {path}: {error}",
        "Einstellungen konnten nicht aus {path} gelesen werden: {error}",
    ),
    (
        "Could not save settings to {path}: {error}",
        "Einstellungen konnten nicht in {path} gespeichert werden: {error}",
    ),
    (
        "Could not open settings: {error}",
        "Einstellungen konnten nicht geöffnet werden: {error}",
    ),
    (
        "Could not select the Settings page: {error}",
        "Einstellungsseite konnte nicht ausgewählt werden: {error}",
    ),
    (
        "Autostart status could not be read. {error}",
        "Autostart-Status konnte nicht gelesen werden. {error}",
    ),
    (
        "Could not update the tray icon. {error}",
        "Infobereichssymbol konnte nicht aktualisiert werden. {error}",
    ),
    (
        "Could not update the overlay theme. {error}",
        "Design des Umschalters konnte nicht aktualisiert werden. {error}",
    ),
];
