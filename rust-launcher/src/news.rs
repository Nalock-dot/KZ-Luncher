//! Official Mojang Java patch notes, Modrinth trending mods, YouTube Atom & CurseForge RSS feeds.

use crate::http_util::{get_json, get_text, http_agent};
use regex::Regex;
use roxmltree::Document;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use std::sync::OnceLock;
use std::time::SystemTime;

const PATCH_NOTES_URL: &str = "https://launchercontent.mojang.com/v2/javaPatchNotes.json";
const IMAGE_BASE_URL: &str = "https://launchercontent.mojang.com";
const NEWS_CACHE_TTL_SECS: u64 = 3600;
const DEFAULT_YT_CHANNELS: &[&str] = &["UC1sELGmy5jp5fQUugmuYlXQ"];
const CURSEFORGE_BLOG_RSS: &str = "https://blog.curseforge.com/rss/";
const MC_COMMUNITY_RSS: &str = "https://www.minecraft.net/en-us/feeds/community-content/rss";

fn strip_html(html: &str) -> String {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"<[^>]+>").unwrap());
    let cleaned = re.replace_all(html, " ");
    cleaned.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn is_cache_fresh(path: &Path) -> bool {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| SystemTime::now().duration_since(t).ok())
        .map(|d| d.as_secs() < NEWS_CACHE_TTL_SECS)
        .unwrap_or(false)
}

pub fn fetch_minecraft_news(cache_dir: Option<&Path>, limit: usize) -> Vec<Value> {
    let cache_file = cache_dir.map(|d| d.join("mojang_news.json"));
    let mut raw_data: Option<Value> = None;

    if let Some(cf) = &cache_file {
        if is_cache_fresh(cf) {
            raw_data = fs::read_to_string(cf)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok());
        }
    }

    if raw_data.is_none() {
        match get_json(PATCH_NOTES_URL, 10) {
            Ok(data) => {
                if let Some(cf) = &cache_file {
                    if let Some(p) = cf.parent() {
                        let _ = fs::create_dir_all(p);
                    }
                    if let Ok(s) = serde_json::to_string(&data) {
                        let _ = fs::write(cf, s);
                    }
                }
                raw_data = Some(data);
            }
            Err(_) => {
                if let Some(cf) = &cache_file {
                    raw_data = fs::read_to_string(cf)
                        .ok()
                        .and_then(|s| serde_json::from_str(&s).ok());
                }
            }
        }
    }

    let Some(data) = raw_data else {
        return vec![];
    };
    let entries = data
        .get("entries")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    entries
        .into_iter()
        .take(limit)
        .map(|item| {
            let raw_img = item
                .pointer("/image/url")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let img_url = if !raw_img.is_empty() && !raw_img.starts_with("http") {
                format!("{IMAGE_BASE_URL}{raw_img}")
            } else {
                raw_img.to_string()
            };
            let body = item.get("body").and_then(|v| v.as_str()).unwrap_or("");
            let summary: String = strip_html(body).chars().take(180).collect();
            json!({
                "id": item.get("id").and_then(|v| v.as_str()).unwrap_or(""),
                "title": item.get("title").and_then(|v| v.as_str()).unwrap_or(""),
                "version": item.get("version").and_then(|v| v.as_str()).unwrap_or(""),
                "type": item.get("type").and_then(|v| v.as_str()).unwrap_or("release"),
                "image": img_url,
                "content_path": item.get("contentPath").and_then(|v| v.as_str()).unwrap_or(""),
                "summary": summary,
                "body": body,
            })
        })
        .collect()
}

pub fn fetch_patch_note_body(content_path: &str, cache_dir: Option<&Path>) -> String {
    let clean = content_path.trim().trim_start_matches('/');
    if clean.is_empty() || clean.contains("..") {
        return String::new();
    }
    let cache_file = cache_dir.map(|d| d.join("patchnotes").join(clean.replace('/', "_")));
    if let Some(cf) = &cache_file {
        if let Ok(txt) = fs::read_to_string(cf) {
            if let Ok(v) = serde_json::from_str::<Value>(&txt) {
                return v.get("body").and_then(|b| b.as_str()).unwrap_or("").to_string();
            }
        }
    }
    let url = format!("{IMAGE_BASE_URL}/v2/{clean}");
    if let Ok(data) = get_json(&url, 10) {
        if let Some(cf) = &cache_file {
            if let Some(p) = cf.parent() {
                let _ = fs::create_dir_all(p);
            }
            if let Ok(s) = serde_json::to_string(&data) {
                let _ = fs::write(cf, s);
            }
        }
        return data
            .get("body")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
    }
    String::new()
}

pub fn fetch_trending_mods_news(cache_dir: Option<&Path>, limit: usize) -> Vec<Value> {
    let cache_file = cache_dir.map(|d| d.join("modrinth_trending.json"));
    let mut raw_hits: Option<Vec<Value>> = None;

    if let Some(cf) = &cache_file {
        if is_cache_fresh(cf) {
            raw_hits = fs::read_to_string(cf)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok());
        }
    }

    if raw_hits.is_none() {
        let lim = (limit * 2).to_string();
        let resp = http_agent(10)
            .get("https://api.modrinth.com/v2/search")
            .query("facets", r#"[["project_type:mod"]]"#)
            .query("index", "updated")
            .query("limit", &lim)
            .call();
        if let Ok(r) = resp {
            if let Ok(data) = r.into_json::<Value>() {
                let mut hits = data
                    .get("hits")
                    .and_then(|v| v.as_array())
                    .cloned()
                    .unwrap_or_default();
                hits.sort_by(|a, b| {
                    let da = a.get("downloads").and_then(|v| v.as_u64()).unwrap_or(0);
                    let db = b.get("downloads").and_then(|v| v.as_u64()).unwrap_or(0);
                    db.cmp(&da)
                });
                hits.truncate(limit);
                if let Some(cf) = &cache_file {
                    if let Some(p) = cf.parent() {
                        let _ = fs::create_dir_all(p);
                    }
                    if let Ok(s) = serde_json::to_string(&hits) {
                        let _ = fs::write(cf, s);
                    }
                }
                raw_hits = Some(hits);
            }
        } else if let Some(cf) = &cache_file {
            raw_hits = fs::read_to_string(cf)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok());
        }
    }

    let loader_names = ["fabric", "forge", "neoforge", "quilt"];
    raw_hits
        .unwrap_or_default()
        .into_iter()
        .take(limit)
        .map(|h| {
            let slug = h.get("slug").and_then(|v| v.as_str()).unwrap_or("");
            let latest_mc = h
                .get("versions")
                .and_then(|v| v.as_array())
                .and_then(|a| a.last())
                .and_then(|v| v.as_str())
                .or_else(|| h.get("latest_version").and_then(|v| v.as_str()))
                .unwrap_or("");
            let all_cats: Vec<String> = h
                .get("categories")
                .and_then(|v| v.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            let cats: Vec<String> = all_cats
                .iter()
                .filter(|c| !loader_names.contains(&c.as_str()))
                .take(3)
                .cloned()
                .collect();
            let loaders: Vec<String> = all_cats
                .iter()
                .filter(|c| loader_names.contains(&c.as_str()))
                .cloned()
                .collect();
            let date_mod: String = h
                .get("date_modified")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .chars()
                .take(10)
                .collect();
            json!({
                "project_id": h.get("project_id").and_then(|v| v.as_str()).unwrap_or(""),
                "slug": slug,
                "title": h.get("title").and_then(|v| v.as_str()).unwrap_or(""),
                "author": h.get("author").and_then(|v| v.as_str()).unwrap_or(""),
                "downloads": h.get("downloads").and_then(|v| v.as_u64()).unwrap_or(0),
                "follows": h.get("follows").and_then(|v| v.as_u64()).unwrap_or(0),
                "latest_version": latest_mc,
                "date_modified": date_mod,
                "image": h.get("featured_gallery").and_then(|v| v.as_str()).unwrap_or(""),
                "icon_url": h.get("icon_url").and_then(|v| v.as_str()).unwrap_or(""),
                "categories": cats,
                "loaders": loaders,
                "summary": h.get("description").and_then(|v| v.as_str()).unwrap_or(""),
                "url": format!("https://modrinth.com/mod/{slug}"),
            })
        })
        .collect()
}

pub fn parse_youtube_atom_feed(xml_text: &str, limit: usize) -> Vec<Value> {
    let Ok(doc) = Document::parse(xml_text) else {
        return vec![];
    };
    let root = doc.root_element();
    let channel_title = root
        .children()
        .find(|n| n.is_element() && n.tag_name().name() == "title")
        .and_then(|n| n.text())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "YouTube".to_string());

    let mut videos = Vec::new();
    for entry in root
        .children()
        .filter(|n| n.is_element() && n.tag_name().name() == "entry")
    {
        let video_id = entry
            .children()
            .find(|n| n.is_element() && n.tag_name().name() == "videoId")
            .and_then(|n| n.text())
            .unwrap_or("")
            .trim()
            .to_string();
        let title = entry
            .children()
            .find(|n| n.is_element() && n.tag_name().name() == "title")
            .and_then(|n| n.text())
            .unwrap_or("")
            .trim()
            .to_string();
        let published: String = entry
            .children()
            .find(|n| n.is_element() && n.tag_name().name() == "published")
            .and_then(|n| n.text())
            .unwrap_or("")
            .chars()
            .take(10)
            .collect();
        let watch_url = entry
            .children()
            .find(|n| n.is_element() && n.tag_name().name() == "link")
            .and_then(|n| n.attribute("href"))
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("https://www.youtube.com/watch?v={video_id}"));
        let desc = entry
            .descendants()
            .find(|n| n.is_element() && n.tag_name().name() == "description")
            .and_then(|n| n.text())
            .unwrap_or("")
            .trim()
            .to_string();

        if watch_url.to_ascii_lowercase().contains("/shorts/")
            || title.to_ascii_lowercase().contains("#short")
            || desc.to_ascii_lowercase().contains("#short")
        {
            continue;
        }
        if video_id.is_empty() || title.is_empty() {
            continue;
        }
        let summary: String = desc
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(180)
            .collect();
        videos.push(json!({
            "video_id": video_id,
            "title": title,
            "channel": channel_title,
            "published": published,
            "image": format!("https://i.ytimg.com/vi/{video_id}/hqdefault.jpg"),
            "summary": summary,
            "url": watch_url,
        }));
        if videos.len() >= limit {
            break;
        }
    }
    videos
}

pub fn fetch_youtube_videos(cache_dir: Option<&Path>, limit: usize) -> Vec<Value> {
    let cache_file = cache_dir.map(|d| d.join("youtube_long_videos.json"));
    if let Some(cf) = &cache_file {
        if is_cache_fresh(cf) {
            if let Ok(txt) = fs::read_to_string(cf) {
                if let Ok(arr) = serde_json::from_str::<Vec<Value>>(&txt) {
                    return arr.into_iter().take(limit).collect();
                }
            }
        }
    }

    let mut all_videos = Vec::new();
    for cid in DEFAULT_YT_CHANNELS {
        let url = format!("https://www.youtube.com/feeds/videos.xml?channel_id={cid}");
        if let Ok(xml) = get_text(&url, 10) {
            all_videos.extend(parse_youtube_atom_feed(&xml, limit));
        }
    }
    all_videos.sort_by(|a, b| {
        let pa = a.get("published").and_then(|v| v.as_str()).unwrap_or("");
        let pb = b.get("published").and_then(|v| v.as_str()).unwrap_or("");
        pb.cmp(pa)
    });
    all_videos.truncate(limit);

    if !all_videos.is_empty() {
        if let Some(cf) = &cache_file {
            if let Some(p) = cf.parent() {
                let _ = fs::create_dir_all(p);
            }
            if let Ok(s) = serde_json::to_string(&all_videos) {
                let _ = fs::write(cf, s);
            }
        }
    } else if let Some(cf) = &cache_file {
        if let Ok(txt) = fs::read_to_string(cf) {
            if let Ok(arr) = serde_json::from_str::<Vec<Value>>(&txt) {
                return arr.into_iter().take(limit).collect();
            }
        }
    }
    all_videos
}

pub fn parse_rss_feed(xml_text: &str, source_label: &str, limit: usize) -> Vec<Value> {
    static IMG_RE: OnceLock<Regex> = OnceLock::new();
    let img_re = IMG_RE.get_or_init(|| Regex::new(r#"(?i)<img[^>]+src=["']([^"']+)["']"#).unwrap());

    let Ok(doc) = Document::parse(xml_text) else {
        return vec![];
    };
    let Some(channel) = doc
        .root_element()
        .children()
        .find(|n| n.is_element() && n.tag_name().name() == "channel")
    else {
        return vec![];
    };

    let mut items = Vec::new();
    for item in channel
        .children()
        .filter(|n| n.is_element() && n.tag_name().name() == "item")
        .take(limit)
    {
        let title = item
            .children()
            .find(|n| n.is_element() && n.tag_name().name() == "title")
            .and_then(|n| n.text())
            .unwrap_or("")
            .trim()
            .to_string();
        if title.is_empty() {
            continue;
        }
        let link = item
            .children()
            .find(|n| n.is_element() && n.tag_name().name() == "link")
            .and_then(|n| n.text())
            .unwrap_or("")
            .trim()
            .to_string();
        let pub_date: String = item
            .children()
            .find(|n| n.is_element() && n.tag_name().name() == "pubDate")
            .and_then(|n| n.text())
            .unwrap_or("")
            .chars()
            .take(16)
            .collect::<String>()
            .trim()
            .to_string();
        let desc_raw = item
            .children()
            .find(|n| n.is_element() && n.tag_name().name() == "description")
            .and_then(|n| n.text())
            .or_else(|| {
                item.children()
                    .find(|n| n.is_element() && n.tag_name().name() == "encoded")
                    .and_then(|n| n.text())
            })
            .unwrap_or("")
            .to_string();

        let mut image = item
            .children()
            .find(|n| n.is_element() && n.tag_name().name() == "content")
            .and_then(|n| n.attribute("url"))
            .unwrap_or("")
            .to_string();
        if image.is_empty() {
            if let Some(enc) = item
                .children()
                .find(|n| n.is_element() && n.tag_name().name() == "enclosure")
            {
                if enc.attribute("type").unwrap_or("").contains("image") {
                    image = enc.attribute("url").unwrap_or("").to_string();
                }
            }
        }
        if image.is_empty() {
            if let Some(c) = img_re.captures(&desc_raw) {
                image = c[1].to_string();
            }
        }

        let summary: String = strip_html(&desc_raw).chars().take(180).collect();
        items.push(json!({
            "title": title,
            "source": source_label,
            "published": pub_date,
            "image": image,
            "summary": summary,
            "body": desc_raw,
            "url": link,
        }));
    }
    items
}

pub fn fetch_curseforge_blog_news(cache_dir: Option<&Path>, limit: usize) -> Vec<Value> {
    let cache_file = cache_dir.map(|d| d.join("curseforge_news.json"));
    if let Some(cf) = &cache_file {
        if is_cache_fresh(cf) {
            if let Ok(txt) = fs::read_to_string(cf) {
                if let Ok(arr) = serde_json::from_str::<Vec<Value>>(&txt) {
                    return arr.into_iter().take(limit).collect();
                }
            }
        }
    }

    for (url, label) in [
        (CURSEFORGE_BLOG_RSS, "CurseForge"),
        (MC_COMMUNITY_RSS, "Minecraft.net"),
    ] {
        if let Ok(xml) = get_text(url, 10) {
            let parsed = parse_rss_feed(&xml, label, limit);
            if !parsed.is_empty() {
                if let Some(cf) = &cache_file {
                    if let Some(p) = cf.parent() {
                        let _ = fs::create_dir_all(p);
                    }
                    if let Ok(s) = serde_json::to_string(&parsed) {
                        let _ = fs::write(cf, s);
                    }
                }
                return parsed;
            }
        }
    }

    if let Some(cf) = &cache_file {
        if let Ok(txt) = fs::read_to_string(cf) {
            if let Ok(arr) = serde_json::from_str::<Vec<Value>>(&txt) {
                return arr.into_iter().take(limit).collect();
            }
        }
    }
    vec![]
}
