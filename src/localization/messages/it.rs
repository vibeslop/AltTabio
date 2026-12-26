//! Italian UI translations.
pub(super) const ENTRIES: &[(&str, &str)] = &[
    (
        "Autostart was not enabled because non-elevated processes can replace {path}. Move AltTabio to an administrator-writable-only folder first.",
        "L’avvio automatico non è stato attivato perché processi senza privilegi di amministratore possono sostituire {path}. Sposta prima AltTabio in una cartella modificabile solo dagli amministratori.",
    ),
    (
        "The installation path contains a reparse point: {path}. Use a protected folder without links or mounted folders.",
        "Il percorso di installazione contiene un reparse point: {path}. Usa una cartella protetta senza collegamenti o cartelle montate.",
    ),
    (
        "The new input-hook settings could not be activated. {error}",
        "Impossibile attivare le nuove impostazioni degli hook di input. {error}",
    ),
    (
        "The previous input hooks could not be restored. {error}",
        "Impossibile ripristinare gli hook di input precedenti. {error}",
    ),
    (
        "Settings rollback also failed: {error}",
        "Anche il ripristino delle impostazioni non è riuscito: {error}",
    ),
    (
        "Autostart rollback also failed: {error}",
        "Anche il ripristino dell’avvio automatico non è riuscito: {error}",
    ),
    (
        concat!("AltTabio\nVersion ", env!("CARGO_PKG_VERSION")),
        concat!("AltTabio\nVersione ", env!("CARGO_PKG_VERSION")),
    ),
    ("Technical details", "Dettagli tecnici"),
    (
        "Could not watch window events: {error}\n\nLive window-list updates and Remote Desktop passthrough tracking are disabled until AltTabio is restarted.",
        "Impossibile monitorare gli eventi finestra: {error}\n\nGli aggiornamenti in tempo reale dell’elenco finestre e il rilevamento dell’inoltro per Desktop remoto sono disattivati fino al riavvio di AltTabio.",
    ),
    (
        "Could not start reliable live window-list updates: {error}\n\nThe window event watcher has been disabled.",
        "Impossibile avviare aggiornamenti affidabili in tempo reale dell’elenco finestre: {error}\n\nIl monitoraggio degli eventi finestra è stato disattivato.",
    ),
    ("No matching windows", "Nessuna finestra corrispondente"),
    ("Settings", "Impostazioni"),
    ("AltTabio Settings", "Impostazioni di AltTabio"),
    ("General", "Generali"),
    ("Switching", "Passaggio"),
    ("Appearance", "Aspetto"),
    ("Display", "Schermo"),
    ("Experimental", "Sperimentali"),
    ("About", "Informazioni"),
    (
        "Startup, language, and updates.",
        "Avvio, lingua e aggiornamenti.",
    ),
    (
        "Choose how you move between windows.",
        "Scegli come passare da una finestra all’altra.",
    ),
    (
        "The look of your switcher.",
        "L’aspetto del selettore finestre.",
    ),
    (
        "Windows across your monitors.",
        "Finestre sui tuoi monitor.",
    ),
    (
        "These features may not work reliably.",
        "Queste funzioni potrebbero essere instabili.",
    ),
    ("Language", "Lingua"),
    ("System", "Sistema"),
    ("Auto", "Sistema"),
    ("Light", "Chiaro"),
    ("Dark", "Scuro"),
    ("Theme", "Tema"),
    ("App icon", "Icona dell’app"),
    ("Azure", "Azzurro"),
    ("Copper", "Rame"),
    ("Ember", "Brace"),
    ("Indigo", "Indaco"),
    ("Orchid", "Orchidea"),
    ("Rosewood", "Palissandro"),
    ("Vermilion", "Vermiglio"),
    ("Violet", "Viola"),
    ("Keyboard", "Tastiera"),
    ("Mouse", "Mouse"),
    ("Window list", "Elenco finestre"),
    ("Preview", "Anteprima"),
    ("Start at sign-in", "Avvia all’accesso"),
    ("Replace Alt+Tab", "Sostituisci Alt+Tab"),
    ("Replace Win+Tab", "Sostituisci Win+Tab"),
    ("Type to search", "Digita per cercare"),
    ("Switch when Alt is released", "Passa al rilascio di Alt"),
    ("Select on hover", "Seleziona al passaggio"),
    ("Automatic updates", "Aggiornamenti automatici"),
    ("Text and icon size", "Dimensione testo e icone"),
    ("Compact list", "Elenco compatto"),
    ("Large icons", "Icone grandi"),
    ("Number shortcuts", "Scorciatoie numeriche"),
    ("App names under titles", "Nome dell’app sotto il titolo"),
    ("Visible borders", "Bordi visibili"),
    ("Live window preview", "Anteprima finestra in tempo reale"),
    (
        "Preview in desktop position",
        "Anteprima nella posizione sul desktop",
    ),
    (
        "Only show windows on the current monitor",
        "Solo finestre sul monitor corrente",
    ),
    (
        "Right-button + scroll switching",
        "Tasto destro + rotellina per cambiare",
    ),
    (
        "Check for and install updates automatically.",
        "Cerca e installa gli aggiornamenti automaticamente.",
    ),
    (
        "Find a window by typing while the switcher is open.",
        "Digita con il selettore aperto per cercare.",
    ),
    (
        "Select a window when the pointer moves over it.",
        "Seleziona una finestra al passaggio del puntatore.",
    ),
    (
        "Show the window where it sits on the desktop.",
        "Mostra la finestra nella sua posizione sul desktop.",
    ),
    (
        "Hold RMB and scroll up or down to switch windows.",
        "Tieni premuto il tasto destro e scorri per cambiare.",
    ),
    (
        "In some applications, the switcher may open slowly or fail to open. May also interfere with context menus or mouse gestures.",
        "In alcune app il selettore può aprirsi lentamente o non aprirsi. Può anche interferire con menu contestuali o gesti del mouse.",
    ),
    (
        "Open-source window switcher for Windows.",
        "Selettore finestre open source per Windows.",
    ),
    ("Version {version}", "Versione {version}"),
    ("MIT License", "Licenza MIT"),
    ("Save changes", "Salva"),
    ("Cancel", "Annulla"),
    ("Close", "Chiudi"),
    ("Open Switcher", "Apri selettore"),
    ("About AltTabio", "Informazioni su AltTabio"),
    ("Check for Updates...", "Verifica aggiornamenti..."),
    ("Update status...", "Stato aggiornamento..."),
    ("Exit", "Esci"),
    ("Close\tF4", "Chiudi\tF4"),
    ("Minimize\tF5", "Riduci a icona\tF5"),
    ("Maximize\tF6", "Ingrandisci\tF6"),
    ("Restore\tF7", "Ripristina\tF7"),
    ("Terminate\tF8", "Termina processo\tF8"),
    ("Run\tF9", "Esegui\tF9"),
    ("AltTabio updates", "Aggiornamenti di AltTabio"),
    ("Hide details", "Nascondi dettagli"),
    (
        "AltTabio will restart when the update is ready.",
        "AltTabio si riavvierà quando l’aggiornamento sarà pronto.",
    ),
    (
        "Automatic updates are on. AltTabio will restart when you’re away.",
        "Gli aggiornamenti automatici sono attivi. AltTabio si riavvierà quando non usi il PC.",
    ),
    (
        "Restart AltTabio when you’re ready to finish the update.",
        "Riavvia AltTabio quando vuoi completare l’aggiornamento.",
    ),
    ("Checking for updates…", "Ricerca aggiornamenti…"),
    (
        "Looking for a newer version of AltTabio.",
        "Ricerca di una versione più recente di AltTabio.",
    ),
    (
        "Installed version {version}",
        "Versione installata {version}",
    ),
    ("You’re up to date", "AltTabio è aggiornato"),
    (
        "AltTabio {version} is the latest version.",
        "AltTabio {version} è la versione più recente.",
    ),
    ("Checked just now", "Verificato ora"),
    ("Checked {minutes} min ago", "Verificato {minutes} min fa"),
    ("Check again", "Verifica di nuovo"),
    (
        "AltTabio {version} is available",
        "AltTabio {version} è disponibile",
    ),
    (
        "You have version {version}. Installing this update will restart AltTabio.",
        "Hai la versione {version}. L’installazione riavvierà AltTabio.",
    ),
    (
        "Your settings will be kept.",
        "Le tue impostazioni saranno mantenute.",
    ),
    ("Install and restart", "Installa e riavvia"),
    ("Later", "Più tardi"),
    ("Downloading update…", "Download dell’aggiornamento…"),
    (
        "You can hide this window. The update will continue.",
        "Puoi nascondere questa finestra. L’aggiornamento continuerà.",
    ),
    (
        "{received} MB of {total} MB  ({percent}%)",
        "{received} MB di {total} MB  ({percent}%)",
    ),
    ("Hide", "Nascondi"),
    ("Verifying update…", "Verifica dell’aggiornamento…"),
    (
        "Checking the download before installing it.",
        "Verifica del file scaricato prima dell’installazione.",
    ),
    ("Preparing update…", "Preparazione dell’aggiornamento…"),
    (
        "Getting ready to restart AltTabio.",
        "Preparazione del riavvio di AltTabio.",
    ),
    (
        "Update ready to install",
        "Aggiornamento pronto da installare",
    ),
    (
        "AltTabio {version} has been downloaded and verified.",
        "AltTabio {version} è stato scaricato e verificato.",
    ),
    (
        "If you choose Later, AltTabio will restart when you’re away.",
        "Se scegli «Più tardi», AltTabio si riavvierà quando non usi il PC.",
    ),
    (
        "Restart AltTabio to finish installing it. Your settings will be kept.",
        "Riavvia AltTabio per completare l’installazione. Le tue impostazioni saranno mantenute.",
    ),
    ("Restart now", "Riavvia ora"),
    ("Restarting AltTabio…", "Riavvio di AltTabio…"),
    (
        "The update is ready. AltTabio will reopen shortly.",
        "L’aggiornamento è pronto. AltTabio si riaprirà a breve.",
    ),
    (
        "Couldn’t check for updates",
        "Impossibile cercare aggiornamenti",
    ),
    (
        "Couldn’t download update",
        "Impossibile scaricare l’aggiornamento",
    ),
    (
        "Couldn’t verify the update",
        "Impossibile verificare l’aggiornamento",
    ),
    (
        "Couldn’t prepare the update",
        "Impossibile preparare l’aggiornamento",
    ),
    (
        "Couldn’t restart AltTabio",
        "Impossibile riavviare AltTabio",
    ),
    (
        "The update check didn’t finish. Try again in a moment.",
        "La verifica non è stata completata. Riprova tra poco.",
    ),
    (
        "The download didn’t finish. You can try again.",
        "Il download non è stato completato. Puoi riprovare.",
    ),
    (
        "The download didn’t pass the security checks. The update wasn’t installed.",
        "Il download non ha superato i controlli di sicurezza. L’aggiornamento non è stato installato.",
    ),
    (
        "There was a problem reading or saving the update files. Check disk space and folder permissions, then try again.",
        "Problema durante la lettura o il salvataggio dei file di aggiornamento. Verifica spazio su disco e permessi della cartella, poi riprova.",
    ),
    (
        "AltTabio couldn’t prepare the restart. You can try again.",
        "AltTabio non è riuscito a preparare il riavvio. Puoi riprovare.",
    ),
    (
        "You’re still on version {version}.",
        "Stai ancora usando la versione {version}.",
    ),
    ("Try again", "Riprova"),
    ("Retry and restart", "Riprova e riavvia"),
    ("View releases", "Mostra versioni"),
    ("Retry restart", "Riprova il riavvio"),
    (
        "Can’t install this update",
        "Impossibile installare l’aggiornamento",
    ),
    (
        "AltTabio {version} is available, but this folder allows other apps to replace AltTabio.",
        "AltTabio {version} è disponibile, ma questa cartella consente ad altre app di sostituire AltTabio.",
    ),
    (
        "AltTabio {version} is available, but the installation folder could not be checked.",
        "AltTabio {version} è disponibile, ma non è stato possibile verificare la cartella di installazione.",
    ),
    (
        "Install the release in a folder only administrators can change.",
        "Installa la versione in una cartella modificabile solo dagli amministratori.",
    ),
    ("You’re using a local build", "Stai usando una build locale"),
    (
        "This copy doesn’t update itself from published releases.",
        "Questa copia non si aggiorna automaticamente dalle versioni pubblicate.",
    ),
    (
        "Install a published release to use automatic updates.",
        "Installa una versione pubblicata per usare gli aggiornamenti automatici.",
    ),
    (
        "AltTabio could not complete this action.",
        "AltTabio non ha potuto completare questa azione.",
    ),
    (
        "Could not read settings from {path}: {error}",
        "Impossibile leggere le impostazioni da {path}: {error}",
    ),
    (
        "Could not save settings to {path}: {error}",
        "Impossibile salvare le impostazioni in {path}: {error}",
    ),
    (
        "Could not open settings: {error}",
        "Impossibile aprire le impostazioni: {error}",
    ),
    (
        "Could not select the Settings page: {error}",
        "Impossibile selezionare la pagina delle impostazioni: {error}",
    ),
    (
        "Autostart status could not be read. {error}",
        "Impossibile leggere lo stato dell’avvio automatico. {error}",
    ),
    (
        "Could not update the tray icon. {error}",
        "Impossibile aggiornare l’icona nell’area di notifica. {error}",
    ),
    (
        "Could not update the overlay theme. {error}",
        "Impossibile aggiornare il tema del selettore. {error}",
    ),
];
