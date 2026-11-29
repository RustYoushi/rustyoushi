<img src="assets/manga-dokoro.png" width="112" alt="An open manga volume with a vermilion shop curtain">

# Manga Dokoro

English manga, manhwa, and manhua sources for **Hon**, the terminal manga reader.

| Sources | Need help? |
| --- | --- |
| [Browse all 51 sources](index.json) | [Report a broken source](https://github.com/manga-dokoro/manga-dokoro/issues/new) |

## Usage

With Hon and Git installed, add the repository and install a source.

```sh
hon repo add --git https://github.com/manga-dokoro/manga-dokoro.git
hon source install mangadex
```

- Run `hon source list` to see the available source IDs, including `webtoon`, `mangafire`, and `weebcentral`.
- Run `hon search "Yotsuba"` to search your installed sources.
- Run `hon source update` to refresh installed sources.

### Source code

Plugins live in [`sources/`](sources/) and shared code lives in [`lib/`](lib/). The catalog draws on [Keiyoushi](https://github.com/keiyoushi/extensions-source) and uses Hon’s signed source format.

### Report issues

Include the source name, the series or episode, and any error Hon shows.

<details>
<summary>Publishing changes</summary>

Bump the version of every source affected by a plugin or shared code change. Use the existing signing key to rebuild and sign the catalog.

```sh
hon source index .
jq --arg name manga-dokoro '.name = $name' index.json > index.json.tmp
mv index.json.tmp index.json
minisign -Sm index.json -s "$MANGA_DOKORO_SIGNING_KEY"
minisign -Vm index.json -p key.pub
```

Set `MANGA_DOKORO_SIGNING_KEY` to the path of the private key. Commit the plugin changes, index, and signature together.

</details>

[Apache License 2.0](LICENSE)
