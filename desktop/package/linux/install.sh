#!/bin/sh
# Installs IngUn Antivirus for this user, without the administrator: ./install.sh
# Removes it again: ./install.sh --remove
set -eu
here=$(cd "$(dirname "$0")" && pwd)
data=${XDG_DATA_HOME:-$HOME/.local/share}
app=$HOME/.local/lib/ingun-antivirus
bin=$HOME/.local/bin
if [ -x "$app/ingun-antivirus" ]; then "$app/ingun-antivirus" --quit || true; fi
if [ "${1:-}" = --remove ]; then
  # Only asks for the password when the rights were given.
  if [ -x "$app/ingun-antivirus" ]; then "$app/ingun-antivirus" --remove-helper || true; fi
  rm -f "$app/ingun-antivirus" "$bin/ingun-antivirus" "$data/applications/com.ingun.antivirus.desktop" "$data/icons/hicolor/256x256/apps/com.ingun.antivirus.png" \
    "$data/kio/servicemenus/com.ingun.antivirus.desktop" "$data/nemo/actions/ingun-antivirus.nemo_action"
  rmdir "$app" 2>/dev/null || true
  echo "IngUn Antivirus is removed. Quarantine and settings stay in $data/IngUn Antivirus."
  exit 0
fi
missing=$(ldd "$here/ingun-antivirus" | sed -n 's/^[[:space:]]*\(.*\) => not found/\1/p')
if [ -n "$missing" ]; then
  echo "These libraries are missing: $missing"
  echo "Install GTK 3 and WebKitGTK 4.1 first. On Arch: sudo pacman -S gtk3 webkit2gtk-4.1"
  exit 1
fi
mkdir -p "$app" "$bin" "$data/applications" "$data/icons/hicolor/256x256/apps" "$data/kio/servicemenus" "$data/nemo/actions"
install -m 755 "$here/ingun-antivirus" "$app/ingun-antivirus"
ln -sf "$app/ingun-antivirus" "$bin/ingun-antivirus"
# With the whole path, because not every desktop looks into ~/.local/bin.
sed "s|^Exec=ingun-antivirus|Exec=\"$app/ingun-antivirus\"|" "$here/com.ingun.antivirus.desktop" > "$data/applications/com.ingun.antivirus.desktop"
sed "s|^Exec=ingun-antivirus|Exec=\"$app/ingun-antivirus\"|" "$here/kde.desktop" > "$data/kio/servicemenus/com.ingun.antivirus.desktop"
chmod 755 "$data/kio/servicemenus/com.ingun.antivirus.desktop"
sed "s|^Exec=ingun-antivirus|Exec=\"$app/ingun-antivirus\"|" "$here/ingun-antivirus.nemo_action" > "$data/nemo/actions/ingun-antivirus.nemo_action"
install -m 644 "$here/com.ingun.antivirus.png" "$data/icons/hicolor/256x256/apps/com.ingun.antivirus.png"
echo "IngUn Antivirus is installed. Start it from the menu of the desktop or with $bin/ingun-antivirus"
