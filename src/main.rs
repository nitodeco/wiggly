use std::process::Command;
use std::time::Duration;

use clap::{Parser, Subcommand};

use wiggly::app;
use wiggly::mouse::MouseError;
use wiggly::strings::{
    CLI_ABOUT, CLI_TIMEOUT_HELP, ERROR_PERMISSION_DENIED_DESCRIPTION,
    ERROR_PERMISSION_DENIED_INSTRUCTIONS, ERROR_PERMISSION_DENIED_TITLE, INSTALL_SCRIPT_URL,
    LATEST_RELEASE_URL, UNINSTALL_COMPLETE, UNINSTALL_FAILED, UNINSTALL_NOT_FOUND,
    UNINSTALL_STARTING, UPDATE_CHECK_FAILED, UPDATE_CHECKING, UPDATE_COMPLETE, UPDATE_FAILED,
    UPDATE_STARTING, UPDATE_UP_TO_DATE,
};

#[derive(Subcommand)]
enum Commands {
    #[command(about = "Update wiggly to the latest version")]
    Update,
    #[command(about = "Uninstall wiggly from your system")]
    Uninstall,
}

#[derive(Parser)]
#[command(name = "wiggly")]
#[command(version, about = CLI_ABOUT, disable_version_flag = true)]
struct Args {
    #[arg(
        short = 'v',
        short_alias = 'V',
        long = "version",
        alias = "Version",
        action = clap::ArgAction::Version
    )]
    version: Option<bool>,
    #[arg(short, long, default_value_t = 75)]
    radius: i32,

    #[arg(short, long, value_parser = parse_duration, help = CLI_TIMEOUT_HELP)]
    timeout: Option<Duration>,

    #[command(subcommand)]
    command: Option<Commands>,
}

fn parse_duration(input: &str) -> Result<Duration, String> {
    let normalized_input = input.trim().to_lowercase();

    if let Some(hours_text) = normalized_input.strip_suffix('h') {
        let hours_value: u64 = hours_text
            .parse()
            .map_err(|_| "Invalid number of hours".to_string())?;
        return Ok(Duration::from_secs(hours_value.saturating_mul(3600)));
    }

    if let Some(minutes_text) = normalized_input.strip_suffix('m') {
        let minutes_value: u64 = minutes_text
            .parse()
            .map_err(|_| "Invalid number of minutes".to_string())?;
        return Ok(Duration::from_secs(minutes_value.saturating_mul(60)));
    }

    if let Some(seconds_text) = normalized_input.strip_suffix('s') {
        let seconds_value: u64 = seconds_text
            .parse()
            .map_err(|_| "Invalid number of seconds".to_string())?;
        return Ok(Duration::from_secs(seconds_value));
    }

    let seconds_value: u64 = normalized_input
        .parse()
        .map_err(|_| "Invalid duration format".to_string())?;
    Ok(Duration::from_secs(seconds_value))
}

fn print_permission_error() {
    println!();
    println!("{ERROR_PERMISSION_DENIED_TITLE}");
    println!();
    println!("{ERROR_PERMISSION_DENIED_DESCRIPTION}");
    println!();

    for line in ERROR_PERMISSION_DENIED_INSTRUCTIONS {
        println!("{line}");
    }

    if !ERROR_PERMISSION_DENIED_INSTRUCTIONS.is_empty() {
        println!();
    }
}

fn print_error(err: MouseError) {
    match err {
        MouseError::PermissionDenied => print_permission_error(),
        MouseError::Other(msg) => println!("Error: {msg}"),
    }
}

fn fetch_latest_version() -> Option<String> {
    let output = Command::new("sh")
        .arg("-c")
        .arg(format!("curl -sSL {LATEST_RELEASE_URL}"))
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let response_body = String::from_utf8_lossy(&output.stdout);
    let tag_name_key = "\"tag_name\"";
    let key_index = response_body.find(tag_name_key)?;
    let after_key = &response_body[key_index + tag_name_key.len()..];
    let first_quote_index = after_key.find('"')?;
    let after_first_quote = &after_key[first_quote_index + 1..];
    let second_quote_index = after_first_quote.find('"')?;
    let tag_name = &after_first_quote[..second_quote_index];

    if tag_name.trim().is_empty() {
        None
    } else {
        Some(tag_name.to_string())
    }
}

fn run_update() {
    println!("{UPDATE_CHECKING}");
    let latest_version = fetch_latest_version();
    let current_version = env!("CARGO_PKG_VERSION");

    match latest_version {
        Some(latest_version) => {
            let normalized_latest_version =
                latest_version.trim().trim_start_matches('v').to_string();
            let normalized_current_version = current_version.trim().to_string();

            if normalized_latest_version == normalized_current_version {
                println!("{UPDATE_UP_TO_DATE}");
                return;
            }
        }
        None => {
            println!("{UPDATE_CHECK_FAILED}");
        }
    }

    println!("{UPDATE_STARTING}");

    let result = Command::new("sh")
        .arg("-c")
        .arg(format!("curl -sSL {INSTALL_SCRIPT_URL} | bash"))
        .status();

    match result {
        Ok(status) if status.success() => {
            println!("{UPDATE_COMPLETE}");
        }
        Ok(_) => {
            eprintln!("{UPDATE_FAILED}");
            std::process::exit(1);
        }
        Err(err) => {
            eprintln!("{UPDATE_FAILED}: {err}");
            std::process::exit(1);
        }
    }
}

fn run_uninstall() {
    println!("{UNINSTALL_STARTING}");

    let home_dir = match std::env::var("HOME") {
        Ok(dir) => dir,
        Err(_) => {
            eprintln!("{UNINSTALL_FAILED}: Could not determine home directory");
            std::process::exit(1);
        }
    };

    let binary_path = std::path::PathBuf::from(&home_dir)
        .join(".local")
        .join("bin")
        .join("wiggly");

    if !binary_path.exists() {
        eprintln!("{UNINSTALL_NOT_FOUND} {}", binary_path.display());
        std::process::exit(1);
    }

    match std::fs::remove_file(&binary_path) {
        Ok(()) => {
            println!("{UNINSTALL_COMPLETE}");
        }
        Err(err) => {
            eprintln!("{UNINSTALL_FAILED}: {err}");
            std::process::exit(1);
        }
    }
}

fn run_wiggle(radius: i32, timeout: Option<Duration>) {
    let mut app = match app::App::new(radius, timeout) {
        Ok(app) => app,
        Err(err) => {
            print_error(err);
            std::process::exit(1);
        }
    };

    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        ratatui::restore();
        original_hook(panic);
    }));

    let mut terminal = ratatui::init();
    let result = app.run(&mut terminal);
    ratatui::restore();

    if let Err(err) = result {
        print_error(err);
        std::process::exit(1);
    }
}

fn main() {
    let args = Args::parse();

    match args.command {
        Some(Commands::Update) => run_update(),
        Some(Commands::Uninstall) => run_uninstall(),
        None => run_wiggle(args.radius, args.timeout),
    }
}
