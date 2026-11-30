<img src="assets/manga-dokoro.png" width="112" alt="An open manga volume with a vermilion shop curtain">

# Manga Dokoro

English manga, manhwa, and manhua sources for **Hon**, the terminal manga reader.

| Sources | Need help? |
| --- | --- |
| [Browse all 51 sources](index.json) | [Open an issue](https://github.com/manga-dokoro/extensions/issues/new/choose) |

## Usage

With Hon and Git installed, add the repository and install a source.

```sh
hon repo add --git https://github.com/manga-dokoro/extensions.git
hon source install mangadex
```

- Run `hon source list` to see the available source IDs, including `webtoon`, `mangafire`, and `weebcentral`.
- Run `hon search "Yotsuba"` to search your installed sources.
- Run `hon source update` to refresh installed sources.

### Source code

Plugins live in [`sources/`](sources/) and shared code lives in [`lib/`](lib/). The catalog draws on [Keiyoushi](https://github.com/keiyoushi/extensions-source) and uses Hon’s signed source format.

### Report issues

Include the source name, the series or episode, and any error Hon shows.

See [Contributing](CONTRIBUTING.md) for plugin testing and catalog publishing.

## Copyright and takedowns

See [Copyright and DMCA](DMCA.md) for takedown requests.

[Apache License 2.0](LICENSE)
