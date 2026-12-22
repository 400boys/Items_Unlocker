//! Bilingual localization (French / English) matching the exact wording of IObit Unlocker
//! rebranded for `Items_Unlocker`, with Windows locale auto-detection.

/// Supported UI and CLI languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Fr,
    En,
}

impl Lang {
    /// Detects the user's Windows UI language via `GetUserDefaultLocaleName`
    /// with `LANG` environment variable fallback.
    #[must_use]
    pub fn detect() -> Self {
        if let Some(name) = crate::win::ffi::user_default_locale_name() {
            let lower = name.to_ascii_lowercase();
            if lower.starts_with("fr") {
                return Self::Fr;
            }
            if lower.starts_with("en") {
                return Self::En;
            }
        }
        if let Ok(env_lang) = std::env::var("LANG")
            && env_lang.to_ascii_lowercase().starts_with("fr")
        {
            return Self::Fr;
        }
        Self::En
    }

    #[must_use]
    pub fn parse(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "fr" | "fr-fr" | "french" => Some(Self::Fr),
            "en" | "en-us" | "english" => Some(Self::En),
            _ => None,
        }
    }

    #[must_use]
    pub const fn toggled(self) -> Self {
        match self {
            Self::Fr => Self::En,
            Self::En => Self::Fr,
        }
    }

    #[must_use]
    pub const fn tr(self, key: TextKey) -> &'static str {
        match (self, key) {
            (Self::Fr, TextKey::AppTitle) => "Items_Unlocker",
            (Self::En, TextKey::AppTitle) => "Items_Unlocker",
            (Self::Fr, TextKey::VersionTag) => concat!("v ", env!("CARGO_PKG_VERSION")),
            (Self::En, TextKey::VersionTag) => concat!("v ", env!("CARGO_PKG_VERSION")),

            (Self::Fr, TextKey::Subtitle) => "Cet outil va vous aider à débloquer les fichiers/dossiers occupés par d'autres processus.",
            (Self::En, TextKey::Subtitle) => "This tool will help you unlock the files/folders occupied by other processes.",

            (Self::Fr, TextKey::DropHint) => "Glissez-déposez vos fichiers ou dossiers ici",
            (Self::En, TextKey::DropHint) => "Drag and drop files or folders here",

            (Self::Fr, TextKey::DropHintSub) => "ou cliquez sur « Parcourir » pour sélectionner des éléments à débloquer",
            (Self::En, TextKey::DropHintSub) => "or click \"Add\" below to browse for locked items",

            (Self::Fr, TextKey::MoreBtn) => "Plus",
            (Self::En, TextKey::MoreBtn) => "More",

            (Self::Fr, TextKey::FilesSelected) => "Fichiers/Dossiers sélectionnés",
            (Self::En, TextKey::FilesSelected) => "Files/Folders selected",

            (Self::Fr, TextKey::ColPath) => "Fichiers/Dossiers",
            (Self::En, TextKey::ColPath) => "Files/Folders",
            (Self::Fr, TextKey::ColStatus) => "État",
            (Self::En, TextKey::ColStatus) => "Status",

            (Self::Fr, TextKey::ColProcName) => "Nom",
            (Self::En, TextKey::ColProcName) => "Name",
            (Self::Fr, TextKey::ColProcPath) => "Chemin",
            (Self::En, TextKey::ColProcPath) => "Path",
            (Self::Fr, TextKey::ColPid) => "PID",
            (Self::En, TextKey::ColPid) => "Pid",

            (Self::Fr, TextKey::BtnAdd) => "Parcourir",
            (Self::En, TextKey::BtnAdd) => "Add",
            (Self::Fr, TextKey::BtnAddShort) => "Ajout",
            (Self::En, TextKey::BtnAddShort) => "Add",

            (Self::Fr, TextKey::BtnUnlock) => "Débloquer",
            (Self::En, TextKey::BtnUnlock) => "Unlock",
            (Self::Fr, TextKey::BtnUnlockDelete) => "Débloquer && Supprimer",
            (Self::En, TextKey::BtnUnlockDelete) => "Unlock && Delete",
            (Self::Fr, TextKey::BtnUnlockRename) => "Débloquer && Renommer",
            (Self::En, TextKey::BtnUnlockRename) => "Unlock && Rename",
            (Self::Fr, TextKey::BtnUnlockMove) => "Débloquer && Déplacer",
            (Self::En, TextKey::BtnUnlockMove) => "Unlock && Move",
            (Self::Fr, TextKey::BtnUnlockCopy) => "Débloquer && Copier",
            (Self::En, TextKey::BtnUnlockCopy) => "Unlock && Copy",

            (Self::Fr, TextKey::ChkForced) => "Mode forcé",
            (Self::En, TextKey::ChkForced) => "Forced Mode",
            (Self::Fr, TextKey::ForcedHint) => "Le mode forcé terminera tous les processus liés. Si le déblocage échoue en mode normal, essayez le mode forcé.",
            (Self::En, TextKey::ForcedHint) => "Forced Mode will terminate all related processes. If unlock failed in normal mode, you can try forced mode.",

            (Self::Fr, TextKey::DetailNotLocked) => "n'est pas bloqué.",
            (Self::En, TextKey::DetailNotLocked) => "is not locked.",
            (Self::Fr, TextKey::DetailOccupied) => "est occupé par les processus ci-dessous.",
            (Self::En, TextKey::DetailOccupied) => "is occupied by below processes.",
            (Self::Fr, TextKey::DetailElevatedHidden) => "processus élevés masqués (lancer en administrateur).",
            (Self::En, TextKey::DetailElevatedHidden) => "elevated processes hidden (run as Administrator).",

            (Self::Fr, TextKey::StatusNotLocked) => "Non bloqué",
            (Self::En, TextKey::StatusNotLocked) => "Not locked",
            (Self::Fr, TextKey::StatusLocked) => "Bloqué",
            (Self::En, TextKey::StatusLocked) => "Locked",
            (Self::Fr, TextKey::StatusNotFound) => "Introuvable",
            (Self::En, TextKey::StatusNotFound) => "Not found",
            (Self::Fr, TextKey::StatusScanning) => "Analyse des verrous en cours...",
            (Self::En, TextKey::StatusScanning) => "Scanning locks...",
            (Self::Fr, TextKey::StatusWorking) => "Déblocage en cours...",
            (Self::En, TextKey::StatusWorking) => "Unlocking...",

            (Self::Fr, TextKey::DlgConfirmDelete) => "Ceci va supprimer définitivement les fichiers/dossiers. Voulez-vous continuer ?",
            (Self::En, TextKey::DlgConfirmDelete) => "It will delete the files/folders permanently. Continue?",

            (Self::Fr, TextKey::DlgSelectItems) => "Sélectionner les fichiers ou dossiers que vous voulez débloquer",
            (Self::En, TextKey::DlgSelectItems) => "Select the file/folder you want to unlock",
            (Self::Fr, TextKey::DlgSelectMoveDest) => "Choisir le dossier de destination pour le déplacement",
            (Self::En, TextKey::DlgSelectMoveDest) => "Choose destination folder for moved object",
            (Self::Fr, TextKey::DlgSelectCopyDest) => "Choisir le dossier de destination pour la copie",
            (Self::En, TextKey::DlgSelectCopyDest) => "Choose destination folder for copied object",

            (Self::Fr, TextKey::DlgRenameTitle) => "Renommer",
            (Self::En, TextKey::DlgRenameTitle) => "Rename",
            (Self::Fr, TextKey::ColOrigName) => "Nom originel",
            (Self::En, TextKey::ColOrigName) => "Original Name",
            (Self::Fr, TextKey::ColNewName) => "Nouveau nom",
            (Self::En, TextKey::ColNewName) => "New Name",
            (Self::Fr, TextKey::LblEnterNewName) => "Saisir le nouveau nom :",
            (Self::En, TextKey::LblEnterNewName) => "Enter the new name:",
            (Self::Fr, TextKey::BtnApply) => "Appliquer",
            (Self::En, TextKey::BtnApply) => "Apply",
            (Self::Fr, TextKey::BtnCancel) => "Annuler",
            (Self::En, TextKey::BtnCancel) => "Cancel",

            (Self::Fr, TextKey::DlgForcedTipTitle) => "Mode forcé",
            (Self::En, TextKey::DlgForcedTipTitle) => "Forced Mode",
            (Self::Fr, TextKey::DlgAboutTitle) => "À propos de Items_Unlocker",
            (Self::En, TextKey::DlgAboutTitle) => "About Items_Unlocker",
            (Self::Fr, TextKey::DlgAboutBody) => concat!("Items_Unlocker v", env!("CARGO_PKG_VERSION"), " — 100 % Pure Rust (zéro dépendance externe)\nCompilé avec Rust Edition 2024 / APIs natives Win32 & NT + Restart Manager.\n\nUsage CLI :\n  Items_Unlocker.exe list|unlock|delete|rename|move|copy [--force] [--json] <chemin...>\n  Compatibilité : /None | /Delete | /Rename | /Move | /Copy  [/Normal | /Advanced] \"Chemin\"\n\n⚡️ Crafté par Edmond NOUMEGNI << Hacker Éthique >>\nPortfolio : https://portfolio-nine-jade-22.vercel.app/"),
            (Self::En, TextKey::DlgAboutBody) => concat!("Items_Unlocker v", env!("CARGO_PKG_VERSION"), " — 100% Pure Rust (zero external dependencies)\nBuilt with Rust Edition 2024 / native Win32 & NT APIs + Restart Manager.\n\nCLI Usage:\n  Items_Unlocker.exe list|unlock|delete|rename|move|copy [--force] [--json] <path...>\n  Legacy switches: /None | /Delete | /Rename | /Move | /Copy  [/Normal | /Advanced] \"Path\"\n\n⚡️ Crafted by Edmond NOUMEGNI << Hacker Éthique >>\nPortfolio: https://portfolio-nine-jade-22.vercel.app/"),

            (Self::Fr, TextKey::MenuPickFile) => "Ajouter un fichier...",
            (Self::En, TextKey::MenuPickFile) => "Add File...",
            (Self::Fr, TextKey::MenuPickFolder) => "Ajouter un dossier...",
            (Self::En, TextKey::MenuPickFolder) => "Add Folder...",
            (Self::Fr, TextKey::MenuRemoveItem) => "Retirer l'élément sélectionné",
            (Self::En, TextKey::MenuRemoveItem) => "Remove Selected Item",
            (Self::Fr, TextKey::MenuClearAll) => "Vider la liste",
            (Self::En, TextKey::MenuClearAll) => "Clear List",
            (Self::Fr, TextKey::MenuRefresh) => "Actualiser l'analyse",
            (Self::En, TextKey::MenuRefresh) => "Refresh Lock Scan",
            (Self::Fr, TextKey::MenuLanguageFr) => "Langue : Français",
            (Self::En, TextKey::MenuLanguageFr) => "Language: Français",
            (Self::Fr, TextKey::MenuLanguageEn) => "Langue : English",
            (Self::En, TextKey::MenuLanguageEn) => "Language: English",
            (Self::Fr, TextKey::MenuShellInstall) => "Installer le menu contextuel",
            (Self::En, TextKey::MenuShellInstall) => "Install Context Menu",
            (Self::Fr, TextKey::MenuShellUninstall) => "Désinstaller le menu contextuel",
            (Self::En, TextKey::MenuShellUninstall) => "Uninstall Context Menu",
            (Self::Fr, TextKey::MenuAbout) => "À propos / Aide CLI...",
            (Self::En, TextKey::MenuAbout) => "About / CLI Help...",

            (Self::Fr, TextKey::ErrLocalDrive) => "Impossible de débloquer les lecteurs locaux.",
            (Self::En, TextKey::ErrLocalDrive) => "Can not unlock local drives.",
            (Self::Fr, TextKey::ErrSystemPath) => "Ne peut pas débloquer le chemin système.",
            (Self::En, TextKey::ErrSystemPath) => "Can not unlock system path.",
            (Self::Fr, TextKey::ErrInvalidName) => "Nom invalide (caractères spéciaux ou longueur trop élevée).",
            (Self::En, TextKey::ErrInvalidName) => "Name has special characters or is too long.",

            (Self::Fr, TextKey::OpSuccess) => "Opération réussie.",
            (Self::En, TextKey::OpSuccess) => "Operation succeeded.",
            (Self::Fr, TextKey::OpPartial) => "Échec pour certains fichiers/dossiers.",
            (Self::En, TextKey::OpPartial) => "Some files/directories failed.",
            (Self::Fr, TextKey::OpFailed) => "Opération échouée.",
            (Self::En, TextKey::OpFailed) => "Operation failed.",

            (Self::Fr, TextKey::Signature) => "// Edmond NOUMEGNI << Hacker Éthique >>  ·  portfolio-nine-jade-22.vercel.app",
            (Self::En, TextKey::Signature) => "// Edmond NOUMEGNI << Hacker Éthique >>  ·  portfolio-nine-jade-22.vercel.app",

            (Self::Fr, TextKey::ShellInstalled) => "Menu contextuel Explorateur « Items_Unlocker » installé (actif immédiatement, sans redémarrage).",
            (Self::En, TextKey::ShellInstalled) => "Explorer context menu \"Items_Unlocker\" installed (active immediately, no reboot needed).",
            (Self::Fr, TextKey::ShellUninstalled) => "Menu contextuel Explorateur « Items_Unlocker » désinstallé.",
            (Self::En, TextKey::ShellUninstalled) => "Explorer context menu \"Items_Unlocker\" uninstalled.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextKey {
    AppTitle,
    VersionTag,
    Subtitle,
    DropHint,
    DropHintSub,
    MoreBtn,
    FilesSelected,
    ColPath,
    ColStatus,
    ColProcName,
    ColProcPath,
    ColPid,
    BtnAdd,
    BtnAddShort,
    BtnUnlock,
    BtnUnlockDelete,
    BtnUnlockRename,
    BtnUnlockMove,
    BtnUnlockCopy,
    ChkForced,
    ForcedHint,
    DetailNotLocked,
    DetailOccupied,
    DetailElevatedHidden,
    StatusNotLocked,
    StatusLocked,
    StatusNotFound,
    StatusScanning,
    StatusWorking,
    DlgConfirmDelete,
    DlgSelectItems,
    DlgSelectMoveDest,
    DlgSelectCopyDest,
    DlgRenameTitle,
    ColOrigName,
    ColNewName,
    LblEnterNewName,
    BtnApply,
    BtnCancel,
    DlgForcedTipTitle,
    DlgAboutTitle,
    DlgAboutBody,
    MenuPickFile,
    MenuPickFolder,
    MenuRemoveItem,
    MenuClearAll,
    MenuRefresh,
    MenuLanguageFr,
    MenuLanguageEn,
    MenuShellInstall,
    MenuShellUninstall,
    MenuAbout,
    Signature,
    ErrLocalDrive,
    ErrSystemPath,
    ErrInvalidName,
    OpSuccess,
    OpPartial,
    OpFailed,
    ShellInstalled,
    ShellUninstalled,
}
