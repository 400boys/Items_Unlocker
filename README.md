<div align="center">

<img src="assets/logo.png" alt="Items_Unlocker" width="140"/>

# 🧲 Items_Unlocker

**Débloqueur de fichiers & dossiers pour Windows — 100 % Pure Rust, zéro dépendance externe**

![Version](https://img.shields.io/badge/version-0.5.7-2563EB?style=flat-square)
![License](https://img.shields.io/badge/license-MIT-10B981?style=flat-square)
![Rust](https://img.shields.io/badge/Rust-Edition%202024%20%2F%20rustc%201.100-F74C00?style=flat-square&logo=rust)
![Platform](https://img.shields.io/badge/platform-Windows%2010%20%2F%2011%20x64-0078D4?style=flat-square&logo=windows)
![Dependencies](https://img.shields.io/badge/dependencies-0%20%28std%20only%29-8B5CF6?style=flat-square)
![Size](https://img.shields.io/badge/binary-882%20Ko%20portable-EC4899?style=flat-square)

<sub>⚡️ 100 % Rust crafté par <b>Edmond NOUMEGNI &lt;&lt; Hacker Éthique &gt;&gt;</b> · <a href="https://portfolio-nine-jade-22.vercel.app/">🌐 Portfolio</a></sub>

*[English below — interface bilingue FR/EN auto-détectée]*

</div>

---

**Items_Unlocker** est la réécriture complète, moderne et sécurisée d'un utilitaire devenu classique : le déblocage de fichiers et dossiers verrouillés par d'autres processus. Là où l'outil de référence (IObit Unlocker) date de l'époque Windows XP et embarque un driver noyau non signé, Items_Unlocker propose la même expérience — en mieux — dans un **binaire unique de 882 Ko**, **100 % user-mode**, **auditable ligne par ligne** et rendu avec la vraie **Fluent Design de Windows 11**.

<div align="center">
<img src="docs/screenshots/02-locked-processes.png" alt="Items_Unlocker — analyse des verrous" width="680"/>
</div>

---

## ✨ Aperçu

| État vide — glisser-déposer | Analyse des verrous en direct | Menu d'actions « Débloquer » |
| --- | --- | --- |
| ![État vide](docs/screenshots/01-empty-state.png) | ![Analyse](docs/screenshots/02-locked-processes.png) | ![Menu](docs/screenshots/03-unlock-menu.png) |
| Zone de dépôt intégrée, bouton `Parcourir`, détection DPI PerMonitorV2 | Pilule d'état « 🔴 Bloqué », liste des processus verrouillants avec chemin & PID | Débloquer & Supprimer / Renommer / Déplacer / Copier |

- **Interface native Win32** (pas de framework lourd, pas de WebView) : coins arrondis DWM, barre de titre Fluent, commutateur Windows 11, boutons doux, pilules d'état sémantiques.
- **Bilingue Français / English** avec détection automatique de la locale Windows.
- **Glisser-déposer fonctionnel même en administrateur** (`ChangeWindowMessageFilterEx`).
- **Icône vectorielle multi-résolutions** embarquée (16 → 256 px) pour la barre de titre, l'Explorateur, la barre des tâches et Alt+Tab.

---

## 🆚 Étude comparative — Items_Unlocker vs IObit Unlocker

> Étude réalisée en comparant Items_Unlocker v0.5.7 avec IObit Unlocker v1.3 (build 2022) installé sur le même poste — mesures réelles, pas des affirmations marketing.

| Critère | 🟥 IObit Unlocker 1.3 | 🟩 Items_Unlocker 0.5.7 |
| --- | --- | --- |
| **Code source** | ❌ Propriétaire, fermé | ✅ **100 % open source (MIT)** — chaque ligne auditable |
| **Langage** | C++ compilé non vérifiable | ✅ **100 % Rust** (`std` uniquement, Edition 2024) |
| **Dépendances externes** | Binaires propriétaires multiples | ✅ **Zéro crate** — `Cargo.toml` vide, API Windows/NT directes |
| **Exécution** | Driver noyau `IObitUnlocker.sys` (53 Ko) chargé dans le kernel | ✅ **100 % user-mode** — aucune élévation de privilège ring-0 |
| **Compatibilité sécurité** | Risque avec HVCI / Secure Boot / Memory Integrity (drivers non signés bloqués) | ✅ Compatible HVCI, Secure Boot, Core Isolation — sans exception |
| **Risque BSOD** | Présent (code noyau) | ✅ Quasi nul — et **protection explicite** des processus critiques Windows (`ProcessBreakOnTermination`, PID 0/4) |
| **Intégration Explorateur** | DLL d'extension injectée (`IObitUnlockerExtension.dll`) | ✅ Entrée de registre sans injection DLL (`shell install`) |
| **Empreinte disque** | ≈ 4,8 Mo (exe + DLL + .sys + désinstalleur + aide + langues) | ✅ **1 fichier portable de 882 Ko** — rien d'autre |
| **Binaire unique** | ❌ exe + 2 DLL + driver + désinstalleur | ✅ Oui — copier-coller, sans installation |
| **Réseau / vie privée** | Vérificateur de mises à jour intégré | ✅ **Aucun appel réseau, aucune télémétrie**, aucun adware |
| **Interface** | Look Windows XP / 7 daté | ✅ **Windows 11 Fluent Light** native : DWM, coins arrondis, PerMonitorV2 |
| **Détection des verrous** | Driver + hooks | ✅ Restart Manager + table NT `SystemExtendedHandleInformation` + modules DLL + **PEB (CWD & image EXE)** |
| **Processus élevés** | OK (driver) | ✅ Manifeste `highestAvailable` + scan des PID refusés, transparence « (+N processus élevés masqués) » |
| **CLI moderne** | ❌ Switches anciens uniquement | ✅ `list/unlock/delete/rename/move/copy --json --force` **+ compatibilité** `/None /Delete /Rename /Move /Copy` |
| **Sécurité mémoire** | N/A (C/C++) | ✅ Garanties Rust : pas d'use-after-free, pas de dépassement, `unsafe` encapsulé et audité |
| **Tests automatisés** | ❌ | ✅ 9 tests d'intégration, `clippy -D warnings` propre |

### Pourquoi c'est important

1. **Open source = confiance.** Un outil dont le rôle est de *tuer des handles* et *terminer des processus* mérite d'être inspecté. Avec le code MIT, vous vérifiez exactement ce qui est fermé, tué, ou écrit — au lieu de faire confiance à un éditeur.
2. **100 % Rust = robustesse.** La détection de verrous manipule des buffers UTF-16 réutilisés, des handles distants et des structures NT : autant de terrains de chasse classiques des use-after-free en C++. En Rust, ces classes entières de bugs sont éliminées à la compilation.
3. **Natif & user-mode = durable.** Pas de driver à signer, pas de conflit avec HVCI/Memory Integrity, pas d'injection DLL dans Explorer : l'outil fonctionne sur Windows 10 et 11 à jour, en respectant le modèle de sécurité moderne.
4. **Léger = portable.** 882 Ko, un seul fichier, zéro installation : il tient sur une clé USB et se lance partout, même sans droits administrateur (avec périmètre réduit).

---

## 🧠 Architecture 100 % Rust — comment ça marche ?

```
Items_Unlocker.exe (882 Ko)                Items_Unlocker_Setup.exe (1,5 Mo)
├── build.rs        → pipeline PNG→ICO→COFF .rsrc écrit en Rust pur (sans rc.exe/windres)
├── src/gui/        → GUI Win32 native (DWM + ComCtl32 v6 + NM_CUSTOMDRAW, ~3 270 lignes)
├── src/cli.rs      → CLI moderne + compatibilité IObit + --json
├── src/i18n.rs     → FR/EN auto-détecté (GetUserDefaultLocaleName)
└── src/win/
    ├── handles.rs  → scan des verrous : Restart Manager, table NT des handles,
    │                 modules DLL (Toolhelp), PEB → CWD & image EXE des processus
    ├── process.rs  → PEB x64, chemins d'images, cache de lecteurs NT, termination sûre
    ├── unlocker.rs → orchestration Normal/Forcé + rapports par cible
    ├── fs_ops.rs   → opérations fichiers post-déblocage + garde-fous chemins système
    ├── shell.rs    → menu contextuel Explorateur (registre, sans DLL)
    └── ffi.rs      → bindings Win32/NT typés (user32, gdi32, ntdll, rstrtmgr, dwmapi…)

installer/  → installeur 100 % Rust : assistant Fluent (licence MIT obligatoire, dossier,
              menu contextuel clic droit, raccourcis COM .lnk), manifeste requireAdministrator,
              app embarquée, désinstallateur propre — réutilise le même pipeline build.rs
```

### Détection des verrous — 4 étages complémentaires

1. **Windows Restart Manager** (`rstrtmgr.dll`) — identifie élégamment les applications, services et Explorer.
2. **Table NT des handles** (`SystemExtendedHandleInformation`) — pré-filtrée par `ObjectTypeIndex == File`, protégée contre les blocages sur pipes nommés (`GetFileType == FILE_TYPE_DISK`), comparaison NT via cache `A:` → `\Device\HarddiskVolumeX`.
3. **Modules DLL chargés** (`CreateToolhelp32Snapshot`) — détecte les bibliothèques chargées depuis le dossier cible.
4. **PEB des processus x64** (`NtQueryInformationProcess` + `ReadProcessMemory`) — lit le **répertoire courant (CWD)** et le **chemin de l'EXE** : trouve les verrous invisibles aux outils classiques (ex. un terminal « posé » dans le dossier).

### Déblocage chirurgical — 3 étapes

1. `RmShutdown` propre via Restart Manager.
2. **Fermeture ciblée des handles distants** (`DuplicateHandle` + `DUPLICATE_CLOSE_SOURCE`) **sans tuer le processus** — le navigateur garde ses 50 onglets, il lâche juste votre fichier.
3. **Mode Forcé** optionnel : terminaison sécurisée avec **garde-fou absolu** sur les processus critiques (`ProcessBreakOnTermination`) et PID 0/4 — zéro risque de BSOD `CRITICAL_PROCESS_DIED`.

### GUI native Windows 11 — sans framework

- Cadre Fluent via `DwmSetWindowAttribute` (coins `DWMWCP_ROUND`, couleurs de légende), thème `Explorer` via `SetWindowTheme`.
- ListViews custom-drawn (`NM_CUSTOMDRAW`) : pilules d'état sémantiques alignées au pixel via `LVM_GETSUBITEMRECT`.
- Logo alpha-composité `StretchDIBits(HALFTONE)` depuis un buffer BGRA prémultiplié généré **au build** par un décodeur PNG RFC 1950/1951 écrit en Rust pur.
- Manifeste embarqué généré au build : ComCtl32 v6, `PerMonitorV2`, `longPathAware`, `highestAvailable` — et un **builder COFF Win64 `.rsrc`** maison (icônes 16→256 px + manifeste), sans `rc.exe` ni `windres`.

---

## 🚀 Installation

### Option A — Installateur graphique (recommandé)

Téléchargez [`Items_Unlocker_Setup_x64.exe`](../../releases/latest) depuis les Releases et lancez-le (élévation UAC automatique) :

<div align="center">
<table><tr>
<td><img src="docs/screenshots/05-setup-license.png" alt="Contrat de licence" width="330"/></td>
<td><img src="docs/screenshots/06-setup-options.png" alt="Dossier & options" width="330"/></td>
</tr></table>
</div>

L'assistant **Fluent Windows 11** (100 % Pure Rust, lui aussi) propose :

1. **Contrat de licence MIT** complet — bouton *Suivant* verrouillé tant que « J'accepte les termes » n'est pas coché ;
2. **Dossier d'installation** (`C:\Program Files\Items_Unlocker`, avec `Parcourir…`) et options : ✅ **entrée « Items_Unlocker » au clic droit** (icône cadenas-engrenage, fichiers *et* dossiers), ✅ raccourci Bureau, ✅ raccourcis Menu Démarrer ;
3. Enregistrement dans *Paramètres Windows → Applications installées* avec **désinstallateur propre** (clés de registre, raccourcis et fichiers supprimés, sans redémarrage).

Déploiement silencieux (GPO / scripts) : `Items_Unlocker_Setup_x64.exe /S` · Désinstallation silencieuse : `Uninstall_Items_Unlocker.exe /S /uninstall`.

> 💡 Après installation, l'entrée **« Items_Unlocker »** apparaît directement dans le menu clic droit de l'Explorateur — sur n'importe quel fichier ou dossier — exactement comme la référence historique, mais **sans aucune DLL injectée dans Explorer** : l'assistant écrit un simple verbe de registre machine (`HKLM\SOFTWARE\Classes`), actif immédiatement.

### Option B — Binaire portable

Téléchargez [`Items_Unlocker.exe`](../../releases/latest) et… c'est tout. Aucune installation, aucune DLL, aucun driver.

> ⚠️ SmartScreen peut afficher un avertissement sur les nouveaux binaires sans certificat : c'est normal, le code est open source, vous pouvez tout compiler vous-même (option C).

### Option C — Compiler depuis les sources

Prérequis : **Rust ≥ 1.100** (stable, cible `x86_64-pc-windows-gnu` ou `-msvc`).

```bash
git clone https://github.com/400boys/Items_Unlocker.git
cd Items_Unlocker
cargo build --release                 # → target/release/Items_Unlocker.exe  (≈ 882 Ko, portable)
cd installer && cargo build --release # → installer/target/release/Items_Unlocker_Setup.exe (≈ 1,5 Mo, installeur)
```

---

## 🖱️ Utilisation GUI

1. Lancez `Items_Unlocker.exe`.
2. **Glissez-déposez** vos fichiers/dossiers verrouillés, ou cliquez sur `Parcourir` / `+ Ajout`.
3. L'analyse démarre automatiquement : chaque élément reçoit sa pilule d'état (`Bloqué` / `Non bloqué` / `Introuvable`) et la liste des processus verrouillants s'affiche avec chemin & PID.
4. Choisissez l'action : `Débloquer` (ou la flèche ▾ pour `Débloquer & Supprimer / Renommer / Déplacer / Copier`).
5. Résistant ? Activez **Mode forcé** — avec l'option `?` qui explique exactement ce qu'il fait avant de le faire.

## ⌨️ Utilisation CLI

```text
Items_Unlocker.exe list   [--force] [--json] <chemin...>     # liste les verrous
Items_Unlocker.exe unlock [--force] [--json] <chemin...>     # libère sans supprimer
Items_Unlocker.exe delete [--force] [--json] <chemin...>     # débloque puis supprime
Items_Unlocker.exe rename [--force] [--json] <chemin> <nouveau_nom>
Items_Unlocker.exe move   [--force] [--json] <dossier_dest> <chemin...>
Items_Unlocker.exe copy   [--force] [--json] <dossier_dest> <chemin...>
Items_Unlocker.exe shell install | uninstall | status        # menu contextuel Explorateur
```

**Compatibilité IObit Unlocker** (migration sans douleur de vos scripts existants) :

```text
Items_Unlocker.exe /None   [/Normal | /Advanced] "Chemin1" ["Chemin2"...]
Items_Unlocker.exe /Delete [/Normal | /Advanced] "Chemin1" ["Chemin2"...]
Items_Unlocker.exe /Rename [/Normal | /Advanced] "Chemin" "NouveauNom"
Items_Unlocker.exe /Move   [/Normal | /Advanced] "Chemin" "DossierDest"
Items_Unlocker.exe /Copy   [/Normal | /Advanced] "Chemin" "DossierDest"
```

Exemples :

```bash
Items_Unlocker list "C:\Users\me\video.mp4" --json       # qui verrouille quoi ? (JSON)
Items_Unlocker unlock "C:\Users\me\video.mp4"            # libère sans tuer l'app
Items_Unlocker delete --force "C:\temp\stubborn"         # débloque + supprime
```

---

## 🧪 Qualité & tests

```bash
cargo test --release                       # 9 tests d'intégration (verrous réels, unlock, rename, delete…)
cargo clippy --all-targets -- -D warnings  # 0 avertissement
```

Les tests créent de vrais fichiers verrouillés par de vrais processus et vérifient la détection **et** la libération chirurgicale sur votre machine.

## ⚠️ Notes & limites

- **Lecteurs système** : les racines de lecteurs et chemins système critiques sont volontairement refusés (`ErrLocalDrive` / `ErrSystemPath`).
- **Verrous noyau profonds** : une poignée de verrous détenus par des drivers en ring-0 restent hors de portée du user-mode — c'est le prix de la sécurité ; le Mode Forcé couvre la quasi-totalité des cas réels.
- **Élévation** : lancé depuis un compte administrateur, le manifeste `highestAvailable` élève automatiquement l'outil pour voir les processus élevés ; les verrous détectés mais inaccessibles sont listés de façon transparente (« +N processus élevés masqués »).

## 📄 Licence

[MIT](LICENSE) — utilisez, modifiez, redistribuez librement.

<div align="center">
<sub>Items_Unlocker — un débloqueur honnête : du code qu'on peut lire, un binaire qu'on peut compter.</sub><br/>
<sub>⚡️ Crafté avec ♥ &amp; 100 % Rust par <b>Edmond NOUMEGNI &lt;&lt; Hacker Éthique &gt;&gt;</b> · <a href="https://portfolio-nine-jade-22.vercel.app/">portfolio-nine-jade-22.vercel.app</a></sub>
</div>
