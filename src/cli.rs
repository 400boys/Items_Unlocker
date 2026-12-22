//! Dual-mode CLI parser & formatter:
//!   - Modern subcommands (`list`, `unlock`, `delete`, `rename`, `move`, `copy`, `shell`, `gui`, `help`)
//!   - Backwards-compatible IObit Unlocker syntax (`/None`, `/Delete`, `/Rename`, `/Move`, `/Copy`, `/Normal`, `/Advanced`, `/Menu`)

use std::path::PathBuf;

use crate::i18n::{Lang, TextKey};
use crate::win::ffi;
use crate::win::fs_ops::{self, Action, OpItemResult};
use crate::win::handles::{TargetLockReport, scan_locks};
use crate::win::shell;
use crate::win::unlocker::UnlockMode;

/// Parsed command ready for execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Gui {
        initial_paths: Vec<PathBuf>,
        lang: Option<Lang>,
    },
    List {
        paths: Vec<PathBuf>,
        json: bool,
        lang: Lang,
    },
    Action {
        action: Action,
        mode: UnlockMode,
        paths: Vec<PathBuf>,
        json: bool,
        lang: Lang,
    },
    Shell {
        op: ShellOp,
        lang: Lang,
    },
    Help {
        lang: Lang,
    },
    Version,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShellOp {
    Install,
    Uninstall,
    Status,
}

/// Parses command-line arguments (excluding `argv[0]`).
pub fn parse_args<S: AsRef<str>>(args: &[S]) -> Result<Command, String> {
    let detected_lang = Lang::detect();

    if args.is_empty() {
        return Ok(Command::Gui {
            initial_paths: Vec::new(),
            lang: None,
        });
    }

    let list: Vec<&str> = args.iter().map(AsRef::as_ref).collect();
    let first = list[0].to_ascii_lowercase();

    // Check legacy IObit Unlocker slash-command syntax first:
    //   /None | /Delete | /Rename | /Move | /Copy | /Menu
    if matches!(
        first.as_str(),
        "/none" | "/delete" | "/rename" | "/move" | "/copy" | "/menu"
    ) {
        return parse_legacy_iobit(&list, detected_lang);
    }

    let mut lang_override: Option<Lang> = None;
    let mut json = false;
    let mut force = false;
    let mut reboot_delete = false;
    let mut positional: Vec<String> = Vec::new();
    let mut subcommand: Option<String> = None;

    for &arg in &list {
        let low = arg.to_ascii_lowercase();
        match low.as_str() {
            "-h" | "--help" | "/?" | "/h" => {
                return Ok(Command::Help {
                    lang: lang_override.unwrap_or(detected_lang),
                });
            }
            "-v" | "--version" => return Ok(Command::Version),
            "--json" => json = true,
            "-f" | "--force" | "--forced" => force = true,
            "--reboot-delete" => reboot_delete = true,
            "--lang=fr" => lang_override = Some(Lang::Fr),
            "--lang=en" => lang_override = Some(Lang::En),
            "--lang" => {
                // Handled in loop below if next arg is fr/en
                if let Some(next) = list.iter().skip(1).find(|a| Lang::parse(a).is_some()) {
                    lang_override = Lang::parse(next);
                }
            }
            _ => {
                if subcommand.is_none() && !arg.starts_with('-') && !arg.starts_with('/') {
                    if let Some(cmd_name) = match_subcommand(&low) {
                        subcommand = Some(cmd_name.to_string());
                        continue;
                    }
                    // First non-flag arg is an existing path -> open GUI with dropped paths
                    if std::path::Path::new(arg).exists() {
                        let mut paths = vec![PathBuf::from(arg)];
                        for &rest in &list[1..] {
                            paths.push(PathBuf::from(rest));
                        }
                        return Ok(Command::Gui {
                            initial_paths: paths,
                            lang: lang_override,
                        });
                    }
                }
                if Lang::parse(arg).is_some()
                    && list.iter().any(|a| a.eq_ignore_ascii_case("--lang"))
                {
                    continue;
                }
                positional.push(arg.to_string());
            }
        }
    }

    let lang = lang_override.unwrap_or(detected_lang);

    let Some(cmd) = subcommand else {
        return Ok(Command::Gui {
            initial_paths: positional.into_iter().map(PathBuf::from).collect(),
            lang: lang_override,
        });
    };

    match cmd.as_str() {
        "help" => Ok(Command::Help { lang }),
        "version" => Ok(Command::Version),
        "gui" => Ok(Command::Gui {
            initial_paths: positional.into_iter().map(PathBuf::from).collect(),
            lang: lang_override,
        }),
        "list" | "scan" => {
            if positional.is_empty() {
                return Err("Missing target path(s) for `list`.".to_string());
            }
            Ok(Command::List {
                paths: positional.into_iter().map(PathBuf::from).collect(),
                json,
                lang,
            })
        }
        "unlock" => {
            if positional.is_empty() {
                return Err("Missing target path(s) for `unlock`.".to_string());
            }
            Ok(Command::Action {
                action: Action::UnlockOnly,
                mode: if force {
                    UnlockMode::Forced
                } else {
                    UnlockMode::Normal
                },
                paths: positional.into_iter().map(PathBuf::from).collect(),
                json,
                lang,
            })
        }
        "delete" | "rm" => {
            if positional.is_empty() {
                return Err("Missing target path(s) for `delete`.".to_string());
            }
            Ok(Command::Action {
                action: Action::Delete {
                    schedule_reboot_if_locked: reboot_delete,
                },
                mode: if force {
                    UnlockMode::Forced
                } else {
                    UnlockMode::Normal
                },
                paths: positional.into_iter().map(PathBuf::from).collect(),
                json,
                lang,
            })
        }
        "rename" => {
            if positional.len() < 2 {
                return Err("Usage: Items_Unlocker rename [--force] <path> <new_name>".to_string());
            }
            Ok(Command::Action {
                action: Action::Rename {
                    new_name: positional[1].clone(),
                },
                mode: if force {
                    UnlockMode::Forced
                } else {
                    UnlockMode::Normal
                },
                paths: vec![PathBuf::from(&positional[0])],
                json,
                lang,
            })
        }
        "move" | "mv" => {
            if positional.len() < 2 {
                return Err("Usage: Items_Unlocker move [--force] <dest_dir> <path...>".to_string());
            }
            Ok(Command::Action {
                action: Action::Move {
                    dest_dir: PathBuf::from(&positional[0]),
                },
                mode: if force {
                    UnlockMode::Forced
                } else {
                    UnlockMode::Normal
                },
                paths: positional[1..].iter().map(PathBuf::from).collect(),
                json,
                lang,
            })
        }
        "copy" | "cp" => {
            if positional.len() < 2 {
                return Err("Usage: Items_Unlocker copy [--force] <dest_dir> <path...>".to_string());
            }
            Ok(Command::Action {
                action: Action::Copy {
                    dest_dir: PathBuf::from(&positional[0]),
                },
                mode: if force {
                    UnlockMode::Forced
                } else {
                    UnlockMode::Normal
                },
                paths: positional[1..].iter().map(PathBuf::from).collect(),
                json,
                lang,
            })
        }
        "shell" => {
            let sub = positional.first().map(|s| s.to_ascii_lowercase());
            let op = match sub.as_deref() {
                Some("install" | "add" | "register") => ShellOp::Install,
                Some("uninstall" | "remove" | "unregister") => ShellOp::Uninstall,
                Some("status") | None => ShellOp::Status,
                Some(other) => return Err(format!("Unknown shell operation: '{other}' (use install | uninstall | status)")),
            };
            Ok(Command::Shell { op, lang })
        }
        _ => Err(format!("Unknown command: '{cmd}'")),
    }
}

fn match_subcommand(low: &str) -> Option<&'static str> {
    match low {
        "list" => Some("list"),
        "scan" => Some("scan"),
        "unlock" => Some("unlock"),
        "delete" => Some("delete"),
        "rm" => Some("rm"),
        "rename" => Some("rename"),
        "move" => Some("move"),
        "mv" => Some("mv"),
        "copy" => Some("copy"),
        "cp" => Some("cp"),
        "shell" => Some("shell"),
        "gui" => Some("gui"),
        "help" => Some("help"),
        "version" => Some("version"),
        _ => None,
    }
}

fn parse_legacy_iobit(list: &[&str], lang: Lang) -> Result<Command, String> {
    let first = list[0].to_ascii_lowercase();
    if first == "/menu" {
        return Ok(Command::Shell {
            op: ShellOp::Install,
            lang,
        });
    }

    let mut mode = UnlockMode::Normal;
    let mut rest: Vec<String> = Vec::new();

    for &arg in &list[1..] {
        match arg.to_ascii_lowercase().as_str() {
            "/normal" => mode = UnlockMode::Normal,
            "/advanced" | "/forced" => mode = UnlockMode::Forced,
            _ => rest.push(arg.to_string()),
        }
    }

    if rest.is_empty() {
        return Err("Missing target object path(s) after legacy command switch.".to_string());
    }

    let action = match first.as_str() {
        "/none" => Action::UnlockOnly,
        "/delete" => Action::Delete {
            schedule_reboot_if_locked: false,
        },
        "/rename" => {
            if rest.len() < 2 {
                return Err("Usage: /Rename [/Normal|/Advanced] \"Path\" \"NewName\"".to_string());
            }
            let new_name = rest[1].clone();
            rest.truncate(1);
            Action::Rename { new_name }
        }
        "/move" => {
            if rest.len() < 2 {
                return Err("Usage: /Move [/Normal|/Advanced] \"Path\" \"DestDir\"".to_string());
            }
            let dest_dir = PathBuf::from(rest.pop().expect("checked len >= 2"));
            Action::Move { dest_dir }
        }
        "/copy" => {
            if rest.len() < 2 {
                return Err("Usage: /Copy [/Normal|/Advanced] \"Path\" \"DestDir\"".to_string());
            }
            let dest_dir = PathBuf::from(rest.pop().expect("checked len >= 2"));
            Action::Copy { dest_dir }
        }
        _ => unreachable!(),
    };

    Ok(Command::Action {
        action,
        mode,
        paths: rest.into_iter().map(PathBuf::from).collect(),
        json: false,
        lang,
    })
}

/// Executes a parsed CLI command and returns the process exit code.
#[must_use]
pub fn run_cli(cmd: Command) -> i32 {
    match cmd {
        Command::Help { lang } => {
            print_help(lang);
            0
        }
        Command::Version => {
            println!("Items_Unlocker v{}", env!("CARGO_PKG_VERSION"));
            println!(
                "⚡️ Crafted by Edmond NOUMEGNI << Hacker Éthique >> — https://portfolio-nine-jade-22.vercel.app/"
            );
            0
        }
        Command::Shell { op, lang } => match op {
            ShellOp::Install => match shell::install_context_menu() {
                Ok(()) => {
                    println!("{}", lang.tr(TextKey::ShellInstalled));
                    0
                }
                Err(e) => {
                    eprintln!("Failed to install context menu: {e}");
                    1
                }
            },
            ShellOp::Uninstall => match shell::uninstall_context_menu() {
                Ok(()) => {
                    println!("{}", lang.tr(TextKey::ShellUninstalled));
                    0
                }
                Err(e) => {
                    eprintln!("Failed to uninstall context menu: {e}");
                    1
                }
            },
            ShellOp::Status => {
                let installed = shell::is_context_menu_installed();
                println!(
                    "Explorer context menu: {}",
                    if installed { "INSTALLED" } else { "NOT INSTALLED" }
                );
                i32::from(!installed)
            }
        },
        Command::List { paths, json, .. } => {
            let reports = scan_locks(&paths);
            if json {
                println!("{}", reports_to_json(&reports));
            } else {
                print_lock_reports(&reports);
            }
            0
        }
        Command::Action {
            action,
            mode,
            paths,
            json,
            lang,
        } => {
            let results = fs_ops::execute_action(&paths, &action, mode);
            let all_ok = results.iter().all(|r| r.action_succeeded);
            if json {
                println!("{}", op_results_to_json(&results));
            } else {
                print_op_results(&results, lang);
            }
            if all_ok { 0 } else { 1 }
        }
        Command::Gui { .. } => 0,
    }
}

fn print_help(lang: Lang) {
    if lang == Lang::Fr {
        println!(
            r#"Items_Unlocker v{} — Outil de déblocage de fichiers/dossiers 100 % Pure Rust (0 dépendance)

USAGE MODERNE :
  Items_Unlocker.exe                                       Ouvre l'interface graphique
  Items_Unlocker.exe gui [chemins...]                      Ouvre l'interface avec des éléments
  Items_Unlocker.exe list [--json] <chemins...>            Liste les processus verrouillants
  Items_Unlocker.exe unlock [--force] [--json] <chemins...>  Débloque sans modifier
  Items_Unlocker.exe delete [--force] [--reboot-delete] [--json] <chemins...>
  Items_Unlocker.exe rename [--force] [--json] <chemin> <nouveau_nom>
  Items_Unlocker.exe move   [--force] [--json] <dossier_dest> <chemins...>
  Items_Unlocker.exe copy   [--force] [--json] <dossier_dest> <chemins...>
  Items_Unlocker.exe shell  install | uninstall | status   Gère le menu contextuel Explorateur

COMPATIBILITÉ ANCIENNE SYNTAXE :
  Items_Unlocker.exe /None   [/Normal | /Advanced] "Chemin1" ["Chemin2"...]
  Items_Unlocker.exe /Delete [/Normal | /Advanced] "Chemin1" ["Chemin2"...]
  Items_Unlocker.exe /Rename [/Normal | /Advanced] "Chemin" "NouveauNom"
  Items_Unlocker.exe /Move   [/Normal | /Advanced] "Chemin" "DossierDest"
  Items_Unlocker.exe /Copy   [/Normal | /Advanced] "Chemin" "DossierDest"

OPTIONS :
  -f, --force         Mode forcé (termine les processus récalcitrants non critiques)
      --reboot-delete Planifie la suppression au redémarrage si un verrou noyau résiste
      --json          Sortie structurée au format JSON
      --lang fr|en    Force la langue d'affichage (auto-détectée par défaut)
  -h, --help          Affiche cette aide
  -v, --version       Affiche la version

AUTEUR :
  ⚡️ Crafté par Edmond NOUMEGNI << Hacker Éthique >> — https://portfolio-nine-jade-22.vercel.app/"#,
            env!("CARGO_PKG_VERSION")
        );
    } else {
        println!(
            r#"Items_Unlocker v{} — 100% Pure Rust Windows File & Folder Unlocker (0 external dependencies)

MODERN USAGE :
  Items_Unlocker.exe                                       Launch graphical interface
  Items_Unlocker.exe gui [paths...]                        Launch GUI with initial targets
  Items_Unlocker.exe list [--json] <paths...>              Inspect processes locking target paths
  Items_Unlocker.exe unlock [--force] [--json] <paths...>    Release locks without modifying items
  Items_Unlocker.exe delete [--force] [--reboot-delete] [--json] <paths...>
  Items_Unlocker.exe rename [--force] [--json] <path> <new_name>
  Items_Unlocker.exe move   [--force] [--json] <dest_dir> <paths...>
  Items_Unlocker.exe copy   [--force] [--json] <dest_dir> <paths...>
  Items_Unlocker.exe shell  install | uninstall | status   Manage Explorer right-click context menu

LEGACY COMPATIBLE SYNTAX :
  Items_Unlocker.exe /None   [/Normal | /Advanced] "Path1" ["Path2"...]
  Items_Unlocker.exe /Delete [/Normal | /Advanced] "Path1" ["Path2"...]
  Items_Unlocker.exe /Rename [/Normal | /Advanced] "Path" "NewName"
  Items_Unlocker.exe /Move   [/Normal | /Advanced] "Path" "DestDir"
  Items_Unlocker.exe /Copy   [/Normal | /Advanced] "Path" "DestDir"

OPTIONS :
  -f, --force         Forced Mode (terminates stubborn non-critical locking processes)
      --reboot-delete Schedule deletion at next Windows reboot if a kernel lock persists
      --json          Machine-readable JSON output
      --lang fr|en    Override display language (auto-detected by default)
  -h, --help          Show this help
  -v, --version       Show version

AUTHOR :
  ⚡️ Crafted by Edmond NOUMEGNI << Hacker Éthique >> — https://portfolio-nine-jade-22.vercel.app/"#,
            env!("CARGO_PKG_VERSION")
        );
    }
}

fn print_lock_reports(reports: &[TargetLockReport]) {
    if reports.is_empty() {
        println!("No targets specified.");
        return;
    }
    for rep in reports {
        let kind = if rep.is_dir { "DIR " } else { "FILE" };
        println!("[{kind}] {}", rep.target_path.display());
        if !rep.exists {
            println!("  ! Path does not exist");
            continue;
        }
        if rep.locks.is_empty() {
            println!("  Status: Not locked");
        } else {
            println!("  Status: Locked ({} process(es))", rep.locks.len());
            for lock in &rep.locks {
                let img = lock
                    .image_path
                    .as_ref()
                    .map_or_else(|| "-".to_string(), |p| p.display().to_string());
                println!(
                    "    - PID {:<6} {:<24} [{}] {} | {}",
                    lock.pid,
                    lock.process_name,
                    lock.kinds
                        .iter()
                        .map(|k| k.as_str())
                        .collect::<Vec<_>>()
                        .join("+"),
                    lock.detail,
                    img
                );
            }
        }
    }
}

fn print_op_results(results: &[OpItemResult], lang: Lang) {
    let mut ok_count = 0usize;
    for r in results {
        if r.action_succeeded {
            ok_count += 1;
            println!("[OK]   {} -> {}", r.source.display(), r.message);
        } else {
            println!("[FAIL] {} -> {}", r.source.display(), r.message);
        }
    }
    if ok_count == results.len() && !results.is_empty() {
        println!("\n{}", lang.tr(TextKey::OpSuccess));
    } else if ok_count > 0 {
        println!("\n{}", lang.tr(TextKey::OpPartial));
    } else {
        println!("\n{}", lang.tr(TextKey::OpFailed));
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                use core::fmt::Write as _;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn reports_to_json(reports: &[TargetLockReport]) -> String {
    let mut out = String::from("[\n");
    for (i, rep) in reports.iter().enumerate() {
        if i > 0 {
            out.push_str(",\n");
        }
        out.push_str("  {\n    \"path\": ");
        out.push_str(&json_escape(&rep.target_path.to_string_lossy()));
        out.push_str(",\n    \"is_dir\": ");
        out.push_str(if rep.is_dir { "true" } else { "false" });
        out.push_str(",\n    \"exists\": ");
        out.push_str(if rep.exists { "true" } else { "false" });
        out.push_str(",\n    \"locked\": ");
        out.push_str(if rep.is_locked() { "true" } else { "false" });
        out.push_str(",\n    \"locks\": [");
        for (j, l) in rep.locks.iter().enumerate() {
            if j > 0 {
                out.push(',');
            }
            out.push_str("\n      {\"pid\": ");
            out.push_str(&crate::win::fast_u32_string(l.pid));
            out.push_str(", \"name\": ");
            out.push_str(&json_escape(&l.process_name));
            out.push_str(", \"image_path\": ");
            out.push_str(&json_escape(
                &l.image_path
                    .as_ref()
                    .map_or_else(String::new, |p| p.to_string_lossy().into_owned()),
            ));
            out.push_str(", \"handles\": ");
            out.push_str(&crate::win::fast_usize_string(l.handle_count));
            out.push_str(", \"access_mask\": ");
            out.push_str(&json_escape(&crate::win::format_hex_u32(l.access_mask)));
            out.push_str(", \"detail\": ");
            out.push_str(&json_escape(&l.detail));
            out.push('}');
        }
        if !rep.locks.is_empty() {
            out.push_str("\n    ");
        }
        out.push_str("]\n  }");
    }
    out.push_str("\n]");
    out
}

fn op_results_to_json(results: &[OpItemResult]) -> String {
    let mut out = String::from("[\n");
    for (i, r) in results.iter().enumerate() {
        if i > 0 {
            out.push_str(",\n");
        }
        out.push_str("  {\"source\": ");
        out.push_str(&json_escape(&r.source.to_string_lossy()));
        out.push_str(", \"destination\": ");
        out.push_str(&json_escape(
            &r.destination
                .as_ref()
                .map_or_else(String::new, |p| p.to_string_lossy().into_owned()),
        ));
        out.push_str(", \"unlocked\": ");
        out.push_str(if r.unlocked { "true" } else { "false" });
        out.push_str(", \"handles_closed\": ");
        out.push_str(&crate::win::fast_usize_string(r.handles_closed));
        out.push_str(", \"action_succeeded\": ");
        out.push_str(if r.action_succeeded { "true" } else { "false" });
        out.push_str(", \"reboot_scheduled\": ");
        out.push_str(if r.reboot_scheduled { "true" } else { "false" });
        out.push_str(", \"message\": ");
        out.push_str(&json_escape(&r.message));
        out.push('}');
    }
    out.push_str("\n]");
    out
}

/// Attaches to parent console when invoked from a terminal under `windows_subsystem = "windows"`.
pub fn attach_parent_console_if_needed() {
    const ATTACH_PARENT_PROCESS: u32 = 0xFFFF_FFFF;
    // Only attach if stdout isn't already redirected to a pipe/file.
    let h_out = unsafe { ffi::GetStdHandle(0xFFFF_FFF5u32) };
    let mut mode: u32 = 0;
    if (h_out.is_null() || h_out == ffi::INVALID_HANDLE_VALUE)
        || unsafe { ffi::GetConsoleMode(h_out, &mut mode) } == 0
    {
        unsafe {
            let _ = ffi::AttachConsole(ATTACH_PARENT_PROCESS);
        }
    }
    let _ = ffi::enable_console_vt();
}
