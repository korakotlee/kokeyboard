#!/bin/sh
# Uninstall KoKeyboard LaunchAgent and files.

set -u

HOME_DIR="${KOKEYBOARD_HOME:-$HOME}"
PLIST="$HOME_DIR/Library/LaunchAgents/com.korakot.kokeyboard.plist"
APP_DIR="$HOME_DIR/Library/Application Support/KoKeyboard"
LOG_FILE="$HOME_DIR/Library/Logs/KoKeyboard.log"
UID_NUM="$(id -u)"

# Step 1: unload
launchctl bootout "gui/$UID_NUM" "$PLIST" 2>/dev/null || true
echo "[1/4] unload LaunchAgent  PASS"

# Step 2: remove plist
rm -f "$PLIST"
echo "[2/4] remove plist        PASS  -> $PLIST"

# Step 3: remove Application Support folder
rm -rf "$APP_DIR"
echo "[3/4] remove app support  PASS  -> $APP_DIR"

# Step 4: remove log
rm -f "$LOG_FILE"
echo "[4/4] remove log          PASS  -> $LOG_FILE"

echo "Note: macOS keeps the Input Monitoring entry until you remove it manually in System Settings."