<p align="center">
  <img src="assets/manga-dokoro.png" width="192" alt="A manga volume with a vermilion shop curtain">
</p>

<h1 align="center">Manga Dokoro</h1>

<p align="center">
  51 English sources for <a href="https://github.com/OseSem/hon">Hon</a>, the terminal manga reader.
</p>

<p align="center">
  <a href="#get-started">Get started</a> ·
  <a href="index.json">Browse all sources</a> ·
  <a href="../../issues">Report a broken source</a>
</p>

## Get started

With Hon and Git installed, add the repository and install a source.

```sh
hon repo add --git https://github.com/manga-dokoro/manga-dokoro.git
hon source install mangadex
hon search "Yotsuba"
```

Run `hon source list` to see the full catalog and `hon source update` to update installed sources. If you already added this repository before its rename, run `hon repo list` to check the address Hon has saved. GitHub currently redirects the previous address.

## In the catalog

The catalog includes **MangaDex**, **WEBTOON**, **MangaFire**, **Mangakakalot**, **MangaBat**, **MangaK**, **MangaGeko**, **WeebCentral**, and **MangaKatana**. The [full catalog](index.json) lists each source ID you can use with `hon source install`.

The selection draws on Keiyoushi download counts and includes the three sources from the original Hon source repository. Site availability can change, and some sites reserve episodes for signed-in or paying readers.

## Contributing

Open an issue with the source name and a series or episode that shows the problem. When changing a plugin or a shared library, bump the version of each affected source.

Maintainers regenerate and sign the catalog using the existing private key.

```sh
hon source index .
jq --arg name manga-dokoro '.name = $name' index.json > index.json.tmp
mv index.json.tmp index.json
minisign -Sm index.json -s "$MANGA_DOKORO_SIGNING_KEY"
minisign -Vm index.json -p key.pub
```

Set `MANGA_DOKORO_SIGNING_KEY` to the path of the private key. Commit the plugin changes, index, and signature together. Hon verifies the signed catalog with the public key pinned on first use.

## Credits

MangaDex, MangaKatana, and WeebCentral come from [OseSem/hon-sources](https://github.com/OseSem/hon-sources/tree/65e024da7c34269ed2eb298903566c416f0c8292). Other plugins draw on [Keiyoushi](https://github.com/keiyoushi/extensions-source/tree/5244cf4934b6e6ef3e6213440c3e1e12d8c94c1e). Manga Dokoro hosts plugin code and catalog metadata.

[Apache License 2.0](LICENSE)
