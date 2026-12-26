//! French UI translations.
pub(super) const ENTRIES: &[(&str, &str)] = &[
    (
        "Autostart was not enabled because non-elevated processes can replace {path}. Move AltTabio to an administrator-writable-only folder first.",
        "Le démarrage automatique n’a pas été activé car des processus sans privilèges d’administrateur peuvent remplacer {path}. Déplacez d’abord AltTabio dans un dossier modifiable uniquement par les administrateurs.",
    ),
    (
        "The installation path contains a reparse point: {path}. Use a protected folder without links or mounted folders.",
        "Le chemin d’installation contient un point d’analyse\u{00A0}: {path}. Utilisez un dossier protégé sans liens ni dossiers montés.",
    ),
    (
        "The new input-hook settings could not be activated. {error}",
        "Impossible d’activer les nouveaux paramètres de hooks d’entrée. {error}",
    ),
    (
        "The previous input hooks could not be restored. {error}",
        "Impossible de restaurer les hooks d’entrée précédents. {error}",
    ),
    (
        "Settings rollback also failed: {error}",
        "La restauration des paramètres a également échoué\u{00A0}: {error}",
    ),
    (
        "Autostart rollback also failed: {error}",
        "La restauration du démarrage automatique a également échoué\u{00A0}: {error}",
    ),
    (
        concat!("AltTabio\nVersion ", env!("CARGO_PKG_VERSION")),
        concat!("AltTabio\nVersion ", env!("CARGO_PKG_VERSION")),
    ),
    ("Technical details", "Détails techniques"),
    (
        "Could not watch window events: {error}\n\nLive window-list updates and Remote Desktop passthrough tracking are disabled until AltTabio is restarted.",
        "Impossible de surveiller les événements de fenêtre\u{00A0}: {error}\n\nLa mise à jour en direct de la liste des fenêtres et le suivi du transfert d’entrée Bureau à distance restent désactivés jusqu’au redémarrage d’AltTabio.",
    ),
    (
        "Could not start reliable live window-list updates: {error}\n\nThe window event watcher has been disabled.",
        "Impossible de démarrer les mises à jour fiables en direct de la liste des fenêtres\u{00A0}: {error}\n\nLa surveillance des événements de fenêtre a été désactivée.",
    ),
    ("No matching windows", "Aucune fenêtre correspondante"),
    ("Settings", "Paramètres"),
    ("AltTabio Settings", "Paramètres d’AltTabio"),
    ("General", "Général"),
    ("Switching", "Basculement"),
    ("Appearance", "Apparence"),
    ("Display", "Affichage"),
    ("Experimental", "Expérimental"),
    ("About", "À propos"),
    (
        "Startup, language, and updates.",
        "Démarrage, langue et mises à jour.",
    ),
    (
        "Choose how you move between windows.",
        "Choisissez comment changer de fenêtre.",
    ),
    (
        "The look of your switcher.",
        "L’apparence de votre sélecteur.",
    ),
    ("Windows across your monitors.", "Fenêtres sur vos écrans."),
    (
        "These features may not work reliably.",
        "Ces fonctions peuvent manquer de fiabilité.",
    ),
    ("Language", "Langue"),
    ("System", "Système"),
    ("Auto", "Système"),
    ("Light", "Clair"),
    ("Dark", "Sombre"),
    ("Theme", "Thème"),
    ("App icon", "Icône de l’app"),
    ("Azure", "Azur"),
    ("Copper", "Cuivre"),
    ("Ember", "Braise"),
    ("Indigo", "Indigo"),
    ("Orchid", "Orchidée"),
    ("Rosewood", "Palissandre"),
    ("Vermilion", "Vermillon"),
    ("Violet", "Violet"),
    ("Keyboard", "Clavier"),
    ("Mouse", "Souris"),
    ("Window list", "Liste des fenêtres"),
    ("Preview", "Aperçu"),
    ("Start at sign-in", "Démarrer à la connexion"),
    ("Replace Alt+Tab", "Remplacer Alt+Tab"),
    ("Replace Win+Tab", "Remplacer Win+Tab"),
    ("Type to search", "Taper pour rechercher"),
    (
        "Switch when Alt is released",
        "Basculer au relâchement d’Alt",
    ),
    ("Select on hover", "Sélectionner au survol"),
    ("Automatic updates", "Mises à jour automatiques"),
    ("Text and icon size", "Taille du texte et des icônes"),
    ("Compact list", "Liste compacte"),
    ("Large icons", "Grandes icônes"),
    ("Number shortcuts", "Raccourcis numériques"),
    ("App names under titles", "Nom de l’app sous le titre"),
    ("Visible borders", "Bordures visibles"),
    ("Live window preview", "Aperçu de fenêtre en direct"),
    (
        "Preview in desktop position",
        "Aperçu à la position sur le bureau",
    ),
    (
        "Only show windows on the current monitor",
        "Fenêtres de l’écran actuel uniquement",
    ),
    (
        "Right-button + scroll switching",
        "Clic droit + molette pour basculer",
    ),
    (
        "Check for and install updates automatically.",
        "Rechercher et installer les mises à jour automatiquement.",
    ),
    (
        "Find a window by typing while the switcher is open.",
        "Taper lorsque le sélecteur est ouvert pour rechercher.",
    ),
    (
        "Select a window when the pointer moves over it.",
        "Sélectionner une fenêtre au passage du pointeur.",
    ),
    (
        "Show the window where it sits on the desktop.",
        "Afficher la fenêtre à sa place sur le bureau.",
    ),
    (
        "Hold RMB and scroll up or down to switch windows.",
        "Maintenir le bouton droit et faire défiler pour basculer.",
    ),
    (
        "In some applications, the switcher may open slowly or fail to open. May also interfere with context menus or mouse gestures.",
        "Dans certaines applications, le sélecteur peut s’ouvrir lentement ou ne pas s’ouvrir. Peut aussi gêner les menus contextuels ou les gestes de souris.",
    ),
    (
        "Open-source window switcher for Windows.",
        "Sélecteur de fenêtres open source pour Windows.",
    ),
    ("Version {version}", "Version {version}"),
    ("MIT License", "Licence MIT"),
    ("Save changes", "Enregistrer"),
    ("Cancel", "Annuler"),
    ("Close", "Fermer"),
    ("Open Switcher", "Ouvrir le sélecteur"),
    ("About AltTabio", "À propos d’AltTabio"),
    ("Check for Updates...", "Rechercher des mises à jour..."),
    ("Update status...", "État de la mise à jour..."),
    ("Exit", "Quitter"),
    ("Close\tF4", "Fermer\tF4"),
    ("Minimize\tF5", "Réduire\tF5"),
    ("Maximize\tF6", "Agrandir\tF6"),
    ("Restore\tF7", "Restaurer\tF7"),
    ("Terminate\tF8", "Terminer le processus\tF8"),
    ("Run\tF9", "Exécuter\tF9"),
    ("AltTabio updates", "Mises à jour d’AltTabio"),
    ("Hide details", "Masquer les détails"),
    (
        "AltTabio will restart when the update is ready.",
        "AltTabio redémarrera lorsque la mise à jour sera prête.",
    ),
    (
        "Automatic updates are on. AltTabio will restart when you’re away.",
        "Les mises à jour automatiques sont activées. AltTabio redémarrera pendant votre absence.",
    ),
    (
        "Restart AltTabio when you’re ready to finish the update.",
        "Redémarrez AltTabio dès que vous souhaitez terminer la mise à jour.",
    ),
    ("Checking for updates…", "Recherche de mises à jour…"),
    (
        "Looking for a newer version of AltTabio.",
        "Recherche d’une version plus récente d’AltTabio.",
    ),
    ("Installed version {version}", "Version installée {version}"),
    ("You’re up to date", "AltTabio est à jour"),
    (
        "AltTabio {version} is the latest version.",
        "AltTabio {version} est la dernière version.",
    ),
    ("Checked just now", "Vérifié à l’instant"),
    ("Checked {minutes} min ago", "Vérifié il y a {minutes} min"),
    ("Check again", "Vérifier à nouveau"),
    (
        "AltTabio {version} is available",
        "AltTabio {version} est disponible",
    ),
    (
        "You have version {version}. Installing this update will restart AltTabio.",
        "Vous avez la version {version}. L’installation redémarrera AltTabio.",
    ),
    (
        "Your settings will be kept.",
        "Vos paramètres seront conservés.",
    ),
    ("Install and restart", "Installer et redémarrer"),
    ("Later", "Plus tard"),
    ("Downloading update…", "Téléchargement de la mise à jour…"),
    (
        "You can hide this window. The update will continue.",
        "Vous pouvez masquer cette fenêtre. La mise à jour continuera.",
    ),
    (
        "{received} MB of {total} MB  ({percent}%)",
        "{received} Mo sur {total} Mo  ({percent}\u{00A0}%)",
    ),
    ("Hide", "Masquer"),
    ("Verifying update…", "Vérification de la mise à jour…"),
    (
        "Checking the download before installing it.",
        "Vérification du téléchargement avant l’installation.",
    ),
    ("Preparing update…", "Préparation de la mise à jour…"),
    (
        "Getting ready to restart AltTabio.",
        "Préparation du redémarrage d’AltTabio.",
    ),
    ("Update ready to install", "Mise à jour prête à installer"),
    (
        "AltTabio {version} has been downloaded and verified.",
        "AltTabio {version} a été téléchargé et vérifié.",
    ),
    (
        "If you choose Later, AltTabio will restart when you’re away.",
        "Si vous choisissez «\u{00A0}Plus tard\u{00A0}», AltTabio redémarrera pendant votre absence.",
    ),
    (
        "Restart AltTabio to finish installing it. Your settings will be kept.",
        "Redémarrez AltTabio pour terminer l’installation. Vos paramètres seront conservés.",
    ),
    ("Restart now", "Redémarrer maintenant"),
    ("Restarting AltTabio…", "Redémarrage d’AltTabio…"),
    (
        "The update is ready. AltTabio will reopen shortly.",
        "La mise à jour est prête. AltTabio va se rouvrir dans un instant.",
    ),
    (
        "Couldn’t check for updates",
        "Impossible de rechercher les mises à jour",
    ),
    (
        "Couldn’t download update",
        "Impossible de télécharger la mise à jour",
    ),
    (
        "Couldn’t verify the update",
        "Impossible de vérifier la mise à jour",
    ),
    (
        "Couldn’t prepare the update",
        "Impossible de préparer la mise à jour",
    ),
    (
        "Couldn’t restart AltTabio",
        "Impossible de redémarrer AltTabio",
    ),
    (
        "The update check didn’t finish. Try again in a moment.",
        "La vérification n’a pas abouti. Réessayez dans un instant.",
    ),
    (
        "The download didn’t finish. You can try again.",
        "Le téléchargement n’a pas abouti. Vous pouvez réessayer.",
    ),
    (
        "The download didn’t pass the security checks. The update wasn’t installed.",
        "Le téléchargement n’a pas passé les contrôles de sécurité. La mise à jour n’a pas été installée.",
    ),
    (
        "There was a problem reading or saving the update files. Check disk space and folder permissions, then try again.",
        "Impossible de lire ou d’enregistrer les fichiers de mise à jour. Vérifiez l’espace disque et les autorisations du dossier, puis réessayez.",
    ),
    (
        "AltTabio couldn’t prepare the restart. You can try again.",
        "AltTabio n’a pas pu préparer le redémarrage. Vous pouvez réessayer.",
    ),
    (
        "You’re still on version {version}.",
        "Vous utilisez toujours la version {version}.",
    ),
    ("Try again", "Réessayer"),
    ("Retry and restart", "Réessayer et redémarrer"),
    ("View releases", "Voir les versions"),
    ("Retry restart", "Réessayer le redémarrage"),
    (
        "Can’t install this update",
        "Impossible d’installer cette mise à jour",
    ),
    (
        "AltTabio {version} is available, but this folder allows other apps to replace AltTabio.",
        "AltTabio {version} est disponible, mais ce dossier permet à d’autres applications de remplacer AltTabio.",
    ),
    (
        "AltTabio {version} is available, but the installation folder could not be checked.",
        "AltTabio {version} est disponible, mais le dossier d’installation n’a pas pu être vérifié.",
    ),
    (
        "Install the release in a folder only administrators can change.",
        "Installez la version dans un dossier modifiable uniquement par les administrateurs.",
    ),
    (
        "You’re using a local build",
        "Vous utilisez une compilation locale",
    ),
    (
        "This copy doesn’t update itself from published releases.",
        "Cette copie ne se met pas à jour depuis les versions publiées.",
    ),
    (
        "Install a published release to use automatic updates.",
        "Installez une version publiée pour utiliser les mises à jour automatiques.",
    ),
    (
        "AltTabio could not complete this action.",
        "AltTabio n’a pas pu effectuer cette action.",
    ),
    (
        "Could not read settings from {path}: {error}",
        "Impossible de lire les paramètres depuis {path}\u{00A0}: {error}",
    ),
    (
        "Could not save settings to {path}: {error}",
        "Impossible d’enregistrer les paramètres dans {path}\u{00A0}: {error}",
    ),
    (
        "Could not open settings: {error}",
        "Impossible d’ouvrir les paramètres\u{00A0}: {error}",
    ),
    (
        "Could not select the Settings page: {error}",
        "Impossible de sélectionner la page des paramètres\u{00A0}: {error}",
    ),
    (
        "Autostart status could not be read. {error}",
        "Impossible de lire l’état du démarrage automatique. {error}",
    ),
    (
        "Could not update the tray icon. {error}",
        "Impossible de mettre à jour l’icône de la zone de notification. {error}",
    ),
    (
        "Could not update the overlay theme. {error}",
        "Impossible de mettre à jour le thème du sélecteur. {error}",
    ),
];
