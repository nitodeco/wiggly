# wiggly

Prevent screen savers and lock screens by wiggling your mouse.

**Install with curl:**

```bash
curl -sSL https://raw.githubusercontent.com/nitodeco/wiggly/main/install.sh | bash
```

**Install with PowerShell (Windows):**

```powershell
irm https://raw.githubusercontent.com/nitodeco/wiggly/main/install.ps1 | iex
```

## Usage

```bash
wiggly [OPTIONS]
```

| Option | Default | Description |
|--------|---------|-------------|
| `-r, --radius <VALUE>` | `75` | Radius of the wiggle movement in pixels |

Press `q` to quit, or move your mouse manually to exit.

## Alternative Installation

### With Cargo

```bash
cargo install --git https://github.com/nitodeco/wiggly.git
```

### From Source

```bash
git clone https://github.com/nitodeco/wiggly.git
cd wiggly
cargo build --release
```

The binary will be at `target/release/wiggly`.

## Platform Notes

### macOS

Requires Accessibility permissions. On first run, grant permission in:

**System Settings → Privacy & Security → Accessibility**

Add your terminal app, then restart the terminal.

### Linux

Requires `libxdo` for X11:

- **Ubuntu/Debian:** `sudo apt install libxdo-dev`
- **Fedora:** `sudo dnf install libxdo-devel`

### Windows

No additional dependencies are required. If you see permission errors, try running your terminal as Administrator.

## Development

### Prerequisites

- [Rust](https://rustup.rs/)
- [Lefthook](https://github.com/evilmartians/lefthook) - Git hooks manager
- [Cocogitto](https://github.com/cocogitto/cocogitto) - Conventional commits tooling

### Setup

Install git hooks:

```bash
lefthook install
cog install-hook --all
```

### Pre-commit Checks

The following checks run automatically on commit:

- `cargo fmt --check` - Code formatting
- `cargo clippy -- -D warnings` - Linting
- `cargo check` - Compilation check
- Conventional commit message validation

## Contributing

Thank you for your interest in contributing! Please see [CONTRIBUTING.md](CONTRIBUTING.md) for details.

## License

MIT License. See [LICENSE](LICENSE) for details.
