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

# Check for GTK dependencies
if ! dpkg -s python3-gi >/dev/null 2>&1; then
    echo "python3-gi is missing. Attempting to install system dependencies..."
    sudo apt update
    sudo apt install -y python3-gi gir1.2-gtk-3.0
fi

# Recreate virtual environment with system site packages to access PyGObject
if [ ! -d ".venv" ]; then
    echo "Creating virtual environment with system site packages..."
    python3 -m venv --system-site-packages .venv
fi

# Activate virtual environment
source .venv/bin/activate

# Check installed versions without invoking pip's resolver on every launch.
if ! python3 - <<'PY'
from importlib.metadata import PackageNotFoundError, version

try:
    from pip._vendor.packaging.requirements import Requirement

    with open("requirements.txt", encoding="utf-8") as requirements:
        for line in requirements:
            line = line.partition("#")[0].strip()
            if not line:
                continue
            requirement = Requirement(line)
            if requirement.url or requirement.extras:
                raise SystemExit(1)
            if requirement.marker and not requirement.marker.evaluate():
                continue
            if not requirement.specifier.contains(version(requirement.name), prereleases=True):
                raise SystemExit(1)
except (ImportError, PackageNotFoundError, ValueError):
    raise SystemExit(1)
PY
then
    echo "Checking requirements..."
    python3 -m pip install -r requirements.txt --quiet
fi

# Run the application
echo "Starting Winemoji..."
python3 main.py
