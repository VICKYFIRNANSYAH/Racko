#!/bin/sh
# Makes the three Linux downloads from a release build: .tar.gz, .deb and .rpm.
# Run from the top of the project:  sh packaging/linux.sh [binary] [output folder]
# dpkg-deb is needed for the .deb and rpmbuild for the .rpm (apt-get install rpm).
set -eu
umask 022

bin=${1:-target/release/racko}
out=${2:-out}
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
url=https://github.com/VICKYFIRNANSYAH/Racko
summary='Everything in its rack. A file manager'
about='Browse, copy, move, rename and archive files in tabs and split view, see what
fills a disk, and clear out build folders that can be made again.'

mkdir -p "$out"
out=$(cd "$out" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
chmod 755 "$work"

# the portable archive
mkdir "$work/Racko"
cp "$bin" "$work/Racko/racko"
cp LICENSE NOTICE THIRD_PARTY_NOTICES.md README.md "$work/Racko/"
tar -C "$work" -czf "$out/Racko-linux-x86_64.tar.gz" Racko

# the files as they sit on an installed system, shared by both packages
root=$work/root
install -Dm755 "$bin" "$root/usr/bin/racko"
install -Dm644 packaging/racko.desktop "$root/usr/share/applications/racko.desktop"
install -Dm644 packaging/racko.png "$root/usr/share/icons/hicolor/256x256/apps/racko.png"
install -Dm644 docs/logo.svg "$root/usr/share/icons/hicolor/scalable/apps/racko.svg"
for f in LICENSE NOTICE THIRD_PARTY_NOTICES.md; do
    install -Dm644 "$f" "$root/usr/share/doc/racko/$f"
done

# .deb. The window system and OpenGL libraries are opened while the program runs,
# so they have to be named here by hand.
glibc=$(objdump -T "$bin" | grep -o 'GLIBC_[0-9.]*' | sed 's/GLIBC_//' | sort -Vu | tail -n 1)
size=$(du -sk "$root" | cut -f1)
mkdir -p "$work/deb"
cp -a "$root/." "$work/deb/"
mkdir "$work/deb/DEBIAN"
cat > "$work/deb/DEBIAN/control" <<EOF
Package: racko
Version: $version
Architecture: amd64
Maintainer: Muhammad Vicky Firnansyah <187612423+VICKYFIRNANSYAH@users.noreply.github.com>
Section: utils
Priority: optional
Installed-Size: $size
Depends: libc6 (>= $glibc), libgcc-s1, libstdc++6, libgl1, libegl1, libxkbcommon0, libxkbcommon-x11-0, libx11-6, libx11-xcb1, libxcursor1, libxi6, libwayland-client0, libwayland-egl1, xdg-utils
Homepage: $url
Description: $summary
$(echo "$about" | sed 's/^/ /')
EOF
# xz, because older dpkg cannot read the newer default
dpkg-deb --root-owner-group -Zxz --build "$work/deb" "$out/Racko-linux-x86_64.deb"

# .rpm
if ! command -v rpmbuild >/dev/null; then
    echo 'rpmbuild is not installed: no .rpm made' >&2
    exit 0
fi
# libraries the binary links to are found by rpmbuild; the opened ones are listed
cat > "$work/racko.spec" <<EOF
%global debug_package %{nil}
%global __os_install_post %{nil}
%global _build_id_links none

Name:    racko
Version: $version
Release: 1
Summary: $summary
License: GPL-3.0-only
URL:     $url
Requires: libGL.so.1()(64bit)
Requires: libEGL.so.1()(64bit)
Requires: libxkbcommon.so.0()(64bit)
Requires: libxkbcommon-x11.so.0()(64bit)
Requires: libX11.so.6()(64bit)
Requires: libX11-xcb.so.1()(64bit)
Requires: libXcursor.so.1()(64bit)
Requires: libXi.so.6()(64bit)
Requires: libwayland-client.so.0()(64bit)
Requires: libwayland-egl.so.1()(64bit)
Requires: xdg-utils

%description
$about

%install
mkdir -p %{buildroot}
cp -a $root/. %{buildroot}/

%files
/usr/bin/racko
/usr/share/applications/racko.desktop
/usr/share/icons/hicolor/256x256/apps/racko.png
/usr/share/icons/hicolor/scalable/apps/racko.svg
/usr/share/doc/racko
EOF
rpmbuild -bb --target x86_64 \
    --define "_topdir $work/rpm" \
    --define "_rpmdir $work/rpm/out" \
    --define "_rpmfilename racko.rpm" \
    "$work/racko.spec"
cp "$work/rpm/out/racko.rpm" "$out/Racko-linux-x86_64.rpm"
