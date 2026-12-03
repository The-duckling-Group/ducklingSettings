# Maintainer: The-duckling-Group <https://github.com/The-duckling-Group/ducklingSettings>
pkgname=ducklingos-settings
pkgver=1.0.0
pkgrel=1
pkgdesc="Native Obsidian-themed system settings application for ducklingOS"
arch=('x86_64' 'aarch64')
url="https://github.com/The-duckling-Group/ducklingSettings"
license=('GPL-3.0-or-later')
depends=(
    'gcc-libs'
    'glibc'
    'dbus'
    'fontconfig'
    'freetype2'
    'libxkbcommon'
    'wayland'
    'libx11'
    'vulkan-icd-loader'
    'networkmanager'
    'bluez-utils'
    'wireplumber'
    'libkscreen'
    'plasma-workspace'
    'kconfig'
    'polkit'
    'xdg-utils'
)
optdepends=(
    'libpulse: Fallback audio control via pactl'
    'sddm: Autologin configuration support'
    'qt6-tools: qdbus6 fallback for Plasma scripting'
)
makedepends=(
    'cargo'
    'pkgconf'
    'clang'
)
source=("$pkgname-$pkgver.tar.gz::https://github.com/The-duckling-Group/ducklingSettings/archive/refs/tags/v$pkgver.tar.gz")
sha256sums=('SKIP')

prepare() {
    cd "$srcdir/ducklingSettings-$pkgver"
    export RUSTUP_TOOLCHAIN=stable
    cargo fetch --locked --target "$(rustc -vV | sed -n 's/host: //p')"
}

build() {
    cd "$srcdir/ducklingSettings-$pkgver"
    export RUSTUP_TOOLCHAIN=stable
    export CARGO_TARGET_DIR="$srcdir/target"
    cargo build --frozen --release --manifest-path Cargo.toml
}

package() {
    local asset_dir="$srcdir/ducklingSettings-$pkgver/assets"

    # Binary nach /usr/bin/ installieren
    install -Dm755 "$srcdir/target/release/ducklingos-settings" \
        "$pkgdir/usr/bin/ducklingos-settings"

    # Desktop-Datei installieren und Exec-Pfad auf /usr/bin/ anpassen
    install -Dm644 "$asset_dir/ducklingos-settings.desktop" \
        "$pkgdir/usr/share/applications/ducklingos-settings.desktop"
    sed -i 's|/usr/local/bin/ducklingos-settings|/usr/bin/ducklingos-settings|g' \
        "$pkgdir/usr/share/applications/ducklingos-settings.desktop"

    # KDE systemsettings.desktop für neue User-Profile ausblenden (vermeidet Konflikt mit plasma-systemsettings)
    install -Dm644 "$asset_dir/systemsettings.desktop" \
        "$pkgdir/etc/skel/.local/share/applications/systemsettings.desktop"

    # Optional: Projekt-Icons installieren, falls unter assets/icons vorhanden
    if [ -d "$asset_dir/icons" ]; then
        find "$asset_dir/icons" -type f \( -name '*.svg' -o -name '*.png' \) -print0 | \
        while IFS= read -r -d '' icon_file; do
            local rel_path="${icon_file#$asset_dir/icons/}"
            install -Dm644 "$icon_file" "$pkgdir/usr/share/icons/hicolor/$rel_path"
        done
    fi
}
