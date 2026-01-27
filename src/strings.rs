pub const CLI_ABOUT: &str = "Prevent screen savers by wiggling your mouse";
pub const CLI_TIMEOUT_HELP: &str = "Auto-exit after duration (e.g., 30s, 5m, 1h)";

pub const ERROR_PERMISSION_DENIED: &str = "Permission denied";
pub const ERROR_PERMISSION_DENIED_TITLE: &str = "Error: Permission Denied";
pub const ERROR_PERMISSION_DENIED_DESCRIPTION: &str =
    "wiggly needs accessibility permissions to move your mouse.";

#[cfg(target_os = "macos")]
pub const ERROR_PERMISSION_DENIED_INSTRUCTIONS: &[&str] = &[
    "To grant permission on macOS:",
    "  1. Open System Settings > Privacy & Security > Accessibility",
    "  2. Click the + button and add your terminal app",
    "  3. Restart your terminal and run wiggly again",
];

#[cfg(target_os = "linux")]
pub const ERROR_PERMISSION_DENIED_INSTRUCTIONS: &[&str] = &[
    "On Linux (X11), make sure libxdo is installed:",
    "  Ubuntu/Debian: sudo apt install libxdo-dev",
    "  Fedora: sudo dnf install libxdo-devel",
];

#[cfg(target_os = "windows")]
pub const ERROR_PERMISSION_DENIED_INSTRUCTIONS: &[&str] = &[
    "On Windows, try running your terminal as Administrator,",
    "or check that no other application is blocking mouse input.",
];

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
pub const ERROR_PERMISSION_DENIED_INSTRUCTIONS: &[&str] = &[];

pub const UI_TITLE: &str = "✿ wiggly ✿";
pub const UI_QUIT_INSTRUCTION: &str = "Press 'q' to quit";
pub const UI_STATUS_WIGGLING: &str = "Wiggling your mouse...";
pub const UI_TIME_REMAINING_LABEL: &str = "Time remaining:";

pub const INSTALL_SCRIPT_URL: &str =
    "https://raw.githubusercontent.com/nitodeco/wiggly/main/install.sh";
pub const LATEST_RELEASE_URL: &str = "https://api.github.com/repos/nitodeco/wiggly/releases/latest";
pub const UPDATE_CHECKING: &str = "Checking for updates...";
pub const UPDATE_STARTING: &str = "Updating wiggly...";
pub const UPDATE_UP_TO_DATE: &str = "wiggly is already up to date.";
pub const UPDATE_CHECK_FAILED: &str = "Update check failed, continuing update...";
pub const UPDATE_COMPLETE: &str = "Update complete!";
pub const UPDATE_FAILED: &str = "Update failed";

pub const UNINSTALL_STARTING: &str = "Uninstalling wiggly...";
pub const UNINSTALL_COMPLETE: &str = "wiggly has been uninstalled successfully!";
pub const UNINSTALL_FAILED: &str = "Uninstall failed";
pub const UNINSTALL_NOT_FOUND: &str = "wiggly binary not found at";
