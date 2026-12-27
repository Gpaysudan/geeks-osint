pub mod completer;

use crate::config::AppConfig;
use crate::data::{flatten_all, load_dataset};
use crate::modules::{all_modules, find_module, ModuleOption};
use crate::search::{filter_nodes, FilterMode};
use anyhow::Result;
use completer::GeeksCompleter;
use rustyline::Editor;
use std::collections::BTreeMap;

pub fn print_banner(module_count: usize) {
    println!(
        "[1;36m
   ____           _          ___  ____ ___ _   _ _____
  / ___| ___  ___| | _____  / _ \/ ___|_ _| \ | |_   _|
 | |  _ / _ \/ _ \ |/ / __| | | | \___ \| ||  \| | | |
 | |_| |  __/  __/   <\__ \ | |_| |___) | || |\  | | |
  \____|\___|\___|_|\_\___/  \___/|____/___|_| \_| |_|
[0m"
    );
    println!(
        "[1;32m[+] Geeks OSINT Console v{} | Modules: {} | Authorized security research & education only[0m",
        env!("CARGO_PKG_VERSION"),
        module_count
    );
}

pub fn run_console(config: &AppConfig) -> Result<()> {
    let mods = all_modules();
    let module_names: Vec<String> = mods.iter().map(|m| m.name().to_string()).collect();

    print_banner(mods.len());

    let mut rl = Editor::new()?;
    rl.set_helper(Some(GeeksCompleter {
        commands: vec![
            "help".into(),
            "show modules".into(),
            "use ".into(),
            "back".into(),
            "set ".into(),
            "show options".into(),
            "run".into(),
            "search ".into(),
            "favorites".into(),
            "clear".into(),
            "banner".into(),
            "exit".into(),
            "quit".into(),
        ],
        modules: module_names,
    }));

    let mut active_module: Option<String> = None;
    let mut options: BTreeMap<String, String> = BTreeMap::new();
    let mut current_opts_meta: Vec<ModuleOption> = Vec::new();

    loop {
        let prompt = match &active_module {
            Some(m) => format!("geeks-osint({}) > ", m),
            None => "geeks-osint > ".to_string(),
        };

        let line = match rl.readline(&prompt) {
            Ok(l) => l.trim().to_string(),
            Err(_) => break,
        };

        if line.is_empty() {
            continue;
        }
        let _ = rl.add_history_entry(&line);

        let parts: Vec<&str> = line.split_whitespace().collect();
        match parts[0] {
            "exit" | "quit" => break,
            "clear" => {
                print!("[2J[H");
            }
            "banner" => print_banner(mods.len()),
            "help" => {
                println!("Commands: help, show modules, use <module>, back, set <option> <value>, show options, run, search <keyword>, favorites, clear, banner, exit");
                println!("[!] Disclaimer: For authorized security research and education only.");
            }
            "show" if parts.get(1) == Some(&"modules") => {
                for m in &mods {
                    println!("  {:<12} - {}", m.name(), m.description());
                }
            }
            "show" if parts.get(1) == Some(&"options") => {
                if active_module.is_none() {
                    println!("[1;33m[!] Select a module first with: use <module>[0m");
                } else {
                    for o in &current_opts_meta {
                        let val = options.get(o.name).cloned().unwrap_or_else(|| o.value.clone());
                        println!("  {:<12} {:<10} {:<18} {}", o.name, if o.required { "yes" } else { "no" }, val, o.description);
                    }
                }
            }
            "use" => {
                if let Some(name) = parts.get(1) {
                    if let Some(m) = find_module(name) {
                        active_module = Some(m.name().to_string());
                        current_opts_meta = m.default_options();
                        options.clear();
                        for o in &current_opts_meta {
                            options.insert(o.name.to_string(), o.value.clone());
                        }
                        println!("[1;32m[+] Loaded module: {}[0m", m.name());
                    } else {
                        println!("[1;31m[-] Unknown module: {}[0m", name);
                    }
                }
            }
            "back" => {
                active_module = None;
                options.clear();
                current_opts_meta.clear();
            }
            "set" if parts.len() >= 3 => {
                let key = parts[1].to_string();
                let val = parts[2..].join(" ");
                options.insert(key.clone(), val.clone());
                println!("[1;36m[*] {} => {}[0m", key, val);
            }
            "run" => {
                if let Some(name) = &active_module {
                    if let Some(m) = find_module(name) {
                        match m.run(&options) {
                            Ok(rep) => rep.print_colored(),
                            Err(e) => println!("[1;31m[-] Module error: {}[0m", e),
                        }
                    }
                } else {
                    println!("[1;33m[!] No active module. Use: use <module>[0m");
                }
            }
            "search" if parts.len() >= 2 => {
                let q = parts[1..].join(" ");
                if let Ok((root, _)) = load_dataset(config) {
                    let all = flatten_all(&root);
                    let res = filter_nodes(&all, &q, FilterMode::All, &config.favorites);
                    for r in res.iter().take(15) {
                        println!("  • {} ({})", r.node.name, r.node.url.as_deref().unwrap_or("-"));
                    }
                }
            }
            "favorites" => {
                if config.favorites.is_empty() {
                    println!("[1;36m[*] No favorites saved yet.[0m");
                } else {
                    for f in &config.favorites {
                        println!("  ★ {}", f);
                    }
                }
            }
            _ => println!("[1;31m[-] Unknown command. Type 'help'.[0m"),
        }
    }
    Ok(())
}
