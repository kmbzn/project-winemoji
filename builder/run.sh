#!/bin/bash
set -e

# Change directory to script location
cd "$(dirname "$0")"

# Register the desktop shortcut when its contents change.
DESKTOP_FILE="$HOME/.local/share/applications/winemoji.desktop"
DESKTOP_ENTRY=$(cat << EOL
[Desktop Entry]
Name=Winemoji
Exec=$PWD/run.sh
Icon=$PWD/assets/logo.png
Terminal=false
Type=Application
Path=$PWD
Categories=Utility;
EOL
)
if ! cmp -s "$DESKTOP_FILE" <(printf '%s\n' "$DESKTOP_ENTRY"); then
    echo "Registering desktop shortcut..."
    mkdir -p "$HOME/.local/share/applications"
    printf '%s\n' "$DESKTOP_ENTRY" > "$DESKTOP_FILE"
    chmod +x "$DESKTOP_FILE"
    update-desktop-database "$HOME/.local/share/applications" 2>/dev/null || true
fi

exec "$PWD/launch.sh" --gui
