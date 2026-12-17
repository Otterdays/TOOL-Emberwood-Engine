#!/bin/bash
# Install Emberwood for this user: the program, an app menu entry and a desktop icon.
set -e
cd "$(dirname "$0")"
cargo build --release
bin="$HOME/.local/bin/emberwood-engine"
icon="$HOME/.local/share/icons/hicolor/256x256/apps/emberwood.png"
entry="$HOME/.local/share/applications/emberwood.desktop"
[ -x "$bin" ] && "$bin" stop
install -Dm755 target/release/emberwood-engine "$bin"
install -Dm644 assets/icon.png "$icon"
mkdir -p "$(dirname "$entry")"
cat > "$entry" <<D
[Desktop Entry]
Type=Application
Name=Emberwood
Comment=Start or stop the campfire wallpaper
Exec="$bin" toggle
Icon=$icon
Terminal=false
StartupNotify=false
Categories=Utility;
Actions=start;stop;

[Desktop Action start]
Name=Start wallpaper
Exec="$bin" start

[Desktop Action stop]
Name=Stop wallpaper
Exec="$bin" stop
D
desktop="$(xdg-user-dir DESKTOP)/Emberwood.desktop"
install -m755 "$entry" "$desktop"
gio set "$desktop" metadata::trusted true
echo "Installed. Double-click Emberwood on the desktop to start or stop it."
