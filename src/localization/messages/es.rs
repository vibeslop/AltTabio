//! Spanish UI translations.
pub(super) const ENTRIES: &[(&str, &str)] = &[
    (
        "Autostart was not enabled because non-elevated processes can replace {path}. Move AltTabio to an administrator-writable-only folder first.",
        "No se habilitó el inicio automático porque los procesos sin privilegios de administrador pueden reemplazar {path}. Mueva AltTabio primero a una carpeta modificable solo por administradores.",
    ),
    (
        "The installation path contains a reparse point: {path}. Use a protected folder without links or mounted folders.",
        "La ruta de instalación contiene un punto de repetición de análisis: {path}. Use una carpeta protegida sin vínculos ni carpetas montadas.",
    ),
    (
        "The new input-hook settings could not be activated. {error}",
        "No se pudo activar la nueva configuración de ganchos de entrada. {error}",
    ),
    (
        "The previous input hooks could not be restored. {error}",
        "No se pudieron restaurar los ganchos de entrada anteriores. {error}",
    ),
    (
        "Settings rollback also failed: {error}",
        "También falló la reversión de la configuración: {error}",
    ),
    (
        "Autostart rollback also failed: {error}",
        "También falló la reversión del inicio automático: {error}",
    ),
    (
        concat!("AltTabio\nVersion ", env!("CARGO_PKG_VERSION")),
        concat!("AltTabio\nVersión ", env!("CARGO_PKG_VERSION")),
    ),
    ("Technical details", "Detalles técnicos"),
    (
        "Could not watch window events: {error}\n\nLive window-list updates and Remote Desktop passthrough tracking are disabled until AltTabio is restarted.",
        "No se pudieron supervisar los eventos de ventana: {error}\n\nLas actualizaciones en tiempo real de la lista de ventanas y el seguimiento del paso de entrada de Escritorio remoto permanecerán desactivados hasta reiniciar AltTabio.",
    ),
    (
        "Could not start reliable live window-list updates: {error}\n\nThe window event watcher has been disabled.",
        "No se pudieron iniciar actualizaciones fiables en tiempo real de la lista de ventanas: {error}\n\nSe desactivó el supervisor de eventos de ventana.",
    ),
    ("No matching windows", "No hay ventanas coincidentes"),
    ("Settings", "Configuración"),
    ("AltTabio Settings", "Configuración de AltTabio"),
    ("General", "General"),
    ("Switching", "Cambio"),
    ("Appearance", "Apariencia"),
    ("Display", "Pantalla"),
    ("Experimental", "Experimental"),
    ("About", "Acerca de"),
    (
        "Startup, language, and updates.",
        "Inicio, idioma y actualizaciones.",
    ),
    (
        "Choose how you move between windows.",
        "Elija cómo cambiar entre ventanas.",
    ),
    (
        "The look of your switcher.",
        "El aspecto del selector de ventanas.",
    ),
    (
        "Windows across your monitors.",
        "Ventanas en sus monitores.",
    ),
    (
        "These features may not work reliably.",
        "Estas funciones pueden no ser fiables.",
    ),
    ("Language", "Idioma"),
    ("System", "Sistema"),
    ("Auto", "Sistema"),
    ("Light", "Claro"),
    ("Dark", "Oscuro"),
    ("Theme", "Tema"),
    ("App icon", "Icono de la app"),
    ("Azure", "Azur"),
    ("Copper", "Cobre"),
    ("Ember", "Brasa"),
    ("Indigo", "Índigo"),
    ("Orchid", "Orquídea"),
    ("Rosewood", "Palisandro"),
    ("Vermilion", "Bermellón"),
    ("Violet", "Violeta"),
    ("Keyboard", "Teclado"),
    ("Mouse", "Ratón"),
    ("Window list", "Lista de ventanas"),
    ("Preview", "Vista previa"),
    ("Start at sign-in", "Abrir al iniciar sesión"),
    ("Replace Alt+Tab", "Reemplazar Alt+Tab"),
    ("Replace Win+Tab", "Reemplazar Win+Tab"),
    ("Type to search", "Escribir para buscar"),
    ("Switch when Alt is released", "Cambiar al soltar Alt"),
    ("Select on hover", "Seleccionar al pasar el cursor"),
    ("Automatic updates", "Actualizaciones automáticas"),
    ("Text and icon size", "Tamaño de texto e iconos"),
    ("Compact list", "Lista compacta"),
    ("Large icons", "Iconos grandes"),
    ("Number shortcuts", "Atajos numéricos"),
    ("App names under titles", "Nombre de la app bajo el título"),
    ("Visible borders", "Bordes visibles"),
    ("Live window preview", "Vista previa en directo"),
    (
        "Preview in desktop position",
        "Vista previa en posición de escritorio",
    ),
    (
        "Only show windows on the current monitor",
        "Solo ventanas del monitor actual",
    ),
    (
        "Right-button + scroll switching",
        "Cambiar con botón derecho + rueda",
    ),
    (
        "Check for and install updates automatically.",
        "Buscar e instalar actualizaciones automáticamente.",
    ),
    (
        "Find a window by typing while the switcher is open.",
        "Escribir con el selector abierto para buscar.",
    ),
    (
        "Select a window when the pointer moves over it.",
        "Seleccionar una ventana al pasar el cursor.",
    ),
    (
        "Show the window where it sits on the desktop.",
        "Mostrar la ventana en su lugar del escritorio.",
    ),
    (
        "Hold RMB and scroll up or down to switch windows.",
        "Mantener el botón derecho y girar la rueda para cambiar.",
    ),
    (
        "In some applications, the switcher may open slowly or fail to open. May also interfere with context menus or mouse gestures.",
        "En algunas aplicaciones el selector puede abrirse lentamente o no abrirse. También puede interferir con menús contextuales o gestos del ratón.",
    ),
    (
        "Open-source window switcher for Windows.",
        "Selector de ventanas de código abierto para Windows.",
    ),
    ("Version {version}", "Versión {version}"),
    ("MIT License", "Licencia MIT"),
    ("Save changes", "Guardar"),
    ("Cancel", "Cancelar"),
    ("Close", "Cerrar"),
    ("Open Switcher", "Abrir selector"),
    ("About AltTabio", "Acerca de AltTabio"),
    ("Check for Updates...", "Buscar actualizaciones..."),
    ("Update status...", "Estado de actualización..."),
    ("Exit", "Salir"),
    ("Close\tF4", "Cerrar\tF4"),
    ("Minimize\tF5", "Minimizar\tF5"),
    ("Maximize\tF6", "Maximizar\tF6"),
    ("Restore\tF7", "Restaurar\tF7"),
    ("Terminate\tF8", "Finalizar proceso\tF8"),
    ("Run\tF9", "Ejecutar\tF9"),
    ("AltTabio updates", "Actualizaciones de AltTabio"),
    ("Hide details", "Ocultar detalles"),
    (
        "AltTabio will restart when the update is ready.",
        "AltTabio se reiniciará cuando la actualización esté lista.",
    ),
    (
        "Automatic updates are on. AltTabio will restart when you’re away.",
        "Las actualizaciones automáticas están activadas. AltTabio se reiniciará cuando esté ausente.",
    ),
    (
        "Restart AltTabio when you’re ready to finish the update.",
        "Reinicie AltTabio cuando quiera completar la actualización.",
    ),
    ("Checking for updates…", "Buscando actualizaciones…"),
    (
        "Looking for a newer version of AltTabio.",
        "Buscando una versión más reciente de AltTabio.",
    ),
    ("Installed version {version}", "Versión instalada {version}"),
    ("You’re up to date", "Todo está actualizado"),
    (
        "AltTabio {version} is the latest version.",
        "AltTabio {version} es la última versión.",
    ),
    ("Checked just now", "Comprobado ahora mismo"),
    ("Checked {minutes} min ago", "Comprobado hace {minutes} min"),
    ("Check again", "Comprobar de nuevo"),
    (
        "AltTabio {version} is available",
        "AltTabio {version} está disponible",
    ),
    (
        "You have version {version}. Installing this update will restart AltTabio.",
        "Tiene la versión {version}. Instalar esta actualización reiniciará AltTabio.",
    ),
    (
        "Your settings will be kept.",
        "Se conservará su configuración.",
    ),
    ("Install and restart", "Instalar y reiniciar"),
    ("Later", "Más tarde"),
    ("Downloading update…", "Descargando actualización…"),
    (
        "You can hide this window. The update will continue.",
        "Puede ocultar esta ventana. La actualización continuará.",
    ),
    (
        "{received} MB of {total} MB  ({percent}%)",
        "{received} MB de {total} MB  ({percent}%)",
    ),
    ("Hide", "Ocultar"),
    ("Verifying update…", "Verificando actualización…"),
    (
        "Checking the download before installing it.",
        "Verificando la descarga antes de instalarla.",
    ),
    ("Preparing update…", "Preparando actualización…"),
    (
        "Getting ready to restart AltTabio.",
        "Preparando el reinicio de AltTabio.",
    ),
    (
        "Update ready to install",
        "Actualización lista para instalar",
    ),
    (
        "AltTabio {version} has been downloaded and verified.",
        "AltTabio {version} se ha descargado y verificado.",
    ),
    (
        "If you choose Later, AltTabio will restart when you’re away.",
        "Si elige «Más tarde», AltTabio se reiniciará cuando esté ausente.",
    ),
    (
        "Restart AltTabio to finish installing it. Your settings will be kept.",
        "Reinicie AltTabio para terminar la instalación. Se conservará su configuración.",
    ),
    ("Restart now", "Reiniciar ahora"),
    ("Restarting AltTabio…", "Reiniciando AltTabio…"),
    (
        "The update is ready. AltTabio will reopen shortly.",
        "La actualización está lista. AltTabio se volverá a abrir enseguida.",
    ),
    (
        "Couldn’t check for updates",
        "No se pudieron buscar actualizaciones",
    ),
    (
        "Couldn’t download update",
        "No se pudo descargar la actualización",
    ),
    (
        "Couldn’t verify the update",
        "No se pudo verificar la actualización",
    ),
    (
        "Couldn’t prepare the update",
        "No se pudo preparar la actualización",
    ),
    ("Couldn’t restart AltTabio", "No se pudo reiniciar AltTabio"),
    (
        "The update check didn’t finish. Try again in a moment.",
        "La comprobación no finalizó. Inténtelo de nuevo en un momento.",
    ),
    (
        "The download didn’t finish. You can try again.",
        "La descarga no finalizó. Puede intentarlo de nuevo.",
    ),
    (
        "The download didn’t pass the security checks. The update wasn’t installed.",
        "La descarga no superó las comprobaciones de seguridad. No se instaló la actualización.",
    ),
    (
        "There was a problem reading or saving the update files. Check disk space and folder permissions, then try again.",
        "Hubo un problema al leer o guardar los archivos de actualización. Compruebe el espacio en disco y los permisos de la carpeta e inténtelo de nuevo.",
    ),
    (
        "AltTabio couldn’t prepare the restart. You can try again.",
        "AltTabio no pudo preparar el reinicio. Puede intentarlo de nuevo.",
    ),
    (
        "You’re still on version {version}.",
        "Sigue en la versión {version}.",
    ),
    ("Try again", "Reintentar"),
    ("Retry and restart", "Reintentar y reiniciar"),
    ("View releases", "Ver versiones"),
    ("Retry restart", "Reintentar reinicio"),
    (
        "Can’t install this update",
        "No se puede instalar esta actualización",
    ),
    (
        "AltTabio {version} is available, but this folder allows other apps to replace AltTabio.",
        "AltTabio {version} está disponible, pero esta carpeta permite que otras apps reemplacen AltTabio.",
    ),
    (
        "AltTabio {version} is available, but the installation folder could not be checked.",
        "AltTabio {version} está disponible, pero no se pudo comprobar la carpeta de instalación.",
    ),
    (
        "Install the release in a folder only administrators can change.",
        "Instale la versión en una carpeta que solo los administradores puedan modificar.",
    ),
    (
        "You’re using a local build",
        "Está usando una compilación local",
    ),
    (
        "This copy doesn’t update itself from published releases.",
        "Esta copia no se actualiza automáticamente desde las versiones publicadas.",
    ),
    (
        "Install a published release to use automatic updates.",
        "Instale una versión publicada para usar las actualizaciones automáticas.",
    ),
    (
        "AltTabio could not complete this action.",
        "AltTabio no pudo completar esta acción.",
    ),
    (
        "Could not read settings from {path}: {error}",
        "No se pudo leer la configuración de {path}: {error}",
    ),
    (
        "Could not save settings to {path}: {error}",
        "No se pudo guardar la configuración en {path}: {error}",
    ),
    (
        "Could not open settings: {error}",
        "No se pudo abrir la configuración: {error}",
    ),
    (
        "Could not select the Settings page: {error}",
        "No se pudo seleccionar la página de configuración: {error}",
    ),
    (
        "Autostart status could not be read. {error}",
        "No se pudo leer el estado del inicio automático. {error}",
    ),
    (
        "Could not update the tray icon. {error}",
        "No se pudo actualizar el icono de la bandeja. {error}",
    ),
    (
        "Could not update the overlay theme. {error}",
        "No se pudo actualizar el tema del selector. {error}",
    ),
];
