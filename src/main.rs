mod app;
mod mouse;
mod strings;
mod ui;

use std::process::Command;

use clap::{Parser, Subcommand};

use crate::mouse::MouseError;
use crate::strings::{
    CLI_ABOUT, ERROR_PERMISSION_DENIED_DESCRIPTION, ERROR_PERMISSION_DENIED_INSTRUCTIONS,
    ERROR_PERMISSION_DENIED_TITLE, INSTALL_SCRIPT_URL, UNINSTALL_COMPLETE, UNINSTALL_FAILED,
    UNINSTALL_NOT_FOUND, UNINSTALL_STARTING, UPDATE_COMPLETE, UPDATE_FAILED, UPDATE_STARTING,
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
#[command(version, about = CLI_ABOUT)]
struct Args {
    #[arg(short, long, default_value_t = 75)]
    radius: i32,

    #[command(subcommand)]
    command: Option<Commands>,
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

fn run_update() {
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

fn run_wiggle(radius: i32) {
    let mut app = match app::App::new(radius) {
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
        None => run_wiggle(args.radius),
    }
}
