use super::*;
use std::collections::BTreeMap;

const API: &str = "https://api.mangadex.org";
const LIMIT: u32 = 24;

type Text = BTreeMap<String, String>;

#[derive(Deserialize)]
struct Collection<T> {
    data: Vec<T>,
    total: u32,
}

#[derive(Deserialize)]
struct Entity<T> {
    id: String,
    attributes: T,
    #[serde(default)]
    relationships: Vec<Relationship>,
}

#[derive(Deserialize)]
struct Data<T> {
    data: T,
}

#[derive(Deserialize)]
struct Relationship {
    #[serde(rename = "type")]
    kind: String,
    attributes: Option<RelatedAttributes>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RelatedAttributes {
    file_name: Option<String>,
    name: Option<String>,
}

#[derive(Deserialize)]
struct MangaAttributes {
    title: Text,
    description: Text,
    status: String,
    tags: Vec<Entity<Tag>>,
}

#[derive(Deserialize)]
struct Tag {
    name: Text,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChapterAttributes {
    chapter: Option<String>,
    title: Option<String>,
    publish_at: Option<String>,
    external_url: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AtHome {
    base_url: String,
    chapter: Images,
}

#[derive(Deserialize)]
struct Images {
    hash: String,
    data: Vec<String>,
}

fn local_text(mut values: Text, language: &str) -> Option<String> {
    values
        .remove(language)
        .or_else(|| values.remove("en"))
        .or_else(|| values.into_values().next())
        .filter(|value| !value.is_empty())
}

fn manga(item: Entity<MangaAttributes>, language: &str) -> Manga {
    let mut result = Manga {
        id: item.id,
        title: local_text(item.attributes.title, language).unwrap_or_else(|| "Untitled".into()),
        description: local_text(item.attributes.description, language),
        status: Some(item.attributes.status),
        genres: item
            .attributes
            .tags
            .into_iter()
            .filter_map(|tag| local_text(tag.attributes.name, language))
            .collect(),
        ..Manga::default()
    };
    for relation in item.relationships {
        let Some(attributes) = relation.attributes else {
            continue;
        };
        match relation.kind.as_str() {
            "cover_art" => {
                result.cover = attributes.file_name.map(|file| {
                    format!(
                        "https://uploads.mangadex.org/covers/{}/{file}.256.jpg",
                        result.id
                    )
                });
            }
            "author" => result.authors.extend(attributes.name),
            "artist" => result.artists.extend(attributes.name),
            _ => {}
        }
    }
    result
}

fn add_includes(url: &mut Url) {
    url.query_pairs_mut()
        .append_pair("includes[]", "cover_art")
        .append_pair("includes[]", "author")
        .append_pair("includes[]", "artist");
}

pub(super) fn run(reader: &Reader, language: &str, action: Action) -> Result<Output> {
    match action {
        Action::Details { id } => {
            let mut url = endpoint(API, &["manga", identifier(&id)?])?;
            add_includes(&mut url);
            let response: Data<Entity<MangaAttributes>> = reader.json(url, None)?;
            Ok(Output::Manga(manga(response.data, language)))
        }
        Action::Chapters { id } => {
            let mut url = endpoint(API, &["manga", identifier(&id)?, "feed"])?;
            url.query_pairs_mut()
                .append_pair("limit", "500")
                .append_pair("includes[]", "scanlation_group")
                .append_pair("order[chapter]", "desc")
                .append_pair("order[volume]", "desc");
            if language != "all" {
                url.query_pairs_mut()
                    .append_pair("translatedLanguage[]", language);
            }
            let mut chapters = Vec::new();
            let mut offset = 0;
            loop {
                let mut request = url.clone();
                request
                    .query_pairs_mut()
                    .append_pair("offset", &offset.to_string());
                let response: Collection<Entity<ChapterAttributes>> = reader.json(request, None)?;
                let count = response.data.len() as u32;
                chapters.extend(response.data.into_iter().filter_map(|entry| {
                    let attrs = entry.attributes;
                    if attrs.external_url.is_some() {
                        return None;
                    }
                    Some(Chapter {
                        id: entry.id,
                        title: chapter_title(attrs.chapter.as_deref(), attrs.title.as_deref()),
                        number: attrs.chapter.and_then(|number| number.parse().ok()),
                        updated_at: attrs.publish_at,
                        group: entry
                            .relationships
                            .into_iter()
                            .find(|relation| relation.kind == "scanlation_group")
                            .and_then(|relation| relation.attributes?.name),
                    })
                }));
                offset += count;
                if count == 0 || offset >= response.total || offset >= 10_000 {
                    break;
                }
            }
            Ok(Output::Chapters(chapters))
        }
        Action::Pages { id } => {
            let url = endpoint(API, &["at-home", "server", identifier(&id)?])?;
            let response: AtHome = reader.json(url, None)?;
            let pages = response
                .chapter
                .data
                .into_iter()
                .map(|image| {
                    endpoint(
                        &response.base_url,
                        &["data", &response.chapter.hash, &image],
                    )
                    .map(Into::into)
                })
                .collect::<Result<_>>()?;
            Ok(Output::Pages(pages))
        }
        catalog => {
            let (page, sort, search) = match catalog {
                Action::Popular { page } => (page, "order[followedCount]", None),
                Action::Latest { page } => (page, "order[latestUploadedChapter]", None),
                Action::Search { page, query } => (page, "order[relevance]", Some(query)),
                _ => unreachable!(),
            };
            let offset = page_offset(page, LIMIT)?;
            let mut url = endpoint(API, &["manga"])?;
            url.query_pairs_mut()
                .append_pair("limit", &LIMIT.to_string())
                .append_pair("offset", &offset)
                .append_pair(sort, "desc")
                .append_pair("hasAvailableChapters", "true");
            if language != "all" {
                url.query_pairs_mut()
                    .append_pair("availableTranslatedLanguage[]", language);
            }
            if let Some(query) = search.filter(|query| !query.trim().is_empty()) {
                url.query_pairs_mut().append_pair("title", query.trim());
            }
            add_includes(&mut url);
            let response: Collection<Entity<MangaAttributes>> = reader.json(url, None)?;
            Ok(Output::Catalog(Catalog {
                has_next: page.saturating_mul(LIMIT) < response.total.min(10_000),
                items: response
                    .data
                    .into_iter()
                    .map(|item| manga(item, language))
                    .collect(),
            }))
        }
    }
}
