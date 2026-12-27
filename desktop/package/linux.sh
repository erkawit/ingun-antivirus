#!/bin/sh
# Makes the packages for Linux: package/linux.sh PROGRAM ARCH FOLDER
# ARCH is x64 or arm64. Needs dpkg-deb and rpmbuild.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/../Cargo.toml" | head -1)
program=$1
arch=$2
mkdir -p "$3"
out=$(cd "$3" && pwd)
name=IngUn-Antivirus-Linux-$arch
case $arch in
  x64) deb=amd64 rpm=x86_64 ;;
  arm64) deb=arm64 rpm=aarch64 ;;
  *) echo "unknown processor $arch"; exit 1 ;;
esac
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
about="Light antivirus: scans files and drives, watches new files, finds exploited holes and works with IngUn Browser."

# ---- What both packages put in place ----
tree=$work/tree
mkdir -p "$tree/usr/bin"
install -Dm755 "$program" "$tree/usr/lib/ingun-antivirus/ingun-antivirus"
# The same program under a second name, which polkit lets delete threats as the administrator (src/helper.rs).
ln "$tree/usr/lib/ingun-antivirus/ingun-antivirus" "$tree/usr/lib/ingun-antivirus/remover"
ln -s ../lib/ingun-antivirus/ingun-antivirus "$tree/usr/bin/ingun-antivirus"
install -Dm644 "$here/linux/com.ingun.antivirus.desktop" "$tree/usr/share/applications/com.ingun.antivirus.desktop"
install -Dm644 "$here/../../assets/icon-256.png" "$tree/usr/share/icons/hicolor/256x256/apps/com.ingun.antivirus.png"
install -Dm644 "$here/linux/com.ingun.antivirus.policy" "$tree/usr/share/polkit-1/actions/com.ingun.antivirus.policy"
install -Dm644 "$here/linux/com.ingun.antivirus.remover.policy" "$tree/usr/share/polkit-1/actions/com.ingun.antivirus.remover.policy"
install -Dm755 "$here/linux/kde.desktop" "$tree/usr/share/kio/servicemenus/com.ingun.antivirus.desktop"
install -Dm644 "$here/linux/ingun-antivirus.nemo_action" "$tree/usr/share/nemo/actions/ingun-antivirus.nemo_action"
install -Dm644 "$here/linux/nautilus.py" "$tree/usr/share/nautilus-python/extensions/ingun-antivirus.py"
mark=$tree/usr/lib/ingun-antivirus/package

# ---- Debian, Ubuntu, Mint ----
echo deb > "$mark"
mkdir "$tree/DEBIAN"
cat > "$tree/DEBIAN/control" <<END
Package: ingun-antivirus
Version: $version
Architecture: $deb
Maintainer: erkawit <erkawit@users.noreply.github.com>
Homepage: https://github.com/erkawit/ingun-antivirus
Section: utils
Priority: optional
Installed-Size: $(du -sk "$tree/usr" | cut -f1)
Depends: libc6 (>= 2.35), libgtk-3-0t64 | libgtk-3-0, libwebkit2gtk-4.1-0, libdbus-1-3, curl
Recommends: pkexec | policykit-1
Suggests: python3-nautilus
Description: IngUn Antivirus
 $about
END
dpkg-deb --root-owner-group -Zxz --build "$tree" "$out/$name.deb"
rm -r "$tree/DEBIAN"

# ---- Fedora, openSUSE ----
echo rpm > "$mark"
cat > "$work/app.spec" <<END
Name: ingun-antivirus
Version: $version
Release: 1
Summary: IngUn Antivirus
License: Proprietary
URL: https://github.com/erkawit/ingun-antivirus
# The libraries are found by themselves, by the names that all distributions share.
Requires: curl
%global debug_package %{nil}
%global __os_install_post %{nil}
%description
$about
%install
mkdir -p %{buildroot}
cp -a $tree/. %{buildroot}/
%files
%defattr(-,root,root)
/usr/bin/ingun-antivirus
/usr/lib/ingun-antivirus
/usr/share/applications/com.ingun.antivirus.desktop
/usr/share/icons/hicolor/256x256/apps/com.ingun.antivirus.png
/usr/share/polkit-1/actions/com.ingun.antivirus.policy
/usr/share/polkit-1/actions/com.ingun.antivirus.remover.policy
/usr/share/kio/servicemenus/com.ingun.antivirus.desktop
/usr/share/nemo/actions/ingun-antivirus.nemo_action
/usr/share/nautilus-python/extensions/ingun-antivirus.py
END
rpmbuild -bb --quiet --target "$rpm-linux" --define "_topdir $work/rpm" --define "_build_id_links none" --define "_binary_payload w19.zstdio" "$work/app.spec"
cp "$work"/rpm/RPMS/*/*.rpm "$out/$name.rpm"

# ---- Arch and all others ----
folder=$work/ingun-antivirus
mkdir "$folder"
install -m755 "$program" "$folder/ingun-antivirus"
install -m755 "$here/linux/install.sh" "$folder/"
install -m644 "$here/linux/com.ingun.antivirus.desktop" "$here/linux/kde.desktop" "$here/linux/ingun-antivirus.nemo_action" "$folder/"
install -m644 "$here/../../assets/icon-256.png" "$folder/com.ingun.antivirus.png"
tar -C "$work" --owner=0 --group=0 -czf "$out/$name.tar.gz" ingun-antivirus
ls -l "$out"
