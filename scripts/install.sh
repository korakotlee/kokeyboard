#!/bin/sh
# Install KoKeyboard as a per-user LaunchAgent.

set -u

PROJECT_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
HOME_DIR="${KOKEYBOARD_HOME:-$HOME}"

APP_DIR="$HOME_DIR/Library/Application Support/KoKeyboard"
LOG_DIR="$HOME_DIR/Library/Logs"
LAUNCHAGENTS_DIR="$HOME_DIR/Library/LaunchAgents"
PLIST="$LAUNCHAGENTS_DIR/com.korakot.kokeyboard.plist"
BINARY="$APP_DIR/kokeyboard"
UID_NUM="$(id -u)"

fail() {
    echo "FAIL: $1"
    exit 1
}

# Step 1: build
if (cd "$PROJECT_ROOT" && cargo build --release); then
    echo "[1/6] build release       PASS"
else
    fail "build release"
fi

# Step 2: copy binary
mkdir -p "$APP_DIR" "$LOG_DIR" || fail "create directories"
TMP_BIN="$APP_DIR/.kokeyboard.tmp.$$"
if cp "$PROJECT_ROOT/target/release/kokeyboard" "$TMP_BIN" && chmod 755 "$TMP_BIN" && mv -f "$TMP_BIN" "$BINARY"; then
    echo "[2/6] copy binary         PASS  -> $BINARY"
else
    rm -f "$TMP_BIN"
    fail "copy binary"
fi

# Step 3: write LaunchAgent plist via temp then move
mkdir -p "$LAUNCHAGENTS_DIR" || fail "create LaunchAgents dir"
TMP_PLIST="$LAUNCHAGENTS_DIR/.com.korakot.kokeyboard.plist.tmp.$$"
if "$BINARY" plist --home "$HOME_DIR" > "$TMP_PLIST" && mv -f "$TMP_PLIST" "$PLIST"; then
    echo "[3/6] write LaunchAgent   PASS  -> $PLIST"
else
    rm -f "$TMP_PLIST"
    fail "write LaunchAgent"
fi

# Step 4: load agent
launchctl bootout "gui/$UID_NUM" "$PLIST" 2>/dev/null || true
if launchctl bootstrap "gui/$UID_NUM" "$PLIST"; then
    echo "[4/6] load LaunchAgent    PASS"
else
    fail "load LaunchAgent"
fi

# Step 5: open Input Monitoring settings
if open "x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent"; then
    echo "[5/6] open Input Monitoring settings  PASS"
else
    fail "open Input Monitoring settings"
fi

# Step 6: one-time setup note
echo "[6/6] one-time step: turn ON \"kokeyboard\" in Input Monitoring, then run make install again."