#!/bin/sh
# Builds Hearthhour, installs it under ~/.local and adds it to the app menu.
# To uninstall: ./install.sh remove   (your study log is left alone)
set -e
cd "$(dirname "$0")"
BIN="$HOME/.local/bin/hearthhour"
MENU="$HOME/.local/share/applications/hearthhour.desktop"
ICON="$HOME/.local/share/icons/hicolor/256x256/apps/hearthhour.png"
if [ "$1" = "remove" ]; then
    rm -f "$BIN" "$MENU" "$ICON"
    echo "Removed. Your study log is still in ~/.local/share."
    exit 0
fi
cargo build --release
install -Dm755 target/release/hearthhour "$BIN"
install -Dm644 assets/icon.png "$ICON"
mkdir -p "$(dirname "$MENU")"
cat > "$MENU" <<END
[Desktop Entry]
Type=Application
Name=Hearthhour
Comment=Pixel art focus timer
Exec="$BIN"
Icon=hearthhour
Categories=Education;Utility;
StartupWMClass=hearthhour
END
# Earlier builds were installed under the name "nobet"; this one replaces them
rm -f "$HOME/.local/bin/nobet" "$HOME/.local/share/applications/nobet.desktop" "$HOME/.local/share/icons/hicolor/256x256/apps/nobet.png"
echo "Installed. Look for Hearthhour in your app menu."
