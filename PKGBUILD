pkgname=roustabout
pkgver=0.1.2
pkgrel=1
pkgdesc='Rust network-analysis and anti-spam tool'
arch=('x86_64')
url='https://github.com/masscollaborationlabs/roustabout'
license=('MIT')
makedepends=('cargo')
source=("$pkgname-$pkgver.tar.gz::https://github.com/masscollaborationlabs/roustabout/archive/refs/tags/v$pkgver.tar.gz")
sha256sums=('SKIP')

build() {
    cd "$pkgname-$pkgver"
    cargo build --release
}

check() {
    cd "$pkgname-$pkgver"
    cargo test
}

package() {
    cd "$pkgname-$pkgver"
    install -Dm755 target/release/roustabout-cli "$pkgdir/usr/bin/roustabout"
    install -Dm644 LICENSE "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
}