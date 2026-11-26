use super::*;

const BASE: &str = "https://mangafire.to";

#[derive(Deserialize)]
struct Data<T> {
    data: T,
}

#[derive(Deserialize)]
struct List<T> {
    items: Vec<T>,
    meta: Option<Meta>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Meta {
    #[serde(default)]
    has_next: bool,
    #[serde(default)]
    last_page: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Title {
    hid: String,
    title: String,
    poster: Option<Poster>,
    status: Option<String>,
    synopsis_html: Option<String>,
    authors: Option<Vec<Named>>,
    artists: Option<Vec<Named>>,
    genres: Option<Vec<Named>>,
}

#[derive(Deserialize)]
struct Named {
    title: String,
}

#[derive(Deserialize)]
struct Poster {
    small: Option<String>,
    medium: Option<String>,
    large: Option<String>,
}

#[derive(Deserialize)]
struct Entry {
    id: u64,
    number: f64,
    name: Option<String>,
    #[serde(rename = "type")]
    group: Option<String>,
}

#[derive(Deserialize)]
struct Images {
    pages: Vec<Image>,
}

#[derive(Deserialize)]
struct Image {
    url: String,
}

impl From<Title> for Manga {
    fn from(title: Title) -> Self {
        let names = |values: Option<Vec<Named>>| {
            values
                .unwrap_or_default()
                .into_iter()
                .map(|item| item.title)
                .collect()
        };
        Manga {
            id: title.hid,
            title: title.title,
            cover: title
                .poster
                .and_then(|poster| poster.large.or(poster.medium).or(poster.small)),
            description: title.synopsis_html.map(|html| {
                scraper::Html::parse_fragment(&html)
                    .root_element()
                    .text()
                    .collect()
            }),
            authors: names(title.authors),
            artists: names(title.artists),
            genres: names(title.genres),
            status: title.status,
        }
    }
}

pub(super) fn run(reader: &Reader, language: &str, action: Action) -> Result<Output> {
    let language = match language {
        "es-419" => "es-la",
        "pt-BR" => "pt-br",
        other => other,
    };
    match action {
        Action::Details { id } => {
            let url = endpoint(BASE, &["api", "titles", identifier(&id)?])?;
            let response: Data<Title> = reader.json(super::fire_signing::sign(url), Some(BASE))?;
            Ok(Output::Manga(response.data.into()))
        }
        Action::Chapters { id } => {
            let mut url = endpoint(BASE, &["api", "titles", identifier(&id)?, "chapters"])?;
            url.query_pairs_mut()
                .append_pair("language", language)
                .append_pair("sort", "number")
                .append_pair("order", "desc")
                .append_pair("limit", "200");
            let mut chapters = Vec::new();
            for page in 1..=100 {
                let mut request = url.clone();
                request
                    .query_pairs_mut()
                    .append_pair("page", &page.to_string());
                let response: List<Entry> =
                    reader.json(super::fire_signing::sign(request), Some(BASE))?;
                let is_last = response.items.is_empty()
                    || response.meta.is_none_or(|meta| page >= meta.last_page);
                chapters.extend(response.items.into_iter().map(|entry| Chapter {
                    id: format!("{id}/{}", entry.id),
                    title: chapter_title(Some(&entry.number.to_string()), entry.name.as_deref()),
                    number: Some(entry.number),
                    group: entry.group,
                    ..Chapter::default()
                }));
                if is_last {
                    return Ok(Output::Chapters(chapters));
                }
            }
            Err("The site returned too many chapter pages".into())
        }
        Action::Pages { id } => {
            let id: u64 = id.rsplit('/').next().unwrap_or_default().parse()?;
            let url = endpoint(BASE, &["api", "chapters", &id.to_string()])?;
            let response: Data<Images> = reader.json(super::fire_signing::sign(url), Some(BASE))?;
            Ok(Output::Pages(
                response
                    .data
                    .pages
                    .into_iter()
                    .map(|page| page.url)
                    .collect(),
            ))
        }
        catalog => {
            let (page, sort, query) = match catalog {
                Action::Popular { page } => (page, Some("order[views_30d]"), None),
                Action::Latest { page } => (page, Some("order[chapter_updated_at]"), None),
                Action::Search { page, query } => (page, None, Some(query)),
                _ => unreachable!(),
            };
            let mut url = endpoint(BASE, &["api", "titles"])?;
            url.query_pairs_mut()
                .append_pair("page", &page.to_string())
                .append_pair("limit", "50")
                .append_pair("languages[]", language);
            if let Some(sort) = sort {
                url.query_pairs_mut().append_pair(sort, "desc");
            }
            if let Some(query) = query.filter(|query| !query.trim().is_empty()) {
                url.query_pairs_mut().append_pair("keyword", query.trim());
            }
            let response: List<Title> = reader.json(super::fire_signing::sign(url), Some(BASE))?;
            Ok(Output::Catalog(Catalog {
                items: response.items.into_iter().map(Into::into).collect(),
                has_next: response.meta.is_some_and(|meta| meta.has_next),
            }))
        }
    }
}
