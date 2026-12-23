#!/usr/bin/env bash
set -Eeuo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
SERVICE_NAME="eye-break.service"
SERVICE_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user"
SERVICE_PATH="$SERVICE_DIR/$SERVICE_NAME"
BINARY_PATH="$SCRIPT_DIR/target/release/eye_break"

current_step="starting install"

on_error() {
    local exit_code=$?
    local line_number=${BASH_LINENO[0]:-unknown}
    echo
    echo "Install failed."
    echo "Step: $current_step"
    echo "Line: $line_number"
    echo "Exit code: $exit_code"
    echo "The install was cancelled. No further steps were run."
    exit "$exit_code"
}

trap on_error ERR

run_step() {
    current_step="$1"
    shift
    echo "==> $current_step"
    "$@"
}

require_command() {
    local command_name="$1"
    local help_text="$2"
    if ! command -v "$command_name" >/dev/null 2>&1; then
        echo "Install failed."
        echo "Step: checking requirements"
        echo "Missing required command: $command_name"
        echo "$help_text"
        echo "The install was cancelled."
        exit 1
    fi
}

echo "Eye break installer"
echo "Source directory: $SCRIPT_DIR"
echo

require_command cargo "Install Rust and Cargo, then run this script again."
require_command systemctl "systemctl is required to install the user service."

if [[ ! -f "$SCRIPT_DIR/Cargo.toml" ]]; then
    echo "Install failed."
    echo "Step: checking requirements"
    echo "Cargo.toml was not found in $SCRIPT_DIR"
    echo "Run install.sh from the eye-break source directory."
    echo "The install was cancelled."
    exit 1
fi

run_step "Building release binary" cargo build --release --manifest-path "$SCRIPT_DIR/Cargo.toml"

if [[ ! -x "$BINARY_PATH" ]]; then
    echo "Install failed."
    echo "Step: verifying build output"
    echo "Expected executable was not found: $BINARY_PATH"
    echo "The install was cancelled."
    exit 1
fi

run_step "Creating systemd user directory" mkdir -p "$SERVICE_DIR"

current_step="writing systemd user service"
echo "==> $current_step"
cat > "$SERVICE_PATH" <<EOF
[Unit]
Description=MikuNightly's eye break reminder in rust, enjoy!
After=graphical-session.target
StartLimitIntervalSec=0

[Service]
Type=simple
ExecStart=$BINARY_PATH
WorkingDirectory=$SCRIPT_DIR
Restart=always
RestartSec=10s
SyslogIdentifier=eye-break

[Install]
WantedBy=default.target
EOF

run_step "Reloading systemd user services" systemctl --user daemon-reload
run_step "Enabling and starting eye-break.service" systemctl --user enable --now "$SERVICE_NAME"

echo
echo "Install complete."
echo "Service: $SERVICE_PATH"
echo "Binary:  $BINARY_PATH"
echo
echo "Useful commands:"
echo "  systemctl --user status $SERVICE_NAME"
echo "  journalctl --user -u $SERVICE_NAME -f"
echo "  systemctl --user disable --now $SERVICE_NAME"
