# Maintainer: Viniii-git
pkgname=linux-crosshair-cursor-studio-git
_pkgname=linux-crosshair-cursor-studio
pkgver=r1.41c5557
pkgrel=1
pkgdesc="Crosshair and cursor studio with a transparent Linux overlay"
arch=('x86_64')
url="https://github.com/Viniii-git/linux-crosshair-cursor-studio"
license=('MIT')
depends=('gtk3' 'libx11')
makedepends=('git' 'rust')
provides=('linux-crosshair-cursor-studio')
conflicts=('linux-crosshair-cursor-studio')
source=("git+https://github.com/Viniii-git/linux-crosshair-cursor-studio.git")
sha256sums=('SKIP')

pkgver() {
  cd "${_pkgname}"
  printf 'r%s.%s' "$(git rev-list --count HEAD)" "$(git rev-parse --short HEAD)"
}

build() {
  cd "${_pkgname}"
  cargo build --release --locked
}

package() {
  cd "${_pkgname}"
  install -Dm755 "target/release/${_pkgname}" "${pkgdir}/usr/bin/${_pkgname}"
  install -Dm644 "packaging/${_pkgname}.desktop" "${pkgdir}/usr/share/applications/${_pkgname}.desktop"
  install -Dm644 LICENSE "${pkgdir}/usr/share/licenses/${pkgname}/LICENSE"
}
