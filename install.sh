#!/usr/bin/env bash
#
# Wiggly Installer
# ================
# This script downloads and installs the latest release of wiggly.
#
# Usage:
#   curl -sSL https://raw.githubusercontent.com/nitodeco/wiggly/main/install.sh | bash
#
# What it does:
#   1. Detects your OS (macOS or Linux) and CPU architecture (Intel or ARM)
#   2. Fetches the latest release version from GitHub
#   3. Downloads the correct pre-built binary for your platform
#   4. Installs it to ~/.local/bin
#   5. Adds ~/.local/bin to your PATH if needed
#
# Supported platforms:
#   - macOS (Intel x86_64)
#   - macOS (Apple Silicon arm64)
#   - Linux (x86_64)
#

set -euo pipefail

REPO="nitodeco/wiggly"
INSTALL_DIR="${HOME}/.local/bin"

# Determines which binary to download based on OS and CPU architecture
detect_platform() {
    local os arch target

    os=$(uname -s)
    arch=$(uname -m)

    case "${os}" in
        Darwin)
            case "${arch}" in
                x86_64) target="x86_64-apple-darwin" ;;
                arm64) target="aarch64-apple-darwin" ;;
                *) echo "Unsupported architecture: ${arch}" >&2; exit 1 ;;
            esac
            ;;
        Linux)
            case "${arch}" in
                x86_64) target="x86_64-unknown-linux-gnu" ;;
                *) echo "Unsupported architecture: ${arch}" >&2; exit 1 ;;
            esac
            ;;
        *)
            echo "Unsupported OS: ${os}" >&2
            exit 1
            ;;
    esac

    echo "${target}"
}

# Queries GitHub API to find the most recent release tag (e.g., "v0.1.0")
get_latest_version() {
    curl -sS "https://api.github.com/repos/${REPO}/releases/latest" | \
        grep '"tag_name":' | \
        sed -E 's/.*"([^"]+)".*/\1/'
}

# Adds ~/.local/bin to PATH in the user's shell config file
configure_path() {
    local shell_name config_file path_line

    shell_name=$(basename "${SHELL}")

    case "${shell_name}" in
        bash)
            config_file="${HOME}/.bashrc"
            path_line="export PATH=\"\${HOME}/.local/bin:\${PATH}\""
            ;;
        zsh)
            config_file="${HOME}/.zshrc"
            path_line="export PATH=\"\${HOME}/.local/bin:\${PATH}\""
            ;;
        fish)
            config_file="${HOME}/.config/fish/config.fish"
            path_line="fish_add_path ${HOME}/.local/bin"
            ;;
        *)
            echo "Unknown shell: ${shell_name}. Please add ${INSTALL_DIR} to your PATH manually."
            return
            ;;
    esac

    # Check if PATH line already exists in config
    if [[ -f "${config_file}" ]] && grep -q ".local/bin" "${config_file}"; then
        echo "PATH already configured in ${config_file}"
        return
    fi

    # Create config file if it doesn't exist (mainly for fish)
    mkdir -p "$(dirname "${config_file}")"

    echo "" >> "${config_file}"
    echo "# Added by wiggly installer" >> "${config_file}"
    echo "${path_line}" >> "${config_file}"

    echo "Added ${INSTALL_DIR} to PATH in ${config_file}"
    echo "Run 'source ${config_file}' or restart your shell to use wiggly"
}

main() {
    local target version download_url temp_dir

    # Step 1: Detect platform
    echo "Detecting platform..."
    target=$(detect_platform)
    echo "Platform: ${target}"

    # Step 2: Get latest version from GitHub
    echo "Fetching latest version..."
    version=$(get_latest_version)
    if [[ -z "${version}" ]]; then
        echo "Failed to fetch latest version" >&2
        exit 1
    fi
    echo "Version: ${version}"

    # Step 3: Download and extract the binary
    download_url="https://github.com/${REPO}/releases/download/${version}/wiggly-${target}.tar.gz"

    echo "Downloading wiggly..."
    temp_dir=$(mktemp -d)
    trap 'rm -rf "${temp_dir}"' EXIT  # Clean up temp directory on exit

    curl -sSL "${download_url}" | tar -xz -C "${temp_dir}"

    # Step 4: Install to ~/.local/bin
    echo "Installing to ${INSTALL_DIR}..."
    mkdir -p "${INSTALL_DIR}"
    mv "${temp_dir}/wiggly" "${INSTALL_DIR}/wiggly"
    chmod +x "${INSTALL_DIR}/wiggly"

    # Step 5: Configure PATH if needed
    if [[ ":${PATH}:" != *":${INSTALL_DIR}:"* ]]; then
        configure_path
    fi

    echo ""
    echo "wiggly ${version} installed successfully!"
}

main
