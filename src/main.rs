//! `Items_Unlocker` entry point — 100% Pure Rust Windows Unlocker (GUI + CLI).

#![cfg_attr(not(test), windows_subsystem = "windows")]
#![warn(clippy::all, clippy::perf)]

use std::env;

use items_unlocker::cli::{self, Command};
use items_unlocker::gui;

fn main() {
    let raw_args: Vec<String> = env::args().skip(1).collect();

    let parsed = match cli::parse_args(&raw_args) {
        Ok(cmd) => cmd,
        Err(err) => {
            cli::attach_parent_console_if_needed();
            eprintln!("Items_Unlocker error: {err}\nRun `Items_Unlocker --help` for usage.");
            std::process::exit(2);
        }
    };

    match parsed {
        Command::Gui {
            initial_paths,
            lang,
        } => {
            let code = gui::run_gui(initial_paths, lang);
            std::process::exit(code);
        }
        other => {
            cli::attach_parent_console_if_needed();
            let code = cli::run_cli(other);
            std::process::exit(code);
        }
    }
}
