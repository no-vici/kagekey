pkgname=kagekey
pkgver=0.1.0
pkgrel=1
pkgdesc="Zero-bloat, predictive inline autosuggestions for Zsh"
arch=('x86_64' 'aarch64')
url="https://github.com/no-vici/kagekey"
license=('GPL-3.0-only')
depends=('zsh')
makedepends=('cargo')
source=("$pkgname-$pkgver.tar.gz")
sha256sums=('SKIP')

build() {
  cd "$srcdir/$pkgname-$pkgver"
  cargo build --release --locked 2>/dev/null || cargo build --release
}

package() {
  cd "$srcdir/$pkgname-$pkgver"
  install -Dm755 "target/release/kagekey" "$pkgdir/usr/bin/kagekey"
  install -Dm644 "README.md" "$pkgdir/usr/share/doc/$pkgname/README.md"
  install -Dm644 "assets/kagekey.svg" "$pkgdir/usr/share/pixmaps/kagekey.svg"
}
