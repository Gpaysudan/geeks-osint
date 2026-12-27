use anyhow::Result;
use clap::{Parser, Subcommand};
use geeks_osint::config::AppConfig;
use geeks_osint::console::run_console;
use geeks_osint::data::{flatten_all, load_dataset, update_dataset};
use geeks_osint::modules::find_module;
use geeks_osint::search::{filter_nodes, FilterMode};
use geeks_osint::tui::run_tui;
use std::collections::BTreeMap;

#[derive(Parser)]
#[command(
    name = "geeks-osint",
    version,
    about = "Geeks OSINT Framework — Console, TUI & Checker Modules (Authorized research & education only)"
)]
struct Cli {
    #[arg(long, global = true)]
    json: bool,

    #[arg(long, global = true)]
    output: Option<String>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Launch interactive msfconsole-like console
    Console,
    /// Launch full-screen TUI explorer
    Tui,
    /// Quick fuzzy search in OSINT Framework tree
    Search { query: String },
    /// Update arf.json from GitHub
    Update,
    /// Open tool directly in browser
    Open { name: String },
    /// List saved favorites
    Favorites,
    /// Show version
    Version,
    /// Email intelligence module
    Email { address: String },
    /// Domain reconnaissance module
    Domain { domain: String },
    /// HTTP security headers audit
    Headers { domain: String },
    /// Suspicious URL analyzer
    Url { target: String },
    /// Concurrent username checker
    Username { name: String },
    /// Password breach check (HIBP k-anonymity)
    Password,
    /// Local file metadata & hash checker
    File { path: String },
    /// Offline phone prefix & links lookup
    Phone { number: String },
}

fn run_module_cli(name: &str, key: &str, val: String, json_out: bool, output_file: Option<String>) -> Result<()> {
    let m = find_module(name).ok_or_else(|| anyhow::anyhow!("Unknown module: {}", name))?;
    let mut opts = BTreeMap::new();
    for o in m.default_options() {
        opts.insert(o.name.to_string(), o.value);
    }
    opts.insert(key.to_string(), val);

    let report = m.run(&opts)?;
    if json_out {
        println!("{}", report.to_json()?);
    } else {
        report.print_colored();
    }

    if let Some(path) = output_file {
        report.save_to_file(&path, json_out)?;
        println!("[+] Report saved to {}", path);
    }
    Ok(())
}

#[cfg(windows)]
fn enable_windows_vt() {
    use std::os::windows::io::AsRawHandle;
    // Best-effort enable Virtual Terminal Processing for CMD / PowerShell
    let _ = std::io::stdout().as_raw_handle();
    if let Ok(mut cmd) = std::process::Command::new("cmd")
        .args(["/C", "rem"])
        .spawn()
    {
        let _ = cmd.wait();
    }
}

#[cfg(not(windows))]
fn enable_windows_vt() {}

fn main() -> Result<()> {
    enable_windows_vt();
    let cli = Cli::parse();
    let mut config = AppConfig::load();

    match cli.command {
        None | Some(Commands::Console) => run_console(&config)?,
        Some(Commands::Tui) => {
            let (root, meta) = load_dataset(&config)?;
            run_tui(root, meta, config)?;
        }
        Some(Commands::Update) => {
            let meta = update_dataset(&mut config)?;
            println!(
                "[+] Updated: {} tools, {} categories ({})",
                meta.total_tools, meta.total_categories, meta.last_updated
            );
        }
        Some(Commands::Search { query }) => {
            let (root, _) = load_dataset(&config)?;
            let all = flatten_all(&root);
            let results = filter_nodes(&all, &query, FilterMode::All, &config.favorites);
            for r in results.iter().take(25) {
                println!("• {} [{}]
  {}", r.node.name, r.category_path, r.node.url.as_deref().unwrap_or("-"));
            }
        }
        Some(Commands::Open { name }) => {
            let (root, _) = load_dataset(&config)?;
            let all = flatten_all(&root);
            if let Some(first) = filter_nodes(&all, &name, FilterMode::All, &config.favorites).first() {
                if let Some(url) = &first.node.url {
                    open::that(url)?;
                }
            }
        }
        Some(Commands::Favorites) => {
            for f in &config.favorites {
                println!("★ {}", f);
            }
        }
        Some(Commands::Version) => {
            println!("geeks-osint v{}", env!("CARGO_PKG_VERSION"));
        }
        Some(Commands::Email { address }) => run_module_cli("email", "target", address, cli.json, cli.output)?,
        Some(Commands::Domain { domain }) => run_module_cli("domain", "target", domain, cli.json, cli.output)?,
        Some(Commands::Headers { domain }) => run_module_cli("headers", "target", domain, cli.json, cli.output)?,
        Some(Commands::Url { target }) => run_module_cli("url", "target", target, cli.json, cli.output)?,
        Some(Commands::Username { name }) => run_module_cli("username", "target", name, cli.json, cli.output)?,
        Some(Commands::Password) => run_module_cli("password", "password", String::new(), cli.json, cli.output)?,
        Some(Commands::File { path }) => run_module_cli("file", "target", path, cli.json, cli.output)?,
        Some(Commands::Phone { number }) => run_module_cli("phone", "target", number, cli.json, cli.output)?,
    }

    Ok(())
}
