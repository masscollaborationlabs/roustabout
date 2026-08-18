pkgname=roustabout
pkgver=0.1.2
pkgrel=1
pkgdesc='Rust network-analysis and anti-spam tool'
arch=('x86_64')
url='https://github.com/masscollaborationlabs/roustabout'
license=('MIT')
makedepends=('cargo')
source=("$pkgname-$pkgver.tar.gz::https://github.com/masscollaborationlabs/roustabout/archive/refs/tags/v$pkgver.tar.gz")
sha256sums=('63d5067a7d3df4d697cf71f325c36f7274e21c909371d760e48e394f44422cbc')

build() {
    cd "$pkgname-$pkgver"
    cargo build --release --locked
}

check() {
    cd "$pkgname-$pkgver"
    cargo test --locked
}

package() {
    cd "$pkgname-$pkgver"
    install -Dm755 target/release/roustabout-cli "$pkgdir/usr/bin/roustabout"
    install -Dm644 LICENSE "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
}