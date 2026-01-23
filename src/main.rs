mod app;
mod mouse;
mod ui;

use clap::Parser;

use crate::mouse::MouseError;

#[derive(Parser)]
#[command(name = "wiggly")]
#[command(version, about = "Prevent screen savers by wiggling your mouse")]
struct Args {
    #[arg(short, long, default_value_t = 75.0)]
    radius: f64,

    #[arg(short, long, default_value_t = 1.5)]
    speed: f64,
}

#[cfg(target_os = "macos")]
fn print_permission_error() {
    println!();
    println!("Error: Permission Denied");
    println!();
    println!("wiggly needs accessibility permissions to move your mouse.");
    println!();
    println!("To grant permission on macOS:");
    println!("  1. Open System Settings > Privacy & Security > Accessibility");
    println!("  2. Click the + button and add your terminal app");
    println!("  3. Restart your terminal and run wiggly again");
    println!();
}

#[cfg(target_os = "linux")]
fn print_permission_error() {
    println!();
    println!("Error: Permission Denied");
    println!();
    println!("wiggly needs accessibility permissions to move your mouse.");
    println!();
    println!("On Linux (X11), make sure libxdo is installed:");
    println!("  Ubuntu/Debian: sudo apt install libxdo-dev");
    println!("  Fedora: sudo dnf install libxdo-devel");
    println!();
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn print_permission_error() {
    println!();
    println!("Error: Permission Denied");
    println!();
    println!("wiggly needs accessibility permissions to move your mouse.");
    println!();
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
