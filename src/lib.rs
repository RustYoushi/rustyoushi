#[cfg(feature = "android")]
mod android;
mod box_sites;
mod dex;
mod fire;
mod fire_signing;
mod mangak;

use reqwest::blocking::Client;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{error::Error, io::Read, time::Duration};
use url::Url;

type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;
const MAX_RESPONSE: u64 = 16 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    MangaDex,
    Mangakakalot,
    Manganato,
    MangaK,
    MangaFire,
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum Action {
    Popular { page: u32 },
    Latest { page: u32 },
    Search { page: u32, query: String },
    Details { id: String },
    Chapters { id: String },
    Pages { id: String },
}

#[derive(Default, Serialize)]
struct Manga {
    id: String,
    title: String,
    cover: Option<String>,
    description: Option<String>,
    authors: Vec<String>,
    artists: Vec<String>,
    genres: Vec<String>,
    status: Option<String>,
}

#[derive(Serialize)]
struct Catalog {
    items: Vec<Manga>,
    has_next: bool,
}

#[derive(Default, Serialize)]
struct Chapter {
    id: String,
    title: String,
    number: Option<f64>,
    updated_at: Option<String>,
    group: Option<String>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Output {
    Catalog(Catalog),
    Manga(Manga),
    Chapters(Vec<Chapter>),
    Pages(Vec<String>),
}

pub struct Reader {
    client: Client,
}

impl Reader {
    pub fn new() -> Result<Self> {
        let client = Client::builder()
            .user_agent(concat!("rustyoushi/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(25))
            .pool_max_idle_per_host(2)
            .build()?;
        Ok(Self { client })
    }

    pub fn execute(&self, source: Source, language: &str, action: Action) -> Result<String> {
        match &action {
            Action::Popular { page } | Action::Latest { page } | Action::Search { page, .. }
                if *page == 0 =>
            {
                return Err("Page numbers start at 1".into());
            }
            _ => {}
        }
        let output = match source {
            Source::MangaDex => dex::run(self, language, action),
            Source::Mangakakalot => box_sites::run(self, "https://www.mangagoku.com", action),
            Source::Manganato => box_sites::run(self, "https://www.manganato.gg", action),
            Source::MangaK => mangak::run(self, action),
            Source::MangaFire => fire::run(self, language, action),
        }?;
        Ok(serde_json::to_string(&output)?)
    }

    fn get(&self, url: Url, referer: Option<&str>) -> Result<(Url, Vec<u8>)> {
        let mut request = self.client.get(url);
        if let Some(referer) = referer {
            request = request.header("Referer", referer);
        }
        let response = request.send()?.error_for_status()?;
        let final_url = response.url().clone();
        let mut body = Vec::new();
        response.take(MAX_RESPONSE + 1).read_to_end(&mut body)?;
        if body.len() as u64 > MAX_RESPONSE {
            return Err("The site returned more than 16 MiB of data".into());
        }
        Ok((final_url, body))
    }

    fn json<T: DeserializeOwned>(&self, url: Url, referer: Option<&str>) -> Result<T> {
        let (_, body) = self.get(url, referer)?;
        Ok(serde_json::from_slice(&body)?)
    }
}

fn endpoint(base: &str, segments: &[&str]) -> Result<Url> {
    let mut url = Url::parse(base)?;
    url.path_segments_mut()
        .map_err(|_| "Invalid source URL")?
        .pop_if_empty()
        .extend(segments);
    Ok(url)
}

fn page_offset(page: u32, limit: u32) -> Result<String> {
    Ok((page - 1)
        .checked_mul(limit)
        .ok_or("Page number is too large")?
        .to_string())
}

fn identifier(id: &str) -> Result<&str> {
    if !id.is_empty()
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
    {
        return Ok(id);
    }
    Err("Invalid source identifier".into())
}

fn chapter_title(number: Option<&str>, title: Option<&str>) -> String {
    match (number, title.filter(|title| !title.trim().is_empty())) {
        (Some(number), Some(title)) => format!("Ch. {number} - {title}"),
        (Some(number), None) => format!("Ch. {number}"),
        (None, Some(title)) => title.to_owned(),
        (None, None) => "Oneshot".to_owned(),
    }
}

fn safe_join(base: &Url, reference: &str) -> Option<String> {
    if reference.trim().is_empty() {
        return None;
    }
    let url = base.join(reference).ok()?;
    matches!(url.scheme(), "https" | "http").then(|| url.into())
}
