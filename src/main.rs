mod app;
mod mouse;
mod strings;
mod ui;

use clap::Parser;

use crate::mouse::MouseError;
use crate::strings::{
    CLI_ABOUT, ERROR_PERMISSION_DENIED_DESCRIPTION, ERROR_PERMISSION_DENIED_INSTRUCTIONS,
    ERROR_PERMISSION_DENIED_TITLE,
};

#[derive(Parser)]
#[command(name = "wiggly")]
#[command(version, about = CLI_ABOUT)]
struct Args {
    #[arg(short, long, default_value_t = 75.0)]
    radius: f64,

    #[arg(short, long, default_value_t = 1.5)]
    speed: f64,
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

fn main() {
    let args = Args::parse();

    let mut app = match app::App::new(args.radius, args.speed) {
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
