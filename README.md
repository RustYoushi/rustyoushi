<img src="assets/icon.svg" width="64" height="64" alt="">

# rustyoushi

Rust implementations of five popular Keiyoushi manga sources. A small Android adapter packages them together as one experimental extension for Mihon versions that support the **1.6 extension API**.

## Included sources

| Source | Keiyoushi package name | APK downloads |
| --- | --- | ---: |
| MangaDex | `all.mangadex` | 132,657 |
| Mangakakalot | `en.mangakakalot` | 82,753 |
| Manganato | `en.manganelo` | 51,471 |
| MangaK | `en.mangabuddy` | 47,104 |
| MangaFire | `all.mangafire` | 43,289 |

Counts are from the public Keiyoushi GitHub release assets on November 26, 2026. They sum Android APK downloads across the available releases and are an estimate of popularity. Downloads can include updates and repeat installs. [Keiyoushi releases](https://github.com/keiyoushi/extensions/releases)

Each source implements popular titles, latest updates, title search, details, chapters, and page links. During live checks Manganato's search page returned HTTP 403. Its popular and latest lists, details, chapters, and page links worked. The first version focuses on those core operations. Source-specific filters, account features, and reader preferences vary from the Keiyoushi originals. The extension uses distinct source names and IDs, so existing library entries stay connected to their original extensions unless migrated manually.

## Build and install

The build requires a current stable Rust toolchain, JDK 17 or newer, the Android SDK with Platform 37, Android NDK 28.2.13676358, and `cargo-ndk`.

```sh
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
cargo install cargo-ndk --version 4.1.2 --locked
./android/build-apk.sh
```

Transfer `android/app/build/outputs/apk/debug/app-debug.apk` to your phone, open it to install, then go to **Browse → Extensions** in Mihon and trust rustyoushi to enable its sources. This package is signed for local testing.

## Try a source on a computer

```sh
cargo run --release -- mangadex en '{"action":"search","page":1,"query":"Yotsuba"}'
cargo test --locked --all-features
```

The Rust engine reuses network connections and compiled HTML selectors. It reads only the fields it needs, caps response sizes, and hands image URLs directly to Mihon for downloading. The Android package uses optimized Rust builds and supports arm64, ARMv7, and x86-64.

Source behavior adapted from the Apache-2.0 licensed [Keiyoushi extensions source](https://github.com/keiyoushi/extensions-source/tree/5244cf4934b6e6ef3e6213440c3e1e12d8c94c1e).
