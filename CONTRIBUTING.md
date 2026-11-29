# Contributing to Manga Dokoro

Use the [issue forms](https://github.com/manga-dokoro/manga-dokoro/issues/new/choose) to report bugs, request sources, or tell us when a site moves.

## Test a source

Open a pull request with the changes under [`sources/`](sources/) or [`lib/`](lib/). Bump the version of each affected source, including any source that uses a shared file you changed. Keep existing source IDs stable so readers can continue using saved sources.

Use Hon to exercise the behavior you changed.

```sh
hon source test sources/webtoon.lua --search "Tower of God"
hon source test sources/webtoon.lua --chapters '<series ID from search>'
hon source test sources/webtoon.lua --pages '<chapter ID from the chapter list>'
```

Include your results in the pull request.

## Publish a catalog update

A maintainer regenerates and signs the catalog using the existing private key. Set `MANGA_DOKORO_SIGNING_KEY` to the path of that key.

```sh
hon source index .
jq --arg name manga-dokoro '.name = $name' index.json > index.json.tmp
mv index.json.tmp index.json
minisign -Sm index.json -s "$MANGA_DOKORO_SIGNING_KEY"
minisign -Vm index.json -p key.pub
```

Commit the plugin changes, index, and signature together. Keep the private key outside the repository. The GitHub catalog check uses the public key to verify the signature and checks that the index matches the plugin and library files.
