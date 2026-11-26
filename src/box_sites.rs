use super::*;
use scraper::{Element, Html, Selector};
use std::sync::LazyLock;

macro_rules! selector {
    ($css:literal) => {{
        static SELECTOR: LazyLock<Selector> = LazyLock::new(|| Selector::parse($css).unwrap());
        &*SELECTOR
    }};
}

fn parse_html(body: &[u8]) -> Html {
    Html::parse_document(&String::from_utf8_lossy(body))
}

fn slug(reference: &str) -> Result<&str> {
    let path = reference.split(['?', '#']).next().unwrap_or_default();
    identifier(
        path.trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or_default(),
    )
}

#[derive(Deserialize)]
struct ChapterResponse {
    success: bool,
    data: Option<ChapterData>,
}

#[derive(Deserialize)]
struct ChapterData {
    chapters: Vec<BoxChapter>,
}

#[derive(Deserialize)]
struct BoxChapter {
    chapter_name: Option<String>,
    chapter_slug: Option<String>,
    chapter_num: Option<f64>,
    updated_at: Option<String>,
}

pub(super) fn run(reader: &Reader, base: &str, action: Action) -> Result<Output> {
    match action {
        Action::Details { id } => {
            let id = slug(&id)?.to_owned();
            let (url, body) = reader.get(endpoint(base, &["manga", &id])?, None)?;
            let document = parse_html(&body);
            let info = document
                .select(selector!(
                    "div.relative.overflow-hidden:has(h1), .manga-info-top, .panel-story-info"
                ))
                .next()
                .ok_or("Could not find manga details on this page")?;
            let title = info
                .select(selector!("h1, h2"))
                .next()
                .ok_or("Missing manga title")?
                .text()
                .collect();
            let cover = info
                .select(selector!("img[src]"))
                .next()
                .and_then(|image| safe_join(&url, image.attr("src")?));
            let description = document
                .select(selector!(
                    ".prose-summary, #noidungm, #panel-story-info-description, #contentBox"
                ))
                .next()
                .map(|node| node.text().collect::<String>().trim().to_owned());
            let genres = info
                .select(selector!("a[href^='/genre/']"))
                .map(|node| node.text().collect())
                .collect();
            let mut result = Manga {
                id,
                title,
                cover,
                description,
                genres,
                ..Manga::default()
            };
            for label in info.select(selector!("aside span")) {
                let value = label
                    .next_sibling_element()
                    .map(|node| node.text().collect::<String>());
                match label
                    .text()
                    .collect::<String>()
                    .trim()
                    .trim_end_matches(':')
                {
                    "Author" => result.authors.extend(value),
                    "Status" => result.status = value.map(|status| status.trim().to_lowercase()),
                    _ => {}
                }
            }
            Ok(Output::Manga(result))
        }
        Action::Chapters { id } => {
            let id = slug(&id)?;
            let mut url = endpoint(base, &["api", "manga", id, "chapters"])?;
            url.query_pairs_mut().append_pair("limit", "-1");
            let referer = endpoint(base, &["manga", id])?;
            let response: ChapterResponse = reader.json(url, Some(referer.as_str()))?;
            if !response.success {
                return Err("The site could not load the chapter list".into());
            }
            Ok(Output::Chapters(
                response
                    .data
                    .into_iter()
                    .flat_map(|data| data.chapters)
                    .filter_map(|chapter| {
                        Some(Chapter {
                            id: format!(
                                "{id}/{}",
                                identifier(chapter.chapter_slug.as_deref()?).ok()?
                            ),
                            title: chapter.chapter_name?,
                            number: chapter.chapter_num,
                            updated_at: chapter.updated_at,
                            ..Chapter::default()
                        })
                    })
                    .collect(),
            ))
        }
        Action::Pages { id } => {
            let (manga, chapter) = id
                .split_once('/')
                .ok_or("Expected a manga and chapter identifier")?;
            let (url, body) = reader.get(
                endpoint(base, &["manga", identifier(manga)?, identifier(chapter)?])?,
                None,
            )?;
            let document = parse_html(&body);
            let mut pages: Vec<String> = document
                .select(selector!("div[data-page] > img[src]"))
                .filter_map(|img| safe_join(&url, img.attr("src")?))
                .collect();
            if pages.is_empty() {
                pages = script_images(&document, &url);
            }
            if pages.is_empty() {
                pages = document
                    .select(selector!(".container-chapter-reader > img[src]"))
                    .filter_map(|img| safe_join(&url, img.attr("src")?))
                    .collect();
            }
            if pages.is_empty() {
                return Err("Could not find chapter images on this page".into());
            }
            Ok(Output::Pages(pages))
        }
        catalog => {
            let (page, path, search) = match catalog {
                Action::Popular { page } => (page, &["manga-list", "hot-manga"][..], None),
                Action::Latest { page } => (page, &["manga-list", "latest-manga"][..], None),
                Action::Search { page, query } => (page, &["search"][..], Some(query)),
                _ => unreachable!(),
            };
            let legacy = base == "https://www.manganato.gg";
            let mut url = if legacy && let Some(query) = search.as_ref() {
                let query = query
                    .split(|c: char| !c.is_alphanumeric())
                    .filter(|part| !part.is_empty())
                    .collect::<Vec<_>>()
                    .join("_")
                    .to_lowercase();
                endpoint(base, &["search", "story", &query])?
            } else {
                endpoint(base, path)?
            };
            url.query_pairs_mut().append_pair("page", &page.to_string());
            if !legacy && let Some(query) = search {
                url.query_pairs_mut().append_pair("q", query.trim());
            }
            let (url, body) = reader.get(url, None)?;
            let document = parse_html(&body);
            let items = document.select(selector!("div.grid > div.group, .story_item, .list-truyen-item-wrap, .list-comic-item-wrap"))
                .filter_map(|card| {
                    let link = card.select(selector!("h3 a[href]")).next()?;
                    Some(Manga {
                        id: slug(link.attr("href")?).ok()?.to_owned(),
                        title: link.text().collect(),
                        cover: card.select(selector!("img[src]")).next().and_then(|img| safe_join(&url, img.attr("src")?)),
                        ..Manga::default()
                    })
                }).collect();
            let has_next = document.select(selector!("nav[aria-label='Pagination'] a[href], .page_select + a[href], .page-select + a[href]"))
                .any(|link| {
                    link.attr("aria-label").is_some_and(|label| label.contains("Next"))
                        || link.text().collect::<String>().trim().eq_ignore_ascii_case("next")
                        || link.attr("href").and_then(|href| url.join(href).ok())
                            .and_then(|target| target.query_pairs().find(|(key, _)| key == "page")
                                .and_then(|(_, value)| value.parse::<u32>().ok()))
                            == page.checked_add(1)
                });
            Ok(Output::Catalog(Catalog { items, has_next }))
        }
    }
}

fn array(script: &str, name: &str) -> Option<Vec<String>> {
    let (_, value) = script.split_once(name)?;
    let value = value.trim_start().strip_prefix('=')?.trim_start();
    let mut json = serde_json::Deserializer::from_str(value).into_iter::<Vec<String>>();
    json.next()?.ok()
}

fn script_images(document: &Html, base: &Url) -> Vec<String> {
    for script in document
        .select(selector!("script"))
        .flat_map(|node| node.text())
    {
        let Some(cdn) = array(script, "cdns").and_then(|entries| entries.into_iter().next()) else {
            continue;
        };
        let Some(cdn) = safe_join(base, &cdn).and_then(|url| Url::parse(&url).ok()) else {
            continue;
        };
        if let Some(paths) = array(script, "chapterImages") {
            return paths
                .into_iter()
                .filter_map(|path| safe_join(&cdn, &format!("/{}", path.trim_start_matches('/'))))
                .collect();
        }
    }
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_chapter_fields_from_the_site() {
        let response: ChapterResponse = serde_json::from_str(
            r#"{"success":true,"data":{"chapters":[{"chapter_name":"Chapter 1","chapter_slug":"chapter-1","chapter_num":1,"updated_at":"2026-11-26 10:30:00"}]}}"#,
        ).unwrap();
        let data = response.data.unwrap();
        assert_eq!(data.chapters[0].chapter_slug.as_deref(), Some("chapter-1"));
        assert_eq!(data.chapters[0].chapter_num, Some(1.0));
    }

    #[test]
    fn reads_ordered_images_from_an_embedded_array() {
        let html = Html::parse_document(
            r#"
            <script>
                const cdns = ["https://images.example/"];
                const chapterImages = ["folder/2.webp", "/folder/1.webp"];
            </script>
        "#,
        );
        let base = Url::parse("https://catalog.example").unwrap();
        assert_eq!(
            script_images(&html, &base),
            [
                "https://images.example/folder/2.webp",
                "https://images.example/folder/1.webp",
            ]
        );
    }
}
