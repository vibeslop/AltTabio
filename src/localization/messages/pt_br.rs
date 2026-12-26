//! Brazilian Portuguese UI translations.
pub(super) const ENTRIES: &[(&str, &str)] = &[
    (
        "Autostart was not enabled because non-elevated processes can replace {path}. Move AltTabio to an administrator-writable-only folder first.",
        "A inicialização automática não foi ativada porque processos sem privilégios de administrador podem substituir {path}. Mova o AltTabio primeiro para uma pasta gravável apenas por administradores.",
    ),
    (
        "The installation path contains a reparse point: {path}. Use a protected folder without links or mounted folders.",
        "O caminho de instalação contém um ponto de nova análise: {path}. Use uma pasta protegida sem links ou pastas montadas.",
    ),
    (
        "The new input-hook settings could not be activated. {error}",
        "Não foi possível ativar as novas configurações dos hooks de entrada. {error}",
    ),
    (
        "The previous input hooks could not be restored. {error}",
        "Não foi possível restaurar os hooks de entrada anteriores. {error}",
    ),
    (
        "Settings rollback also failed: {error}",
        "A reversão das configurações também falhou: {error}",
    ),
    (
        "Autostart rollback also failed: {error}",
        "A reversão da inicialização automática também falhou: {error}",
    ),
    (
        concat!("AltTabio\nVersion ", env!("CARGO_PKG_VERSION")),
        concat!("AltTabio\nVersão ", env!("CARGO_PKG_VERSION")),
    ),
    ("Technical details", "Detalhes técnicos"),
    (
        "Could not watch window events: {error}\n\nLive window-list updates and Remote Desktop passthrough tracking are disabled until AltTabio is restarted.",
        "Não foi possível monitorar eventos de janela: {error}\n\nAs atualizações em tempo real da lista de janelas e o rastreamento da passagem de entrada da Área de Trabalho Remota ficarão desativados até reiniciar o AltTabio.",
    ),
    (
        "Could not start reliable live window-list updates: {error}\n\nThe window event watcher has been disabled.",
        "Não foi possível iniciar atualizações confiáveis em tempo real da lista de janelas: {error}\n\nO monitor de eventos de janela foi desativado.",
    ),
    ("No matching windows", "Nenhuma janela correspondente"),
    ("Settings", "Configurações"),
    ("AltTabio Settings", "Configurações do AltTabio"),
    ("General", "Geral"),
    ("Switching", "Alternância"),
    ("Appearance", "Aparência"),
    ("Display", "Tela"),
    ("Experimental", "Experimental"),
    ("About", "Sobre"),
    (
        "Startup, language, and updates.",
        "Inicialização, idioma e atualizações.",
    ),
    (
        "Choose how you move between windows.",
        "Escolha como alternar entre janelas.",
    ),
    (
        "The look of your switcher.",
        "A aparência do alternador de janelas.",
    ),
    (
        "Windows across your monitors.",
        "Janelas em seus monitores.",
    ),
    (
        "These features may not work reliably.",
        "Estes recursos podem ser instáveis.",
    ),
    ("Language", "Idioma"),
    ("System", "Sistema"),
    ("Auto", "Sistema"),
    ("Light", "Claro"),
    ("Dark", "Escuro"),
    ("Theme", "Tema"),
    ("App icon", "Ícone do app"),
    ("Azure", "Azul-celeste"),
    ("Copper", "Cobre"),
    ("Ember", "Brasa"),
    ("Indigo", "Índigo"),
    ("Orchid", "Orquídea"),
    ("Rosewood", "Jacarandá"),
    ("Vermilion", "Vermelhão"),
    ("Violet", "Violeta"),
    ("Keyboard", "Teclado"),
    ("Mouse", "Mouse"),
    ("Window list", "Lista de janelas"),
    ("Preview", "Prévia"),
    ("Start at sign-in", "Iniciar ao entrar"),
    ("Replace Alt+Tab", "Substituir Alt+Tab"),
    ("Replace Win+Tab", "Substituir Win+Tab"),
    ("Type to search", "Digitar para pesquisar"),
    ("Switch when Alt is released", "Alternar ao soltar Alt"),
    ("Select on hover", "Selecionar ao passar o mouse"),
    ("Automatic updates", "Atualizações automáticas"),
    ("Text and icon size", "Tamanho do texto e ícones"),
    ("Compact list", "Lista compacta"),
    ("Large icons", "Ícones grandes"),
    ("Number shortcuts", "Atalhos numéricos"),
    ("App names under titles", "Nome do app sob o título"),
    ("Visible borders", "Bordas visíveis"),
    ("Live window preview", "Prévia da janela em tempo real"),
    (
        "Preview in desktop position",
        "Prévia na posição da área de trabalho",
    ),
    (
        "Only show windows on the current monitor",
        "Apenas janelas do monitor atual",
    ),
    (
        "Right-button + scroll switching",
        "Alternar com botão direito + rolagem",
    ),
    (
        "Check for and install updates automatically.",
        "Verificar e instalar atualizações automaticamente.",
    ),
    (
        "Find a window by typing while the switcher is open.",
        "Digitar com o alternador aberto para pesquisar.",
    ),
    (
        "Select a window when the pointer moves over it.",
        "Selecionar a janela ao passar o ponteiro.",
    ),
    (
        "Show the window where it sits on the desktop.",
        "Mostrar a janela onde ela está na área de trabalho.",
    ),
    (
        "Hold RMB and scroll up or down to switch windows.",
        "Segurar o botão direito e rolar para alternar.",
    ),
    (
        "In some applications, the switcher may open slowly or fail to open. May also interfere with context menus or mouse gestures.",
        "Em alguns aplicativos, o alternador pode abrir devagar ou não abrir. Também pode interferir em menus de contexto ou gestos do mouse.",
    ),
    (
        "Open-source window switcher for Windows.",
        "Alternador de janelas de código aberto para Windows.",
    ),
    ("Version {version}", "Versão {version}"),
    ("MIT License", "Licença MIT"),
    ("Save changes", "Salvar"),
    ("Cancel", "Cancelar"),
    ("Close", "Fechar"),
    ("Open Switcher", "Abrir alternador"),
    ("About AltTabio", "Sobre o AltTabio"),
    ("Check for Updates...", "Verificar atualizações..."),
    ("Update status...", "Status da atualização..."),
    ("Exit", "Sair"),
    ("Close\tF4", "Fechar\tF4"),
    ("Minimize\tF5", "Minimizar\tF5"),
    ("Maximize\tF6", "Maximizar\tF6"),
    ("Restore\tF7", "Restaurar\tF7"),
    ("Terminate\tF8", "Finalizar processo\tF8"),
    ("Run\tF9", "Executar\tF9"),
    ("AltTabio updates", "Atualizações do AltTabio"),
    ("Hide details", "Ocultar detalhes"),
    (
        "AltTabio will restart when the update is ready.",
        "O AltTabio reiniciará quando a atualização estiver pronta.",
    ),
    (
        "Automatic updates are on. AltTabio will restart when you’re away.",
        "As atualizações automáticas estão ativas. O AltTabio reiniciará quando você estiver ausente.",
    ),
    (
        "Restart AltTabio when you’re ready to finish the update.",
        "Reinicie o AltTabio quando quiser concluir a atualização.",
    ),
    ("Checking for updates…", "Procurando atualizações…"),
    (
        "Looking for a newer version of AltTabio.",
        "Procurando uma versão mais recente do AltTabio.",
    ),
    ("Installed version {version}", "Versão instalada {version}"),
    ("You’re up to date", "O AltTabio está atualizado"),
    (
        "AltTabio {version} is the latest version.",
        "AltTabio {version} é a versão mais recente.",
    ),
    ("Checked just now", "Verificado agora mesmo"),
    ("Checked {minutes} min ago", "Verificado há {minutes} min"),
    ("Check again", "Verificar novamente"),
    (
        "AltTabio {version} is available",
        "AltTabio {version} está disponível",
    ),
    (
        "You have version {version}. Installing this update will restart AltTabio.",
        "Você tem a versão {version}. Instalar esta atualização reiniciará o AltTabio.",
    ),
    (
        "Your settings will be kept.",
        "Suas configurações serão mantidas.",
    ),
    ("Install and restart", "Instalar e reiniciar"),
    ("Later", "Depois"),
    ("Downloading update…", "Baixando atualização…"),
    (
        "You can hide this window. The update will continue.",
        "Você pode ocultar esta janela. A atualização continuará.",
    ),
    (
        "{received} MB of {total} MB  ({percent}%)",
        "{received} MB de {total} MB  ({percent}%)",
    ),
    ("Hide", "Ocultar"),
    ("Verifying update…", "Verificando atualização…"),
    (
        "Checking the download before installing it.",
        "Verificando o download antes de instalar.",
    ),
    ("Preparing update…", "Preparando atualização…"),
    (
        "Getting ready to restart AltTabio.",
        "Preparando para reiniciar o AltTabio.",
    ),
    (
        "Update ready to install",
        "Atualização pronta para instalar",
    ),
    (
        "AltTabio {version} has been downloaded and verified.",
        "AltTabio {version} foi baixado e verificado.",
    ),
    (
        "If you choose Later, AltTabio will restart when you’re away.",
        "Se escolher “Depois”, o AltTabio reiniciará quando você estiver ausente.",
    ),
    (
        "Restart AltTabio to finish installing it. Your settings will be kept.",
        "Reinicie o AltTabio para concluir a instalação. Suas configurações serão mantidas.",
    ),
    ("Restart now", "Reiniciar agora"),
    ("Restarting AltTabio…", "Reiniciando o AltTabio…"),
    (
        "The update is ready. AltTabio will reopen shortly.",
        "A atualização está pronta. O AltTabio reabrirá em breve.",
    ),
    (
        "Couldn’t check for updates",
        "Não foi possível procurar atualizações",
    ),
    (
        "Couldn’t download update",
        "Não foi possível baixar a atualização",
    ),
    (
        "Couldn’t verify the update",
        "Não foi possível verificar a atualização",
    ),
    (
        "Couldn’t prepare the update",
        "Não foi possível preparar a atualização",
    ),
    (
        "Couldn’t restart AltTabio",
        "Não foi possível reiniciar o AltTabio",
    ),
    (
        "The update check didn’t finish. Try again in a moment.",
        "A verificação não foi concluída. Tente novamente em instantes.",
    ),
    (
        "The download didn’t finish. You can try again.",
        "O download não foi concluído. Você pode tentar novamente.",
    ),
    (
        "The download didn’t pass the security checks. The update wasn’t installed.",
        "O download não passou nas verificações de segurança. A atualização não foi instalada.",
    ),
    (
        "There was a problem reading or saving the update files. Check disk space and folder permissions, then try again.",
        "Houve um problema ao ler ou salvar os arquivos de atualização. Verifique o espaço em disco e as permissões da pasta e tente novamente.",
    ),
    (
        "AltTabio couldn’t prepare the restart. You can try again.",
        "O AltTabio não conseguiu preparar a reinicialização. Você pode tentar novamente.",
    ),
    (
        "You’re still on version {version}.",
        "Você ainda está na versão {version}.",
    ),
    ("Try again", "Tentar novamente"),
    ("Retry and restart", "Tentar novamente e reiniciar"),
    ("View releases", "Ver versões"),
    ("Retry restart", "Tentar reiniciar novamente"),
    (
        "Can’t install this update",
        "Não é possível instalar esta atualização",
    ),
    (
        "AltTabio {version} is available, but this folder allows other apps to replace AltTabio.",
        "AltTabio {version} está disponível, mas esta pasta permite que outros apps substituam o AltTabio.",
    ),
    (
        "AltTabio {version} is available, but the installation folder could not be checked.",
        "AltTabio {version} está disponível, mas não foi possível verificar a pasta de instalação.",
    ),
    (
        "Install the release in a folder only administrators can change.",
        "Instale a versão em uma pasta que apenas administradores possam alterar.",
    ),
    (
        "You’re using a local build",
        "Você está usando uma compilação local",
    ),
    (
        "This copy doesn’t update itself from published releases.",
        "Esta cópia não se atualiza a partir das versões publicadas.",
    ),
    (
        "Install a published release to use automatic updates.",
        "Instale uma versão publicada para usar atualizações automáticas.",
    ),
    (
        "AltTabio could not complete this action.",
        "O AltTabio não conseguiu concluir esta ação.",
    ),
    (
        "Could not read settings from {path}: {error}",
        "Não foi possível ler as configurações de {path}: {error}",
    ),
    (
        "Could not save settings to {path}: {error}",
        "Não foi possível salvar as configurações em {path}: {error}",
    ),
    (
        "Could not open settings: {error}",
        "Não foi possível abrir as configurações: {error}",
    ),
    (
        "Could not select the Settings page: {error}",
        "Não foi possível selecionar a página de configurações: {error}",
    ),
    (
        "Autostart status could not be read. {error}",
        "Não foi possível ler o status da inicialização automática. {error}",
    ),
    (
        "Could not update the tray icon. {error}",
        "Não foi possível atualizar o ícone na área de notificação. {error}",
    ),
    (
        "Could not update the overlay theme. {error}",
        "Não foi possível atualizar o tema do alternador. {error}",
    ),
];
