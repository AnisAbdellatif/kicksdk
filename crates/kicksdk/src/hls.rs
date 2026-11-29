//! Reading the HLS playlists Kick serves a live channel through (AWS IVS), as
//! pure text transforms: nothing here touches the network.
//!
//! A channel's [`WebsiteChannel::playback_url`](crate::website::WebsiteChannel)
//! is a **master** playlist: read it with [`parse_master`] and hand a player
//! one variant's own playlist, never the master (FFmpeg's demuxer downloads
//! the segments of *every* variant in a master it is given). IVS lists the
//! segment still being encoded as `#EXT-X-PREFETCH`, which FFmpeg ignores;
//! [`rewrite_prefetch`] turns those into ordinary segments so a player
//! starts at the live edge instead of a few segments behind it.

use serde::Serialize;
use std::fmt::Write;

/// One rung of a master playlist's ladder.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct HlsVariant {
    /// The variant's own playlist, absolute. Signed: treat it like the master.
    pub url: String,
    /// The rendition's group id (`chunked` for the source, `720p60`, ...):
    /// stable across resolves, where the signed URL is not. Falls back to the
    /// resolution, then the URL.
    pub id: String,
    /// `BANDWIDTH`, bits per second.
    pub bandwidth: Option<u64>,
    /// The picture's height in pixels.
    pub height: Option<u32>,
    /// `FRAME-RATE`, as written (`60.000`), rounded.
    pub fps: Option<u32>,
    /// The video codec (`avc1.64002A`): the first `CODECS` entry that is not audio.
    pub codec: Option<String>,
}

/// The variants of a master playlist, highest bandwidth first. `base` is the
/// master's own URL, which relative variant URIs are resolved against.
pub fn parse_master(base: &str, playlist: &str) -> Vec<HlsVariant> {
    const TAG: &str = "#EXT-X-STREAM-INF:";
    let lines: Vec<&str> = playlist.lines().map(str::trim).collect();
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let Some(attrs) = line.strip_prefix(TAG) else { continue };
        let Some(uri) = lines.get(i + 1).filter(|u| !u.is_empty() && !u.starts_with('#')) else { continue };
        let attrs = attributes(attrs);
        let get = |k: &str| attrs.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str());
        let url = resolve(base, uri);
        out.push(HlsVariant {
            id: get("VIDEO").or_else(|| get("RESOLUTION")).map_or_else(|| url.clone(), str::to_owned),
            bandwidth: get("BANDWIDTH").and_then(|b| b.parse().ok()),
            height: get("RESOLUTION").and_then(|r| r.rsplit('x').next()).and_then(|h| h.parse().ok()),
            fps: get("FRAME-RATE").and_then(|f| f.parse::<f64>().ok()).map(|f| f.round() as u32),
            codec: get("CODECS")
                .and_then(|c| c.split(',').map(str::trim).find(|c| !c.starts_with("mp4a")))
                .map(str::to_owned),
            url,
        });
    }
    out.sort_by_key(|v| std::cmp::Reverse(v.bandwidth));
    out
}

/// `NAME=value` pairs of a tag, with quotes removed (a quoted value may hold commas).
fn attributes(list: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = list;
    while let Some(eq) = rest.find('=') {
        let name = rest[..eq].trim_start_matches(',').trim().to_owned();
        let after = &rest[eq + 1..];
        let (value, next) = if let Some(q) = after.strip_prefix('"') {
            let end = q.find('"').unwrap_or(q.len());
            (&q[..end], q.get(end + 1..).unwrap_or(""))
        } else {
            let end = after.find(',').unwrap_or(after.len());
            (&after[..end], &after[end..])
        };
        out.push((name, value.to_owned()));
        rest = next;
    }
    out
}

/// `playlist` with every `#EXT-X-PREFETCH` turned into a segment entry and
/// every segment URI made absolute against `base` (a playlist served from
/// elsewhere, such as a loopback proxy, would otherwise resolve them there).
///
/// A prefetched segment gets the duration of the last finished one: its real
/// length is unknown until it finishes, and a player uses the figure only to
/// pace its reloads. Media sequence numbers are left alone: prefetched
/// segments take the numbers after the last finished one, which are the
/// numbers they carry once the next playlist lists them as finished.
/// `#EXT-X-PREFETCH-DISCONTINUITY` becomes `#EXT-X-DISCONTINUITY`.
pub fn rewrite_prefetch(base: &str, playlist: &str) -> String {
    let mut out = String::new();
    let mut duration = "2.000".to_owned();
    for raw in playlist.lines() {
        let line = raw.trim();
        let _ = if let Some(d) = line.strip_prefix("#EXTINF:") {
            d.split(',').next().unwrap_or("").trim().clone_into(&mut duration);
            writeln!(out, "{line}")
        } else if line.starts_with("#EXT-X-PREFETCH-DISCONTINUITY") {
            writeln!(out, "#EXT-X-DISCONTINUITY")
        } else if let Some(uri) = line.strip_prefix("#EXT-X-PREFETCH:") {
            writeln!(out, "#EXTINF:{duration},live\n{}", resolve(base, uri.trim()))
        } else if !line.is_empty() && !line.starts_with('#') {
            writeln!(out, "{}", resolve(base, line))
        } else {
            writeln!(out, "{line}")
        };
    }
    out
}

/// `reference` against `base`. shortcut: no `..` or `.` segment handling,
/// which no playlist Kick serves uses; upgrade if one ever does.
fn resolve(base: &str, reference: &str) -> String {
    if reference.contains("://") {
        return reference.to_owned();
    }
    let scheme_end = base.find("://").map_or(0, |i| i + 3);
    let origin_end = base[scheme_end..].find('/').map_or(base.len(), |i| scheme_end + i);
    if let Some(rest) = reference.strip_prefix("//") {
        return format!("{}//{rest}", &base[..scheme_end.saturating_sub(2)]);
    }
    if reference.starts_with('/') {
        return format!("{}{reference}", &base[..origin_end]);
    }
    let path = base.split(['?', '#']).next().unwrap_or(base);
    let dir_end = path.rfind('/').filter(|&i| i >= origin_end).map_or(path.len(), |i| i + 1);
    let dir = &path[..dir_end];
    if dir.ends_with('/') { format!("{dir}{reference}") } else { format!("{dir}/{reference}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "https://example.invalid/api/video/v1/x.channel.y.m3u8?token=t";

    #[test]
    fn resolves_like_a_browser() {
        assert_eq!(resolve(BASE, "https://o.invalid/a"), "https://o.invalid/a");
        assert_eq!(resolve(BASE, "//o.invalid/a"), "https://o.invalid/a");
        assert_eq!(resolve(BASE, "/a/b"), "https://example.invalid/a/b");
        assert_eq!(resolve(BASE, "seg.ts"), "https://example.invalid/api/video/v1/seg.ts");
        assert_eq!(resolve("https://example.invalid", "a"), "https://example.invalid/a");
    }

    #[test]
    fn master_is_sorted_and_labelled() {
        let p = "#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=100,RESOLUTION=640x360,CODECS=\"mp4a.40.2,avc1.4D401F\",VIDEO=\"360p\",FRAME-RATE=29.970\nlow.m3u8\n#EXT-X-STREAM-INF:BANDWIDTH=900,RESOLUTION=1920x1080,CODECS=\"avc1.64002A,mp4a.40.2\"\nhttps://o.invalid/hi.m3u8\n";
        let v = parse_master(BASE, p);
        assert_eq!(v.len(), 2);
        assert_eq!((v[0].bandwidth, v[0].height, v[0].fps), (Some(900), Some(1080), None));
        assert_eq!(v[0].id, "1920x1080");
        assert_eq!(v[0].codec.as_deref(), Some("avc1.64002A"));
        assert_eq!((v[1].id.as_str(), v[1].fps), ("360p", Some(30)));
        assert_eq!(v[1].codec.as_deref(), Some("avc1.4D401F"));
        assert_eq!(v[1].url, "https://example.invalid/api/video/v1/low.m3u8");
    }

    #[test]
    fn prefetch_becomes_a_segment() {
        let p = "#EXTM3U\n#EXTINF:2.000,live\na.ts\n#EXT-X-PREFETCH:b.ts\n#EXT-X-PREFETCH-DISCONTINUITY\n#EXT-X-PREFETCH:c.ts\n";
        let o = rewrite_prefetch(BASE, p);
        let b = "https://example.invalid/api/video/v1";
        assert_eq!(
            o,
            format!(
                "#EXTM3U\n#EXTINF:2.000,live\n{b}/a.ts\n#EXTINF:2.000,live\n{b}/b.ts\n#EXT-X-DISCONTINUITY\n#EXTINF:2.000,live\n{b}/c.ts\n"
            )
        );
    }
}
