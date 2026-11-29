# RustYoushi for Hon

RustYoushi is a signed repository of 51 English manga, manhwa, and manhua source plugins for [Hon](https://github.com/OseSem/hon), the terminal manga reader. It includes MangaDex, Mangakakalot, MangaFire, MangaBat, MangaK, MangaGeko, WeebCentral, MangaKatana, and WEBTOON. See the [full source list](index.json).

## Install

With Hon and Git installed, run:

```sh
hon repo add --git https://github.com/RustYoushi/rustyoushi.git
hon source list
hon source install mangadex
```

Replace `mangadex` with any source ID from the list. Run `hon source update` for updates. If you already use another Hon repository that offers the same source ID, Hon uses its normal repository ordering to choose the provider.

## How sources were selected

The collection prioritizes popular Keiyoushi sources by public Android package downloads and includes the three sources from the Hon reference repository. The download counts are an estimate of popularity. Each included source returned search results, chapter listings, and page links in a live Hon check. Availability can change when the websites change. Sources that require purchase or login may have fewer chapters available.

Plugins use Hon's Lua API. Related sites share an implementation so a fix can cover an entire group at once.

## Updating the repository

After changing a source or its shared code, raise the versions of the affected source files. Build and sign the index with the existing RustYoushi signing key:

```sh
hon source index .
minisign -Sm index.json -s ~/.minisign/rustyoushi-hon.key
minisign -Vm index.json -p key.pub
```

Commit the source changes, index, and signature together. Hon pins the public key on first use. Keep the secret key outside Git.

## Credits

MangaDex, MangaKatana, and WeebCentral come from [OseSem/hon-sources](https://github.com/OseSem/hon-sources/tree/65e024da7c34269ed2eb298903566c416f0c8292). Other adapters were informed by [Keiyoushi](https://github.com/keiyoushi/extensions-source/tree/5244cf4934b6e6ef3e6213440c3e1e12d8c94c1e). RustYoushi hosts plugin code and metadata. The sites host the manga.

Licensed under [Apache 2.0](LICENSE).
