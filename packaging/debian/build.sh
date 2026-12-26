#!/bin/sh
# Builds reqman's package for Debian 13 and for Ubuntu from 24.04
# (SDS-ARCH.PLATFORMS-06): reqman's own programs, and the system's archive
# for the programs that they run (ADR-ARCH.INSTALL-01).
#
# Run it from anywhere, on the system that the package is for:
#
#     packaging/debian/build.sh [DIRECTORY]
#
# It writes reqman_VERSION_ARCH.deb into DIRECTORY, target/debian by default.
# It needs what the build needs: the Rust of rust-toolchain.toml, git,
# pkg-config, libwebkit2gtk-4.1-dev, dpkg-dev and python3. Cargo builds into
# CARGO_TARGET_DIR, if that is set. REQMAN_VERSION and REQMAN_MAINTAINER set
# the fields of the same names.

# IMP-PACKAGE.DEBIAN-01: satisfy SDS-ARCH.PLATFORMS-06 partial: the package of Debian and Ubuntu, and the menu entry of FDS-ARCH.WINDOW-01; Windows's is in packaging/windows
set -eu

root=$(cd "$(dirname "$0")/../.." && pwd)
out=${1:-$root/target/debian}
version=${REQMAN_VERSION:-$(sed -n 's/^version = "\(.*\)"$/\1/p' "$root/Cargo.toml" | head -n 1)}
arch=$(dpkg --print-architecture)
built=${CARGO_TARGET_DIR:-$root/target}/release

cd "$root"
cargo build --release --locked -p reqman-desktop -p reqman-cli -p reqman-editor

stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
# The root of the package, which mktemp keeps to its owner.
chmod 755 "$stage"
for program in reqman-desktop reqman reqman-editor; do
    install -D -m 755 "$built/$program" "$stage/usr/bin/$program"
    strip --strip-unneeded "$stage/usr/bin/$program" 2>/dev/null || true
done
install -D -m 644 packaging/linux/reqman.desktop "$stage/usr/share/applications/reqman.desktop"
install -D -m 644 crates/reqman-ui/assets/icon.svg "$stage/usr/share/icons/hicolor/scalable/apps/reqman.svg"
doc=$stage/usr/share/doc/reqman
install -D -m 644 LICENSE "$doc/copyright"
# The licences of the libraries that are compiled in (SDS-ARCH.LICENCES-01).
# The programs that reqman runs come as packages of the system's own, with
# their licences.
python3 packaging/licenses.py "$doc"
gzip -9n "$doc/libraries.txt" "$doc/rust-library.html"
chmod 644 "$doc"/*.gz

# The libraries that the programs link with, by the packages that hold
# them on this system.
libraries=""
if command -v dpkg-shlibdeps >/dev/null 2>&1; then
    mkdir "$stage/debian"
    printf 'Source: reqman\n\nPackage: reqman\nArchitecture: any\n' > "$stage/debian/control"
    libraries=$(cd "$stage" && dpkg-shlibdeps -O -eusr/bin/reqman-desktop -eusr/bin/reqman -eusr/bin/reqman-editor 2>/dev/null \
        | sed -n 's/^shlibs:Depends=//p') || libraries=""
    rm -r "$stage/debian"
fi
if [ -z "$libraries" ]; then
    libraries="libc6, libgcc-s1, libgtk-3-0t64 | libgtk-3-0, libwebkit2gtk-4.1-0, libjavascriptcoregtk-4.1-0, libsoup-3.0-0"
fi
# What reqman runs: Git; pdfTeX with the packages of reqman.sty, Latin
# Modern and pdftocairo, for the drawings; Python with Jinja2 and Graphviz,
# for the overview of the domains; and the system's opener of links.
programs="git, texlive-latex-base, texlive-latex-recommended, texlive-latex-extra, texlive-pictures, lmodern, poppler-utils, python3, python3-jinja2, graphviz, xdg-utils"
# What builds the document of a specification that reqman starts. reqman runs
# it nowhere, so the package installs without it too.
builds="latexmk"

mkdir "$stage/DEBIAN"
cat > "$stage/DEBIAN/control" <<CONTROL
Package: reqman
Version: $version
Architecture: $arch
Maintainer: ${REQMAN_MAINTAINER:-reqman <maintainers@reqman.invalid>}
Installed-Size: $(du -sk "$stage/usr" | cut -f 1)
Depends: $libraries, $programs
Recommends: $builds
Section: devel
Priority: optional
Description: requirements of a LaTeX specification, edited beside their graph
 reqman reads the requirements of a specification written in LaTeX, checks
 them, and edits them in place, beside a graph of their relationships. Its
 desktop client shows a specification in a window of its own, with the
 drawings that LaTeX makes of it.
 .
 The package holds the desktop client (reqman-desktop), the commands and the
 server for agents (reqman), and the editor for a web browser
 (reqman-editor).
CONTROL

mkdir -p "$out"
dpkg-deb --build --root-owner-group "$stage" "$out/reqman_${version}_${arch}.deb"
