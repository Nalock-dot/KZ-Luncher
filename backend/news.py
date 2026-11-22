"""Official Mojang Java Edition patch notes fetcher with disk caching."""

from __future__ import annotations

import json
import re
import time
import xml.etree.ElementTree as ET
from pathlib import Path
from typing import Any

from backend.mojang_api import create_http_session

PATCH_NOTES_URL = "https://launchercontent.mojang.com/v2/javaPatchNotes.json"
IMAGE_BASE_URL = "https://launchercontent.mojang.com"
NEWS_CACHE_TTL = 3600  # 1 hour

_SESSION = create_http_session(pool_size=4)
_HTML_TAG_RE = re.compile(r"<[^>]+>")


def _strip_html(html_text: str) -> str:
    text = _HTML_TAG_RE.sub(" ", html_text or "")
    return " ".join(text.split())


def fetch_minecraft_news(cache_dir: Path | None = None, limit: int = 8) -> list[dict[str, Any]]:
    """Fetch official Minecraft Java Edition patch notes, cached on disk for instant load."""
    cache_file = cache_dir / "mojang_news.json" if cache_dir else None
    raw_data: dict[str, Any] | None = None

    if cache_file and cache_file.exists():
        if time.time() - cache_file.stat().st_mtime < NEWS_CACHE_TTL:
            try:
                raw_data = json.loads(cache_file.read_text(encoding="utf-8"))
            except (json.JSONDecodeError, OSError):
                raw_data = None

    if raw_data is None:
        try:
            resp = _SESSION.get(PATCH_NOTES_URL, timeout=10)
            resp.raise_for_status()
            raw_data = resp.json()
            if cache_file:
                cache_file.parent.mkdir(parents=True, exist_ok=True)
                cache_file.write_text(json.dumps(raw_data), encoding="utf-8")
        except Exception:
            if cache_file and cache_file.exists():
                try:
                    raw_data = json.loads(cache_file.read_text(encoding="utf-8"))
                except Exception:
                    return []
            else:
                return []

    entries = raw_data.get("entries", [])[:limit]
    results: list[dict[str, Any]] = []
    for item in entries:
        img_url = item.get("image", {}).get("url", "")
        if img_url and not img_url.startswith("http"):
            img_url = IMAGE_BASE_URL + img_url
        results.append(
            {
                "id": item.get("id", ""),
                "title": item.get("title", ""),
                "version": item.get("version", ""),
                "type": item.get("type", "release"),
                "image": img_url,
                "content_path": item.get("contentPath", ""),
                "summary": _strip_html(item.get("body", ""))[:180],
                "body": item.get("body", ""),
            }
        )
    return results


def fetch_patch_note_body(content_path: str, cache_dir: Path | None = None) -> str:
    """Fetch full HTML patch notes body for a Mojang javaPatchNotes entry."""
    clean = content_path.strip().lstrip("/")
    if not clean or ".." in clean:
        return ""
    cache_file = cache_dir / "patchnotes" / f"{clean.replace('/', '_')}" if cache_dir else None
    if cache_file and cache_file.exists():
        try:
            data = json.loads(cache_file.read_text(encoding="utf-8"))
            return str(data.get("body", ""))
        except Exception:
            pass

    url = f"{IMAGE_BASE_URL}/v2/{clean}"
    try:
        resp = _SESSION.get(url, timeout=10)
        resp.raise_for_status()
        data = resp.json()
        if cache_file:
            cache_file.parent.mkdir(parents=True, exist_ok=True)
            cache_file.write_text(json.dumps(data), encoding="utf-8")
        return str(data.get("body", ""))
    except Exception:
        return ""


def fetch_trending_mods_news(cache_dir: Path | None = None, limit: int = 8) -> list[dict[str, Any]]:
    """Fetch major popular/recently-updated Minecraft mods from Modrinth as modding news."""
    cache_file = cache_dir / "modrinth_trending.json" if cache_dir else None
    raw_hits: list[dict[str, Any]] | None = None

    if cache_file and cache_file.exists():
        if time.time() - cache_file.stat().st_mtime < NEWS_CACHE_TTL:
            try:
                raw_hits = json.loads(cache_file.read_text(encoding="utf-8"))
            except (json.JSONDecodeError, OSError):
                raw_hits = None

    if raw_hits is None:
        try:
            resp = _SESSION.get(
                "https://api.modrinth.com/v2/search",
                params={
                    "facets": json.dumps([["project_type:mod"]]),
                    "index": "updated",
                    "limit": limit * 2,
                },
                timeout=10,
            )
            resp.raise_for_status()
            hits = resp.json().get("hits", [])
            # Prefer notable mods with high downloads among recently updated ones
            hits.sort(key=lambda h: h.get("downloads", 0), reverse=True)
            raw_hits = hits[:limit]
            if cache_file:
                cache_file.parent.mkdir(parents=True, exist_ok=True)
                cache_file.write_text(json.dumps(raw_hits), encoding="utf-8")
        except Exception:
            if cache_file and cache_file.exists():
                try:
                    raw_hits = json.loads(cache_file.read_text(encoding="utf-8"))
                except Exception:
                    return []
            else:
                return []

    results: list[dict[str, Any]] = []
    for h in (raw_hits or [])[:limit]:
        banner = h.get("featured_gallery") or ""
        versions = h.get("versions", [])
        latest_mc = versions[-1] if versions else h.get("latest_version", "")
        cats = [c for c in h.get("categories", []) if c not in ("fabric", "forge", "neoforge", "quilt")][:3]
        loaders = [c for c in h.get("categories", []) if c in ("fabric", "forge", "neoforge", "quilt")]
        results.append(
            {
                "project_id": h.get("project_id", ""),
                "slug": h.get("slug", ""),
                "title": h.get("title", ""),
                "author": h.get("author", ""),
                "downloads": int(h.get("downloads", 0)),
                "follows": int(h.get("follows", 0)),
                "latest_version": latest_mc,
                "date_modified": str(h.get("date_modified", ""))[:10],
                "image": banner,
                "icon_url": h.get("icon_url") or "",
                "categories": cats,
                "loaders": loaders,
                "summary": h.get("description", ""),
                "url": f"https://modrinth.com/mod/{h.get('slug', '')}",
            }
        )
    return results


DEFAULT_YT_CHANNELS: tuple[str, ...] = (
    "UC1sELGmy5jp5fQUugmuYlXQ",  # Official Minecraft YouTube
)


def parse_youtube_atom_feed(xml_text: str, limit: int = 6) -> list[dict[str, Any]]:
    """Parse a public YouTube Atom XML feed into clean long-form video cards (excluding Shorts)."""
    ns = {
        "atom": "http://www.w3.org/2005/Atom",
        "yt": "http://www.youtube.com/xml/schemas/2015",
        "media": "http://search.yahoo.com/mrss/",
    }
    root = ET.fromstring(xml_text)
    channel_title = (root.findtext("atom:title", default="YouTube", namespaces=ns) or "YouTube").strip()
    videos: list[dict[str, Any]] = []

    for entry in root.findall("atom:entry", ns):
        video_id = entry.findtext("yt:videoId", default="", namespaces=ns) or ""
        title = (entry.findtext("atom:title", default="", namespaces=ns) or "").strip()
        published = (entry.findtext("atom:published", default="", namespaces=ns) or "")[:10]
        link_el = entry.find("atom:link", ns)
        watch_url = link_el.attrib.get("href", "") if link_el is not None else f"https://www.youtube.com/watch?v={video_id}"
        desc_el = entry.find("media:group/media:description", ns)
        desc = (desc_el.text or "").strip() if desc_el is not None else ""

        # Filter out YouTube Shorts (/shorts/ URLs or #shorts tag) so only full videos appear
        if "/shorts/" in watch_url.lower() or "#short" in title.lower() or "#short" in desc.lower():
            continue

        thumb = f"https://i.ytimg.com/vi/{video_id}/hqdefault.jpg" if video_id else ""
        if not video_id or not title:
            continue
        videos.append(
            {
                "video_id": video_id,
                "title": title,
                "channel": channel_title,
                "published": published,
                "image": thumb,
                "summary": " ".join(desc.split())[:180],
                "url": watch_url,
            }
        )
        if len(videos) >= limit:
            break
    return videos


def fetch_youtube_videos(cache_dir: Path | None = None, limit: int = 6) -> list[dict[str, Any]]:
    """Fetch latest official Minecraft YouTube long-form videos via public Atom RSS feeds."""
    cache_file = cache_dir / "youtube_long_videos.json" if cache_dir else None
    if cache_file and cache_file.exists():
        if time.time() - cache_file.stat().st_mtime < NEWS_CACHE_TTL:
            try:
                return json.loads(cache_file.read_text(encoding="utf-8"))[:limit]
            except Exception:
                pass

    all_videos: list[dict[str, Any]] = []
    for cid in DEFAULT_YT_CHANNELS:
        try:
            resp = _SESSION.get(f"https://www.youtube.com/feeds/videos.xml?channel_id={cid}", timeout=10)
            resp.raise_for_status()
            all_videos.extend(parse_youtube_atom_feed(resp.text, limit=limit))
        except Exception:
            continue

    all_videos.sort(key=lambda v: v.get("published", ""), reverse=True)
    selected = all_videos[:limit]
    if selected and cache_file:
        cache_file.parent.mkdir(parents=True, exist_ok=True)
        cache_file.write_text(json.dumps(selected), encoding="utf-8")
    elif not selected and cache_file and cache_file.exists():
        try:
            return json.loads(cache_file.read_text(encoding="utf-8"))[:limit]
        except Exception:
            return []
    return selected


CURSEFORGE_BLOG_RSS = "https://blog.curseforge.com/rss/"
MC_COMMUNITY_RSS = "https://www.minecraft.net/en-us/feeds/community-content/rss"
_IMG_SRC_RE = re.compile(r'<img[^>]+src=["\']([^"\']+)["\']', re.IGNORECASE)


def parse_rss_feed(xml_text: str, source_label: str = "CurseForge", limit: int = 6) -> list[dict[str, Any]]:
    """Parse standard RSS 2.0 XML (e.g. blog.curseforge.com/rss/) into clean news cards."""
    ns = {
        "media": "http://search.yahoo.com/mrss/",
        "content": "http://purl.org/rss/1.0/modules/content/",
    }
    root = ET.fromstring(xml_text)
    channel = root.find("channel")
    if channel is None:
        return []

    items: list[dict[str, Any]] = []
    for item in channel.findall("item")[:limit]:
        title = (item.findtext("title") or "").strip()
        link = (item.findtext("link") or "").strip()
        pub_date = (item.findtext("pubDate") or "")[:16].strip()
        desc_raw = item.findtext("description") or item.findtext("content:encoded", namespaces=ns) or ""

        image = ""
        media_el = item.find("media:content", ns)
        if media_el is not None:
            image = media_el.attrib.get("url", "")
        if not image:
            enclosure = item.find("enclosure")
            if enclosure is not None and "image" in enclosure.attrib.get("type", ""):
                image = enclosure.attrib.get("url", "")
        if not image:
            m = _IMG_SRC_RE.search(desc_raw)
            if m:
                image = m.group(1)

        summary = _strip_html(desc_raw)[:180]
        if not title:
            continue
        items.append(
            {
                "title": title,
                "source": source_label,
                "published": pub_date,
                "image": image,
                "summary": summary,
                "body": desc_raw,
                "url": link,
            }
        )
    return items


def fetch_curseforge_blog_news(cache_dir: Path | None = None, limit: int = 6) -> list[dict[str, Any]]:
    """Fetch official CurseForge blog / Minecraft community articles via public RSS."""
    cache_file = cache_dir / "curseforge_news.json" if cache_dir else None
    if cache_file and cache_file.exists():
        if time.time() - cache_file.stat().st_mtime < NEWS_CACHE_TTL:
            try:
                return json.loads(cache_file.read_text(encoding="utf-8"))[:limit]
            except Exception:
                pass

    for url, label in ((CURSEFORGE_BLOG_RSS, "CurseForge"), (MC_COMMUNITY_RSS, "Minecraft.net")):
        try:
            resp = _SESSION.get(url, timeout=10)
            resp.raise_for_status()
            parsed = parse_rss_feed(resp.text, source_label=label, limit=limit)
            if parsed:
                if cache_file:
                    cache_file.parent.mkdir(parents=True, exist_ok=True)
                    cache_file.write_text(json.dumps(parsed), encoding="utf-8")
                return parsed
        except Exception:
            continue

    if cache_file and cache_file.exists():
        try:
            return json.loads(cache_file.read_text(encoding="utf-8"))[:limit]
        except Exception:
            return []
    return []
