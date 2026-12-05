use std::collections::HashSet;
use std::sync::LazyLock;

use feed_rs::model::{Entry, Feed};
use feed_rs::parser;
use html_escape::decode_html_entities;
use laravel::http::client;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::stream::{self, StreamExt};
use laravel::time::Timestamp;
use regex::Regex;
use url::Url;

use crate::models::{Article, ArticleClick, BlacklistedKeyword, RssSource};

pub const USER_AGENT: &str = "Mozilla/5.0 (compatible; FreeBeritaBot/1.0; +https://freeberita.id)";
pub const FETCH_TIMEOUT_SECS: i64 = 7;
pub const FETCH_CONCURRENCY: usize = 8;
pub const RETENTION_DAYS: i64 = 7;
pub const HIDDEN_RETENTION_DAYS: i64 = 30;
pub const CLICKS_RETENTION_HOURS: i64 = 48;

static SCRIPT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<script\b[^>]*>.*?</script>").expect("valid script regex"));
static STYLE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<style\b[^>]*>.*?</style>").expect("valid style regex"));
static BLOCK_BREAK_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)</?(p|div|br|li|h[1-6]|blockquote|tr)[^>]*>").expect("valid break regex"));
static HTML_TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<[^>]+>").expect("valid tag regex"));
static IMG_SRC_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)<img\b[^>]*?\bsrc\s*=\s*(?:"([^"]+)"|'([^']+)'|([^\s"'=<>`]+))"#).expect("valid img src regex")
});
static WHITESPACE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").expect("valid whitespace regex"));

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SyncReport {
    pub sources_checked: usize,
    pub sources_succeeded: usize,
    pub sources_failed: usize,
    pub articles_inserted: usize,
    pub articles_skipped: usize,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CleanupReport {
    pub articles_deleted: u64,
    pub hidden_articles_deleted: u64,
    pub clicks_deleted: u64,
}

struct FetchedSource {
    source: RssSource,
    result: Result<Feed, String>,
}

pub async fn sync_all_sources() -> laravel::Result<SyncReport> {
    let sources = RssSource::query()
        .filter(RssSource::is_active.eq(true))
        .order_by(RssSource::id)
        .get()
        .await?;

    let mut report = SyncReport {
        sources_checked: sources.len(),
        ..Default::default()
    };

    if sources.is_empty() {
        return Ok(report);
    }

    let blacklist_patterns = load_blacklist_patterns().await?;

    let fetched: Vec<FetchedSource> = stream::iter(sources)
        .map(|source| async move {
            let result = fetch_and_parse_feed(&source.rss_url).await;
            FetchedSource { source, result }
        })
        .buffered(FETCH_CONCURRENCY)
        .collect()
        .await;

    for item in fetched {
        process_fetched_source(item, &blacklist_patterns, &mut report).await?;
    }

    Ok(report)
}

pub async fn sync_single_source(source: RssSource) -> laravel::Result<SyncReport> {
    let blacklist_patterns = load_blacklist_patterns().await?;
    let result = fetch_and_parse_feed(&source.rss_url).await;

    let mut report = SyncReport {
        sources_checked: 1,
        ..Default::default()
    };

    process_fetched_source(FetchedSource { source, result }, &blacklist_patterns, &mut report).await?;

    Ok(report)
}

pub async fn cleanup_expired_data() -> laravel::Result<CleanupReport> {
    let now = laravel::now();
    let cutoff_7d = now.minus(RETENTION_DAYS.days()).timestamp();
    let cutoff_30d = now.minus(HIDDEN_RETENTION_DAYS.days()).timestamp();
    let cutoff_48h = now.minus(CLICKS_RETENTION_HOURS.hours()).timestamp();

    let articles_deleted = Article::query()
        .filter(
            Article::is_manual.eq(false)
                & Article::is_pinned.eq(false)
                & Article::is_hidden.eq(false)
                & Article::published_at.lt(cutoff_7d),
        )
        .delete()
        .await?;

    let hidden_articles_deleted = Article::query()
        .filter(
            Article::is_manual.eq(false)
                & Article::is_pinned.eq(false)
                & Article::is_hidden.eq(true)
                & Article::published_at.lt(cutoff_30d),
        )
        .delete()
        .await?;

    let clicks_deleted = ArticleClick::query()
        .filter(ArticleClick::clicked_at.lt(cutoff_48h))
        .delete()
        .await?;

    Ok(CleanupReport {
        articles_deleted,
        hidden_articles_deleted,
        clicks_deleted,
    })
}

async fn load_blacklist_patterns() -> laravel::Result<Vec<Regex>> {
    let keywords: Vec<String> = BlacklistedKeyword::all()
        .await?
        .into_iter()
        .map(|row| row.keyword)
        .collect();

    Ok(build_blacklist_regexes(&keywords))
}

async fn fetch_and_parse_feed(url: &str) -> Result<Feed, String> {
    let response = client::get(url)
        .header("user-agent", USER_AGENT)
        .header(
            "accept",
            "application/rss+xml, application/atom+xml, application/xml, text/xml, */*",
        )
        .timeout(FETCH_TIMEOUT_SECS.seconds())
        .send()
        .await
        .map_err(|err| format!("Request failed: {err}"))?;

    if !response.successful() {
        return Err(format!("HTTP {}", response.status()));
    }

    parser::parse(response.bytes().as_ref()).map_err(|err| format!("XML parse failed: {err}"))
}

async fn process_fetched_source(
    fetched: FetchedSource,
    blacklist_patterns: &[Regex],
    report: &mut SyncReport,
) -> laravel::Result<()> {
    let mut source = fetched.source;
    let now = laravel::now();
    let now_ts = now.timestamp();
    let cutoff_7d = now.minus(RETENTION_DAYS.days()).timestamp();

    match fetched.result {
        Err(err) => {
            report.sources_failed += 1;
            let trimmed_err: String = err.chars().take(500).collect();

            update!(source {
                last_synced_at: Some(now_ts),
                last_status: Some("ERROR".to_string()),
                last_error: Some(trimmed_err),
            })
            .await?;
        }
        Ok(feed) => {
            report.sources_succeeded += 1;
            let mut seen_links = HashSet::new();

            for entry in &feed.entries {
                if insert_entry_if_eligible(entry, &source, now_ts, cutoff_7d, blacklist_patterns, &mut seen_links)
                    .await?
                {
                    report.articles_inserted += 1;
                } else {
                    report.articles_skipped += 1;
                }
            }

            update!(source {
                last_synced_at: Some(now_ts),
                last_status: Some("SUCCESS".to_string()),
                last_error: None::<String>,
            })
            .await?;
        }
    }

    Ok(())
}

async fn insert_entry_if_eligible(
    entry: &Entry,
    source: &RssSource,
    now_ts: Timestamp,
    cutoff_7d: Timestamp,
    blacklist_patterns: &[Regex],
    seen_links: &mut HashSet<String>,
) -> laravel::Result<bool> {
    let Some(raw_title) = entry.title.as_ref().map(|t| t.content.as_str()) else {
        return Ok(false);
    };
    let title = sanitize_html_to_text(raw_title);
    if title.is_empty() {
        return Ok(false);
    }

    let Some(link) = entry
        .links
        .first()
        .map(|l| l.href.trim().to_string())
        .filter(|l| !l.is_empty() && (l.starts_with("http://") || l.starts_with("https://")))
    else {
        return Ok(false);
    };

    if !seen_links.insert(link.clone()) {
        return Ok(false);
    }

    let published_at = extract_published_at(entry, now_ts);
    if published_at < cutoff_7d {
        return Ok(false);
    }

    let raw_summary = entry.summary.as_ref().map(|s| s.content.as_str()).unwrap_or("");
    let raw_content = entry.content.as_ref().and_then(|c| c.body.as_deref()).unwrap_or("");

    let summary_source = if !raw_summary.trim().is_empty() {
        raw_summary
    } else {
        raw_content
    };
    let mut summary = sanitize_html_to_text(summary_source);
    summary = truncate_at_word_boundary(&summary, 600);

    if text_matches_blacklist(&title, blacklist_patterns) || text_matches_blacklist(&summary, blacklist_patterns) {
        return Ok(false);
    }

    if Article::query().filter(Article::link.eq(&link)).exists().await? {
        return Ok(false);
    }

    let thumbnail = extract_thumbnail(entry, raw_summary, raw_content);
    let slug = build_slug(&title);

    match create!(Article {
        title: title,
        slug: slug,
        link: Some(link),
        summary: summary,
        content: None::<String>,
        thumbnail: thumbnail,
        source_name: source.name.clone(),
        author_name: None::<String>,
        category_id: source.category_id,
        admin_id: None::<i64>,
        published_at: published_at,
        is_manual: false,
        is_pinned: false,
        is_hidden: false,
    })
    .await
    {
        Ok(_) => Ok(true),
        // Guard against concurrent syncs inserting the same unique link simultaneously...
        Err(err) if is_unique_violation(&err) => Ok(false),
        Err(err) => Err(err),
    }
}

fn is_unique_violation(err: &laravel::Error) -> bool {
    let msg = err.to_string().to_ascii_lowercase();
    msg.contains("unique constraint") || msg.contains("duplicate")
}

fn extract_published_at(entry: &Entry, fallback: Timestamp) -> Timestamp {
    entry
        .published
        .as_ref()
        .or(entry.updated.as_ref())
        .and_then(|zoned| Timestamp::from_second(zoned.timestamp().as_second()).ok())
        .unwrap_or(fallback)
}

fn extract_thumbnail(entry: &Entry, raw_summary: &str, raw_content: &str) -> Option<String> {
    for media in &entry.media {
        for thumb in &media.thumbnails {
            let url = thumb.image.uri.trim();
            if is_valid_non_gif_image_url(url) {
                return Some(url.to_string());
            }
        }

        for content in &media.content {
            if let Some(media_type) = &content.content_type {
                let type_str = media_type.to_string().to_ascii_lowercase();
                if !type_str.starts_with("image/") || type_str == "image/gif" {
                    continue;
                }
            }

            if let Some(url) = &content.url
                && is_valid_non_gif_image_url(url.as_str())
            {
                return Some(url.to_string());
            }
        }
    }

    extract_img_src_from_html(raw_summary).or_else(|| extract_img_src_from_html(raw_content))
}

pub fn extract_img_src_from_html(html: &str) -> Option<String> {
    for caps in IMG_SRC_RE.captures_iter(html) {
        let raw_url = caps
            .get(1)
            .or_else(|| caps.get(2))
            .or_else(|| caps.get(3))
            .map(|m| decode_html_entities(m.as_str()).trim().to_string());

        if let Some(url) = raw_url
            && is_valid_non_gif_image_url(&url)
        {
            return Some(url);
        }
    }

    None
}

pub fn is_valid_non_gif_image_url(raw_url: &str) -> bool {
    let trimmed = raw_url.trim();
    if trimmed.is_empty() {
        return false;
    }

    let Ok(parsed) = Url::parse(trimmed) else {
        return false;
    };

    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return false;
    }

    let lower = trimmed.to_ascii_lowercase();
    let path_lower = parsed.path().to_ascii_lowercase();

    if path_lower.ends_with(".gif")
        || lower.contains("image/gif")
        || lower.contains("format=gif")
        || lower.contains("fm=gif")
    {
        return false;
    }

    // Reject common 1x1 RSS tracking beacons...
    let blocked_tokens = ["1x1", "feedburner", "doubleclick", "scorecardresearch"];
    !blocked_tokens.iter().any(|token| lower.contains(token))
}

pub fn sanitize_html_to_text(raw: &str) -> String {
    let without_scripts = SCRIPT_RE.replace_all(raw, " ");
    let without_styles = STYLE_RE.replace_all(&without_scripts, " ");
    let with_breaks = BLOCK_BREAK_RE.replace_all(&without_styles, " ");
    let without_tags = HTML_TAG_RE.replace_all(&with_breaks, "");
    let decoded = decode_html_entities(&without_tags);
    let normalized = decoded.replace('\u{a0}', " ");

    WHITESPACE_RE.replace_all(&normalized, " ").trim().to_string()
}

pub fn build_blacklist_regexes(keywords: &[String]) -> Vec<Regex> {
    keywords
        .iter()
        .filter_map(|kw| {
            let trimmed = kw.trim();
            if trimmed.is_empty() {
                return None;
            }
            let escaped = regex::escape(trimmed);
            let pattern = format!(r"(?i)(?:^|[^\p{{L}}\p{{N}}_]){escaped}(?:$|[^\p{{L}}\p{{N}}_])");
            Regex::new(&pattern).ok()
        })
        .collect()
}

pub fn text_matches_blacklist(text: &str, patterns: &[Regex]) -> bool {
    patterns.iter().any(|regex| regex.is_match(text))
}

fn build_slug(title: &str) -> String {
    let slug = title.ascii().slug();
    let trimmed: String = slug.chars().take(180).collect();
    if trimmed.is_empty() {
        "berita".to_string()
    } else {
        trimmed
    }
}

fn truncate_at_word_boundary(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_string();
    }

    let truncated: String = text.chars().take(max_chars).collect();
    if let Some(last_space) = truncated.rfind(' ')
        && last_space > max_chars / 2
    {
        return format!("{}...", truncated[..last_space].trim_end());
    }

    format!("{}...", truncated.trim_end())
}
