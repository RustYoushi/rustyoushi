use super::*;
use scraper::{Html, Selector};
use std::sync::LazyLock;

const WEB: &str = "https://mangak.io";
const API: &str = "https://api.mangak.io";

#[derive(Deserialize)]
struct Data<T> {
    data: T,
}

#[derive(Deserialize)]
struct Search {
    items: Vec<Title>,
    pagination: Pagination,
}

#[derive(Deserialize)]
struct Pagination {
    has_next: bool,
}

#[derive(Deserialize)]
struct Title {
    id: String,
    url: String,
    name: String,
    cover: Option<String>,
    summary: Option<String>,
    status: Option<String>,
    authors: Option<Vec<Named>>,
    artists: Option<Vec<Named>>,
    genres: Option<Vec<Named>>,
}

#[derive(Deserialize)]
struct Named {
    name: String,
}

#[derive(Deserialize)]
struct Chapters {
    chapters: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    url: String,
    name: String,
    updated_at: Option<String>,
}

#[derive(Deserialize)]
struct Next {
    props: NextProps,
}

#[derive(Deserialize)]
struct NextProps {
    #[serde(rename = "pageProps")]
    page: Props,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Props {
    initial_manga: Option<Title>,
    initial_chapter: Option<Images>,
}

#[derive(Deserialize)]
struct Images {
    images: Vec<String>,
}

fn path(reference: &str) -> Result<String> {
    let base = Url::parse(WEB)?;
    let url = base.join(reference)?;
    if url.origin() != base.origin() || url.path() == "/" {
        return Err("Invalid MangaK page URL".into());
    }
    Ok(url.path().to_owned())
}

fn title(data: Title) -> Result<Manga> {
    let names = |values: Option<Vec<Named>>| {
        values
            .unwrap_or_default()
            .into_iter()
            .map(|item| item.name)
            .collect()
    };
    Ok(Manga {
        id: format!("{}#{}", path(&data.url)?, identifier(&data.id)?),
        title: data.name,
        cover: data.cover,
        description: data.summary,
        authors: names(data.authors),
        artists: names(data.artists),
        genres: names(data.genres),
        status: data.status,
    })
}

fn page(reader: &Reader, id: &str) -> Result<Props> {
    static DATA: LazyLock<Selector> =
        LazyLock::new(|| Selector::parse("script#__NEXT_DATA__").unwrap());
    let url = Url::parse(WEB)?.join(&path(id)?)?;
    let (_, body) = reader.get(url, None)?;
    let html = Html::parse_document(&String::from_utf8_lossy(&body));
    let data = html
        .select(&DATA)
        .next()
        .and_then(|script| script.text().next())
        .ok_or("Could not find MangaK page data")?;
    Ok(serde_json::from_str::<Next>(data)?.props.page)
}

pub(super) fn run(reader: &Reader, action: Action) -> Result<Output> {
    match action {
        Action::Details { id } => Ok(Output::Manga(title(
            page(reader, &id)?
                .initial_manga
                .ok_or("Could not find manga details")?,
        )?)),
        Action::Chapters { id } => {
            let key = match id.split_once('#') {
                Some((_, key)) => identifier(key)?.to_owned(),
                None => {
                    page(reader, &id)?
                        .initial_manga
                        .ok_or("Could not find manga details")?
                        .id
                }
            };
            let url = endpoint(API, &["titles", identifier(&key)?, "chapters"])?;
            let response: Data<Chapters> = reader.json(url, Some(WEB))?;
            let chapters = response
                .data
                .chapters
                .into_iter()
                .map(|entry| {
                    Ok(Chapter {
                        id: path(&entry.url)?,
                        title: entry.name,
                        updated_at: entry.updated_at,
                        ..Chapter::default()
                    })
                })
                .collect::<Result<_>>()?;
            Ok(Output::Chapters(chapters))
        }
        Action::Pages { id } => Ok(Output::Pages(
            page(reader, &id)?
                .initial_chapter
                .ok_or("Could not find chapter pages")?
                .images,
        )),
        catalog => {
            let (page, sort, query) = match catalog {
                Action::Popular { page } => (page, Some("popular"), None),
                Action::Latest { page } => (page, Some("latest"), None),
                Action::Search { page, query } => (page, None, Some(query)),
                _ => unreachable!(),
            };
            let mut url = endpoint(API, &["titles", "search"])?;
            url.query_pairs_mut()
                .append_pair("page", &page.to_string())
                .append_pair("limit", "24");
            if let Some(sort) = sort {
                url.query_pairs_mut().append_pair("sort", sort);
            }
            if sort == Some("popular") {
                url.query_pairs_mut().append_pair("window", "week");
            }
            if let Some(query) = query {
                let query = query
                    .chars()
                    .filter(|c| c.is_alphanumeric() || *c == ' ')
                    .take(50)
                    .collect::<String>();
                url.query_pairs_mut().append_pair("q", query.trim());
            }
            let response: Data<Search> = reader.json(url, Some(WEB))?;
            Ok(Output::Catalog(Catalog {
                items: response
                    .data
                    .items
                    .into_iter()
                    .map(title)
                    .collect::<Result<_>>()?,
                has_next: response.data.pagination.has_next,
            }))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_chapter_images_from_next_data_props() {
        let next: Next = serde_json::from_str(
            r#"{"props":{"pageProps":{"initialChapter":{"images":["https://images.example/1.jpg"]}}},"page":"/[slug]"}"#,
        ).unwrap();
        assert_eq!(
            next.props.page.initial_chapter.unwrap().images,
            ["https://images.example/1.jpg"]
        );
    }
}
