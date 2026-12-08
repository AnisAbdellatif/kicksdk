//! The parsers against what Kick actually sent: every recorded answer in
//! `fixtures/` is read, and the realtime recordings are replayed through a
//! [`Session`] frame by frame.

use kicksdk::events::KickEvent;
use kicksdk::realtime::{self, Action, Session, SessionOptions};
#[cfg(feature = "webhooks")]
use kicksdk::webhooks::{self, Freshness};
use kicksdk::{public_api, website};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

fn fixtures(dir: &str) -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures").join(dir);
    let mut files: Vec<PathBuf> =
        fs::read_dir(&root).unwrap_or_else(|e| panic!("{}: {e}", root.display())).map(|e| e.unwrap().path()).collect();
    files.sort();
    files
}

fn read(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

fn response(path: &Path) -> (u16, String) {
    let v = read(path);
    let r = &v["response"];
    (r["status"].as_u64().unwrap() as u16, r["body"].as_str().unwrap().to_owned())
}

fn named(dir: &str, part: &str) -> Vec<PathBuf> {
    fixtures(dir).into_iter().filter(|p| p.to_string_lossy().contains(part)).collect()
}

#[test]
fn livestreams_polls_are_read() {
    let mut live = 0;
    for path in named("public_api", "livestreams-poll") {
        let (status, body) = response(&path);
        let streams =
            public_api::parse_livestreams(status, &body).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        for s in &streams {
            assert!(s.slug.is_some() && s.viewer_count.is_some(), "{}", path.display());
            // The deprecated v1 shape: a channel id, no livestream id.
            assert!(s.channel_id.is_some() && s.id.is_none() && s.stream_title.is_some());
            // `YYYY-MM-DDTHH:MM:SSZ`: the stream's identity, compared as a string.
            let at = s.started_at.as_deref().unwrap();
            assert_eq!(at.len(), 20, "{at}");
            assert!(at.ends_with('Z'));
        }
        live += streams.len();
    }
    assert!(live > 0, "no live stream in any recording");
}

/// An answer transcribed from Kick's docs (`fixtures/docs/public_api`), not
/// recorded.
fn documented(name: &str) -> (u16, String) {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/docs/public_api").join(format!("{name}.json"));
    response(&path)
}

/// The current livestreams shape (spec only) reads into the same
/// [`public_api::Livestream`] as the recorded v1 answers above.
#[test]
fn documented_livestreams_are_read() {
    let (status, body) = documented("v1-users-livestreams");
    let by_user = public_api::parse_livestreams(status, &body).unwrap();
    let (status, body) = documented("v2-livestreams");
    let page = public_api::parse_livestreams_page(status, &body).unwrap();
    assert_eq!(page.next_cursor.as_deref(), Some("[no example in the spec]"));
    assert_eq!(public_api::parse_livestreams(status, &body).unwrap(), page.data, "the list alone, without the cursor");
    for s in [&by_user[0], &page.data[0]] {
        assert_eq!(s.broadcaster_user_id, kicksdk::UserId(123));
        assert_eq!(s.id.as_deref(), Some("123e4567-e89b-12d3-a456-426614174000"));
        assert_eq!((s.slug.as_deref(), s.username.as_deref()), (Some("streamer-123"), Some("streamer_123")));
        assert_eq!((s.stream_title.as_deref(), s.language.as_deref()), (Some("My Stream Title"), Some("en")));
        assert_eq!(s.started_at.as_deref(), Some("2022-01-15T03:00:00Z"));
        assert_eq!((s.viewer_count, s.has_mature_content), (Some(100), Some(true)));
        assert_eq!(s.tags, ["tag1", "tag2"]);
        assert_eq!(s.profile_picture.as_deref(), Some("https://example.com/profile.jpg"));
        assert_eq!(s.category.as_ref().unwrap().id, Some(123));
        assert_eq!(s.channel_id, None, "the current shape has no channel id");
    }
}

#[test]
fn documented_reads_are_read() {
    let (status, body) = documented("v1-users");
    let users = public_api::parse_users(status, &body).unwrap();
    assert_eq!(users[0].user_id, kicksdk::UserId(123));
    assert_eq!((users[0].name.as_deref(), users[0].email.as_deref()), (Some("John Doe"), Some("john.doe@example.com")));

    let (status, body) = documented("v2-categories");
    let categories = public_api::parse_categories(status, &body).unwrap();
    assert_eq!((categories.data[0].id, categories.data[0].name.as_deref()), (Some(101), Some("Rust")));
    assert_eq!(categories.data[0].tags, ["FPS", "Shooter", "Adventure"]);
    assert!(categories.next_cursor.is_some());

    let (status, body) = documented("v1-livestreams-stats");
    assert_eq!(public_api::parse_livestream_stats(status, &body).unwrap().total_count, Some(100));

    let (status, body) = documented("v1-kicks-leaderboard");
    let board = public_api::parse_kicks_leaderboard(status, &body).unwrap();
    for entries in [&board.lifetime, &board.month, &board.week] {
        let e = &entries[0];
        assert_eq!((e.user_id, e.username.as_deref()), (kicksdk::UserId(123), Some("john-doe")));
        assert_eq!((e.rank, e.gifted_amount), (Some(1), Some(100)));
    }
}

#[test]
fn a_missing_token_is_an_error_status() {
    for path in named("public_api", "livestreams-no-token") {
        let (status, body) = response(&path);
        let err = public_api::parse_livestreams(status, &body).unwrap_err();
        assert_eq!(err.status(), Some(status));
    }
}

#[test]
fn channels_carry_subscriber_counts() {
    for path in named("public_api", "-channels") {
        let (status, body) = response(&path);
        if status == 400 {
            // One unknown slug in the batch fails all of it.
            assert_eq!(public_api::parse_channels(status, &body).unwrap_err().status(), Some(400));
            continue;
        }
        let channels = public_api::parse_channels(status, &body).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert!(!channels.is_empty(), "{}", path.display());
        assert!(channels.iter().all(|c| c.active_subscribers_count.is_some()));
    }
}

#[test]
fn the_public_key_is_a_pem() {
    for path in named("public_api", "public-key") {
        let (status, body) = response(&path);
        assert!(public_api::parse_public_key(status, &body).unwrap().starts_with("-----BEGIN PUBLIC KEY-----"));
    }
}

#[test]
fn the_app_token_answer_is_read() {
    for path in named("id", "token") {
        let (status, body) = response(&path);
        if status == 200 {
            let token = public_api::parse_token(status, &body).unwrap();
            assert_eq!(token.expires_in, Some(5_184_000), "60 days");
        }
    }
}

#[test]
fn website_channels_give_the_chatroom() {
    let files = fixtures("v2");
    assert!(!files.is_empty());
    for path in files {
        let (status, body) = response(&path);
        let c = website::parse_channel(status, &body).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert!(c.chatroom_id.0 > 0);
        assert!(c.followers_count.is_some(), "{}", path.display());
        assert!(c.username.is_some());
        // Redacted in the recordings: the real one is signed.
        assert_eq!(c.playback_url.as_deref(), Some("[redacted]"));
        // A live channel carries its stream's card; an offline one does not.
        assert_eq!(c.live, c.thumbnail_url.is_some() && c.started_at.is_some() && c.category.is_some());
        assert!(c.bio.is_some() || c.bio.is_none());
        // The stream's language rides with its card; verified is on the channel.
        assert_eq!(c.live, c.language.is_some() && c.language_code.is_some());
        assert!(c.verified.is_some(), "{}", path.display());
        if c.live {
            assert!(!c.category_tags.is_empty(), "{}", path.display());
        }
    }
}

#[test]
fn channel_flags_and_categories_are_read() {
    let files = named("website", "0011-channel");
    assert_eq!(files.len(), 1);
    let (status, body) = response(&files[0]);
    let c = website::parse_channel(status, &body).unwrap();
    assert_eq!((c.is_banned, c.vod_enabled, c.subscription_enabled), (Some(false), Some(true), Some(true)));
    assert_eq!((c.can_host, c.muted, c.is_affiliate), (Some(true), Some(false), Some(true)));
    assert!(c.chat_mode.is_some());
    assert!(!c.recent_categories.is_empty() && c.recent_categories[0].banner_url.is_some());
    assert_eq!(c.live, !c.categories.is_empty() && c.is_mature.is_some());
}

#[test]
fn followed_channels_are_read() {
    let files = named("website", "followed");
    assert!(!files.is_empty());
    for path in files {
        let (status, body) = response(&path);
        let f = website::parse_followed(status, &body).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert!(!f.channels.is_empty() && f.next_cursor.is_some(), "{}", path.display());
        assert!(f.channels.iter().all(|c| c.show_view_count.is_some() && c.is_reserved.is_some()));
        assert!(f.channels.iter().all(|c| c.channel_id.is_some() && c.username.is_some()));
        // Offline channels carry no title.
        assert!(f.channels.iter().all(|c| c.live || c.title.is_none()));
    }
}

#[test]
fn session_user_is_read() {
    let files = named("website", "user");
    assert!(!files.is_empty());
    for path in files {
        let (status, body) = response(&path);
        let u = website::parse_user(status, &body).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert!(!u.username.is_empty() && u.id.is_some(), "{}", path.display());
        assert!(u.channel_slug.is_some() && u.channel_id.is_some());
    }
}

#[test]
fn channel_socials_and_links_are_read() {
    let files = named("website", "0011-channel");
    assert_eq!(files.len(), 1);
    let (status, body) = response(&files[0]);
    let c = website::parse_channel(status, &body).unwrap();
    // Kick sends an unset social as "": none, never Some("").
    assert!(c.instagram.is_some() && c.youtube.is_some() && c.discord.is_some() && c.tiktok.is_some());
    assert!(c.twitter.is_none() && c.facebook.is_none());
    // The 2026-09 recordings carry them too (anonymized to handle-N).
    for path in fixtures("v2") {
        let (status, body) = response(&path);
        assert!(website::parse_channel(status, &body).unwrap().facebook.is_some(), "{}", path.display());
    }

    let files = named("website", "channel-links.json");
    assert_eq!(files.len(), 1);
    let (status, body) = response(&files[0]);
    let links = website::parse_channel_links(status, &body).unwrap();
    assert_eq!(links.iter().map(|l| l.order).collect::<Vec<_>>(), [0, 1, 2]);
    assert!(links[0].title.is_none() && links[0].description.is_some() && links[0].image_url.is_some());
    assert!(links[1].description.is_none(), "an empty description is none");
    assert!(links[2].link.is_none() && links[2].image_url.is_none(), "empty link, no image");

    let missing = named("website", "links-missing");
    let (status, body) = response(&missing[0]);
    assert!(matches!(
        website::parse_channel_links(status, &body),
        Err(kicksdk::http::Error::Status { status: 404, .. })
    ));
    // Out of order input is sorted, ties kept.
    let body = r#"[{"id":1,"order":2},{"id":2,"order":1},{"id":3,"order":1}]"#;
    let ids: Vec<u64> = website::parse_channel_links(200, body).unwrap().iter().map(|l| l.id).collect();
    assert_eq!(ids, [2, 3, 1]);

    let files = named("website", "rewards.json");
    assert_eq!(files.len(), 1);
    let (status, body) = response(&files[0]);
    let rewards = website::parse_rewards(status, &body).unwrap();
    assert_eq!(rewards.len(), 3);
    assert_eq!(rewards[0].id, "01JX00000000000000000000A1");
    assert_eq!(rewards[0].title, "str-1");
    assert_eq!(rewards[0].cost, 40000);
    assert_eq!(rewards[0].description.as_deref(), Some("str-2"));
    assert_eq!(rewards[0].prompt, None);
    assert_eq!(rewards[1].prompt.as_deref(), Some("str-9"));
    assert_eq!(rewards[2].description, None);
}

#[test]
fn channel_videos_are_read() {
    let req = website::channel_videos_request(&kicksdk::http::Endpoints::default(), kicksdk::ChannelId(668)).unwrap();
    assert_eq!(req.url, "https://web.kick.com/api/v1/channels/668/videos");
    let vreq = website::video_request(&kicksdk::http::Endpoints::default(), kicksdk::ChannelId(668), "u-1").unwrap();
    assert_eq!(vreq.url, "https://web.kick.com/api/v1/channels/668/videos/u-1");

    let web_files = named("website", "channel-videos-web.json");
    assert_eq!(web_files.len(), 1);
    let (status, body) = response(&web_files[0]);
    let web_videos = website::parse_channel_videos(status, &body).unwrap();
    assert_eq!(web_videos.len(), 2);
    assert_eq!(web_videos[0].uuid, "00000000-0000-4000-8000-000000000001");
    assert_eq!(web_videos[0].duration_ms, Some(35_446_000));
    assert_eq!(web_videos[0].started_at.as_deref(), Some("2026-12-03T22:00:46Z"));
    assert!(web_videos[0].source.is_none());
    assert_eq!(web_videos[0].category.as_deref(), Some("str-1"));
    assert_eq!(web_videos[0].channel_id, Some(900000001));
    assert_eq!(web_videos[0].channel_slug.as_deref(), Some("user0001"));
    assert_eq!(web_videos[0].channel_name.as_deref(), Some("user0001"));
    assert_eq!(web_videos[0].thumbnail_url.as_deref(), Some("https://example.invalid/asset/1"));
    assert_eq!(web_videos[0].views, Some(36546));
    assert_eq!(web_videos[1].is_live, Some(true));
    assert_eq!(web_videos[1].duration_ms, Some(0));

    let web_video_files = named("website", "0022-video-web.json");
    assert_eq!(web_video_files.len(), 1);
    let (status, body) = response(&web_video_files[0]);
    let web_video = website::parse_video(status, &body).unwrap();
    assert_eq!(web_video.uuid, "00000000-0000-4000-8000-000000000001");
    assert_eq!(web_video.source.as_deref(), Some("https://example.invalid/asset/3"));
    assert_eq!(web_video.thumbnail_url.as_deref(), Some("https://example.invalid/asset/1"));
    assert_eq!(web_video.views, Some(36561));

    let web_missing = named("website", "web-video-missing");
    assert_eq!(web_missing.len(), 1);
    let (status, body) = response(&web_missing[0]);
    assert!(matches!(website::parse_video(status, &body), Err(kicksdk::http::Error::Status { status: 404, .. })));
    assert!(matches!(website::parse_video(200, r#"{"data":{}}"#), Err(kicksdk::http::Error::Shape(_))));

    let files = named("website", "channel-videos.json");
    assert_eq!(files.len(), 1);
    let (status, body) = response(&files[0]);
    let videos = website::parse_channel_videos(status, &body).unwrap();
    assert_eq!(videos.len(), 3);
    assert_eq!(videos[0].uuid, "00000000-0000-4000-8000-000000000001");
    assert_eq!(videos[0].duration_ms, Some(35443000));
    assert_eq!(videos[0].started_at.as_deref(), Some("2026-11-28 21:54:07"));
    assert!(videos[0].source.is_some());
    assert!(videos[0].category.is_some());
    assert!(videos[0].channel_slug.is_none());
    // The list's `thumbnail` is the channel's live preview, not the video's.
    assert!(videos[0].thumbnail_url.is_none());
    assert_eq!(videos[0].is_live, Some(false));
    assert_eq!(videos[0].is_private, Some(false));
    assert_eq!(videos[0].viewer_count, Some(301));
    assert!(videos[0].created_at.is_some() && videos[0].channel_id.is_some());
    assert_eq!(videos[0].categories.len(), 1);
    assert!(videos[0].categories[0].banner_url.is_some() && !videos[0].categories[0].tags.is_empty());

    let missing = named("website", "channel-videos-missing");
    assert_eq!(missing.len(), 1);
    let (status, body) = response(&missing[0]);
    assert!(matches!(
        website::parse_channel_videos(status, &body),
        Err(kicksdk::http::Error::Status { status: 404, .. })
    ));

    let inline = r#"[{"id":1},{"id":2,"video":{"uuid":"u"}}]"#;
    let items = website::parse_channel_videos(200, inline).unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].uuid, "u");

    // Fixtures anonymize `status`, so the access values are pinned inline (seen on a live channel, 2026-12-04).
    let web = r#"{"data":[
        {"id":"a","status":"public","recording_url":"https://example.invalid/m.m3u8"},
        {"id":"b","status":"sub_only","recording_url":""}]}"#;
    let items = website::parse_channel_videos(200, web).unwrap();
    assert_eq!(items[0].status.as_deref(), Some("public"));
    assert_eq!(items[1].status.as_deref(), Some("sub_only"));
    assert_eq!(items[1].source, None);
    let legacy = r#"{"uuid":"c","is_private":true,"status":"subscriber_only"}"#;
    let item = website::parse_video(200, legacy).unwrap();
    assert_eq!(item.status.as_deref(), Some("subscriber_only"));
    assert_eq!(item.is_private, Some(true));

    let video_files = named("website", "0018-video");
    assert_eq!(video_files.len(), 1);
    let (status, body) = response(&video_files[0]);
    let video = website::parse_video(status, &body).unwrap();
    assert_eq!(video.uuid, "00000000-0000-4000-8000-000000000001");
    assert_eq!(video.channel_slug.as_deref(), Some("user0001"));
    assert_eq!(video.channel_name.as_deref(), Some("user0001"));
    assert!(video.profile_picture.is_some());
    assert_eq!(video.started_at.as_deref(), Some("2026-11-28T21:54:07+00:00"));
    assert_eq!(video.duration_ms, Some(35443000));
    assert_eq!(video.views, Some(36431));
    assert_eq!(video.thumbnail_url.as_deref(), Some("https://example.invalid/asset/12"));
    assert_eq!(video.channel_followers, Some(1894794));
    assert_eq!(video.channel_verified, Some(true));
    assert!(video.channel_user_id.is_some() && video.channel_bio.is_some());
    assert_eq!(video.is_pruned, Some(false));
    assert!(video.categories[0].icon.is_some());

    let v_missing = named("website", "0019-video-missing");
    assert_eq!(v_missing.len(), 1);
    let (status, body) = response(&v_missing[0]);
    assert!(matches!(website::parse_video(status, &body), Err(kicksdk::http::Error::Status { status: 404, .. })));

    assert!(matches!(website::parse_video(200, "{}"), Err(kicksdk::http::Error::Shape(_))));
}

#[test]
fn emote_sets_are_read() {
    let files = named("website", "emotes");
    assert!(!files.is_empty());
    for path in files {
        let (status, body) = response(&path);
        let sets = website::parse_emotes(status, &body).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert!(sets.len() >= 2 && sets.iter().all(|s| !s.emotes.is_empty()), "{}", path.display());
        // Global and emoji emotes belong to no channel; a channel's own do.
        assert!(
            sets.iter()
                .all(|s| s.emotes.iter().all(|e| e.channel_id.is_some() == (s.id != "Global" && s.id != "Emoji")))
        );
    }
}

#[test]
fn sending_a_message_is_read() {
    for path in named("website", "send") {
        let (status, body) = response(&path);
        let r = website::parse_action(status, &body);
        match status {
            200 => assert!(r.is_ok()),
            // Kick's own reason, not the raw body.
            403 => assert!(matches!(r, Err(kicksdk::http::Error::Status { status: 403, ref excerpt })
                if excerpt == "User is not authenticated.")),
            422 => assert!(matches!(r, Err(kicksdk::http::Error::Status { status: 422, ref excerpt })
                if excerpt.starts_with("The given data was invalid. This field is required"))),
            other => panic!("{other}"),
        }
    }
}

#[test]
fn search_results_are_read() {
    let files = named("website", "search");
    assert!(!files.is_empty());
    for path in files {
        let (status, body) = response(&path);
        let r = website::parse_search(status, &body).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert!(!r.is_empty(), "{}", path.display());
        assert!(r.iter().all(|c| c.username.is_some() && c.followers_count.is_some()));
        assert!(r.iter().all(|c| c.vod_enabled.is_some() && c.following == Some(false) && c.is_banned == Some(false)));
    }
}

#[test]
fn chatroom_settings_are_read() {
    let files = named("website", "chatroom");
    assert!(!files.is_empty());
    for path in files {
        let (status, body) = response(&path);
        let s = website::parse_chatroom_settings(status, &body).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert_eq!((s.followers_only, s.account_age, s.slow_mode), (Some(60), Some(43830), None), "{}", path.display());
        assert!(s.followers_only.is_some() && !s.gifts_enabled && !s.show_banners && !s.show_quick_emotes);
    }
}

#[test]
fn current_viewers_are_read() {
    let files = named("website", "current-viewers");
    assert!(!files.is_empty());
    for path in files {
        let (status, body) = response(&path);
        let r = website::parse_current_viewers(status, &body).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert_eq!(r.len(), 3, "{}", path.display());
        assert!(r.iter().all(|s| s.viewers > 0 && s.show_view_count));
    }
}

#[cfg(feature = "webhooks")]
#[test]
fn webhook_bodies_are_read_by_type() {
    for path in fixtures("webhook") {
        let v = read(&path);
        let headers: Vec<(String, String)> = v["request"]["headers"]
            .as_array()
            .unwrap()
            .iter()
            .map(|h| (h[0].as_str().unwrap().to_owned(), h[1].as_str().unwrap().to_owned()))
            .collect();
        let h = webhooks::Headers::from_pairs(headers.iter().map(|(a, b)| (a.as_str(), b.as_str()))).unwrap();
        let body = v["request"]["body"].as_str().unwrap();
        let event = webhooks::parse(&h.event_type, body).unwrap();
        // The type header is unsigned: no recorded body passes as another
        // type this crate reads.
        for other in [
            "livestream.status.updated",
            "livestream.metadata.updated",
            "channel.followed",
            "channel.subscription.new",
            "channel.subscription.renewal",
            "channel.subscription.gifts",
            "kicks.gifted",
        ] {
            if other != h.event_type {
                assert!(webhooks::parse(other, body).is_err(), "{} passed as {other}", path.display());
            }
        }
        match (h.event_type.as_str(), &event) {
            ("channel.followed", webhooks::WebhookEvent::Followed { follower, .. }) => {
                assert!(follower.as_ref().unwrap().user_id.is_some())
            }
            ("livestream.status.updated", webhooks::WebhookEvent::LivestreamStatus { started_at, .. }) => {
                assert!(started_at.is_some())
            }
            ("livestream.metadata.updated", webhooks::WebhookEvent::LivestreamMetadata { title, .. }) => {
                assert!(title.is_some())
            }
            (t, e) => panic!("{t} read as {e:?}"),
        }
    }
}

#[cfg(feature = "webhooks")]
#[test]
fn webhook_signatures_verify() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/signing");
    let pem = fs::read_to_string(dir.join("test-public-key.pem")).unwrap();
    let body = fs::read(dir.join("body.json")).unwrap();
    let signature = fs::read_to_string(dir.join("signature.b64")).unwrap();
    let headers = webhooks::Headers::from_pairs([
        ("kick-event-message-id", "01M38M9K3YRKV8E6Q68C18ZWG4"),
        ("kick-event-message-timestamp", "2026-09-24T02:35:42Z"),
        ("kick-event-signature", signature.trim()),
        ("kick-event-type", "channel.followed"),
        ("kick-event-version", "1"),
    ])
    .unwrap();
    let key = webhooks::PublicKey::from_pem(&pem).unwrap();
    // Received two seconds after Kick's timestamp, 2026-09-24T02:35:42Z.
    let received = Freshness::at(1_790_217_344);
    assert_eq!(webhooks::verify(&key, &headers, &body, received), Ok(()));
    assert_eq!(webhooks::verify_pem(&pem, &headers, &body, received), Ok(()));
    // The same delivery an hour later is a replay.
    assert_eq!(
        webhooks::verify(&key, &headers, &body, Freshness::at(1_790_220_942)),
        Err(webhooks::WebhookError::Stale { offset_secs: -3_600 })
    );

    let mut tampered = body.clone();
    tampered[10] ^= 1;
    assert_eq!(webhooks::verify(&key, &headers, &tampered, Freshness::Skip), Err(webhooks::WebhookError::Mismatch));
    let mut later = headers.clone();
    later.timestamp = "2026-09-24T02:35:43Z".into();
    assert_eq!(webhooks::verify(&key, &later, &body, Freshness::Skip), Err(webhooks::WebhookError::Mismatch));
    assert_eq!(webhooks::verify_pem("nope", &headers, &body, received), Err(webhooks::WebhookError::BadKey));

    // The type header is not signed: the body has to agree with it.
    let event = webhooks::parse(&headers.event_type, &body).unwrap();
    assert!(matches!(event, webhooks::WebhookEvent::Followed { .. }));
    assert!(webhooks::parse("livestream.status.updated", &body).is_err());
}

/// Chat payloads recorded off Pusher: the data is the same on Centrifugo.
#[test]
fn legacy_chat_payloads_parse() {
    let mut messages = 0;
    let mut hosts = 0;
    for path in fixtures("pusher-legacy") {
        for line in fs::read_to_string(&path).unwrap().lines() {
            let record: Value = serde_json::from_str(line).unwrap();
            let Some(frame) = record["frame"].as_str() else { continue };
            let frame: Value = serde_json::from_str(frame).unwrap();
            let name = frame["event"].as_str().unwrap();
            if name.starts_with("pusher") {
                continue;
            }
            match kicksdk::events::parse(name, &frame["data"]) {
                KickEvent::ChatMessage(m) => {
                    assert!(m.sender.id.is_some() && !m.id.is_empty());
                    assert!(m.created_at.as_deref().unwrap().ends_with("+00:00"));
                    messages += 1;
                }
                KickEvent::Host { host_username, viewers, .. } => {
                    assert!(host_username.is_some() && viewers.is_some());
                    hosts += 1;
                }
                KickEvent::HostingOut { hosted } => assert!(hosted.slug.is_some()),
                other => panic!("{name} read as {other:?}"),
            }
        }
    }
    assert_eq!(messages, 498);
    assert_eq!(hosts, 3);
}

/// Each Centrifugo recording, replayed: the session must send what Kick's
/// server answered to, and read everything it sent.
#[test]
fn realtime_recordings_replay() {
    let files = fixtures("realtime");
    assert!(!files.is_empty(), "record one with tools/record-realtime.mjs");
    for path in files {
        let records: Vec<Value> =
            fs::read_to_string(&path).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();

        let http: Vec<&Value> = records.iter().filter(|r| r["direction"] == "http").collect();
        let (s, b) = (http[0]["frame"]["status"].as_u64().unwrap() as u16, http[0]["frame"]["body"].as_str().unwrap());
        let url = realtime::parse_connection(s, b).unwrap()[0].centrifugo_url().unwrap().to_owned();
        assert!(url.starts_with("wss://realtime.") && url.ends_with("/connection/websocket"));
        let (s, b) = (http[1]["frame"]["status"].as_u64().unwrap() as u16, http[1]["frame"]["body"].as_str().unwrap());
        assert_eq!(realtime::parse_token(s, b).unwrap(), "[redacted]");

        // The feeds the recorder asked for, in its order.
        let sent: Vec<&str> =
            records.iter().filter(|r| r["direction"] == "out").map(|r| r["frame"].as_str().unwrap()).collect();
        let channels: Vec<String> = sent
            .iter()
            .flat_map(|f| f.lines())
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .filter_map(|v| v["subscribe"]["channel"].as_str().map(str::to_owned))
            .collect();
        assert!(channels.len() >= 5);

        let mut session = Session::new(SessionOptions::new(channels.clone()));
        let mut ours: Vec<String> = Vec::new();
        let mut actions: Vec<Action> = Vec::new();
        for a in session.open("[redacted]", 0) {
            if let Action::Send { text } = &a {
                ours.push(text.clone());
            }
        }
        for r in records.iter().filter(|r| r["direction"] == "in") {
            let ms = r["ms"].as_u64().unwrap();
            for a in session.receive(r["frame"].as_str().unwrap(), ms) {
                if let Action::Send { text } = &a {
                    ours.push(text.clone());
                }
                actions.push(a);
            }
        }

        // What we sent is what the recorder sent, frame for frame.
        assert_eq!(ours, sent, "{}", path.display());

        assert!(matches!(actions[0], Action::Connected { .. }));
        let subscribed: Vec<&str> = actions
            .iter()
            .filter_map(|a| if let Action::Subscribed { channel } = a { Some(channel.as_str()) } else { None })
            .collect();
        for c in channels.iter().filter(|c| !c.starts_with("private-")) {
            assert!(subscribed.contains(&c.as_str()), "{c} not subscribed");
        }
        for c in channels.iter().filter(|c| c.starts_with("private-")) {
            // A guest is refused private feeds: 103 permission denied.
            assert!(
                actions.iter().any(|a| matches!(a, Action::SubscribeFailed { channel, code: 103, .. } if channel == c))
            );
        }
        let chat = actions
            .iter()
            .filter(|a| matches!(a, Action::Event { event: KickEvent::ChatMessage(_), channel, .. } if channel.ends_with(".v2")))
            .count();
        assert!(chat > 0, "{}: no chat", path.display());
        assert!(
            !actions.iter().any(|a| matches!(a, Action::Event { event: KickEvent::Unknown { .. }, .. })),
            "an event in the recording is not read: {:?}",
            actions.iter().find(|a| matches!(a, Action::Event { event: KickEvent::Unknown { .. }, .. }))
        );
    }
}

#[test]
fn hls_playlists_are_read() {
    let body = |path: &Path| read(path)["response"]["body"].as_str().unwrap().to_owned();
    let url = |path: &Path| read(path)["request"]["url"].as_str().unwrap().to_owned();
    for path in named("hls", "master") {
        let v = kicksdk::hls::parse_master(&url(&path), &body(&path));
        assert!(v.len() >= 2, "{}", path.display());
        assert!(v.windows(2).all(|w| w[0].bandwidth >= w[1].bandwidth), "highest first");
        assert!(v.iter().all(|x| x.url.starts_with("https://") && x.height.is_some() && x.codec.is_some()));
    }
    for path in named("hls", "prefetch") {
        let out = kicksdk::hls::rewrite_prefetch(&url(&path), &body(&path));
        assert!(!out.contains("PREFETCH") && out.lines().all(|l| l.starts_with('#') || l.starts_with("https://")));
        assert_eq!(
            out.matches("#EXTINF").count(),
            body(&path).matches("#EXTINF").count() + body(&path).matches("PREFETCH:").count()
        );
    }
}

#[test]
fn recommendations_are_read() {
    let (status, body) = response(&named("website", "recommended-sidebar")[0]);
    let live = website::parse_sidebar(status, &body).unwrap();
    assert!(live.len() > 1 && live.iter().all(|c| c.live && c.title.is_some() && c.thumbnail.is_some()));
    assert!(live.iter().all(|c| c.stream_id.is_some() && c.started_at.is_some() && c.category_slug.is_some()));
    let (status, body) = response(&named("website", "similar-channels")[0]);
    let similar = website::parse_similar(status, &body).unwrap();
    assert!(!similar.is_empty());
    // A streamer who hides the count: Kick still sends one, the parser drops it.
    assert!(similar.iter().any(|c| c.viewers.is_none() && c.live));
    assert!(similar.iter().any(|c| c.viewers.is_some()));
    let (status, body) = response(&named("website", "featured")[0]);
    let featured = website::parse_featured(status, &body).unwrap();
    assert!(featured.len() > 1 && featured.iter().all(|c| c.live && c.viewers.is_some()));
    let (status, body) = response(&named("website", "recommendations-unauthorized")[0]);
    assert!(website::parse_sidebar(status, &body).is_err());
}

#[test]
fn viewer_token_is_found_in_a_recorded_page_and_script() {
    let page = read(&named("viewer", "0000-page")[0]);
    let urls = kicksdk::viewer::bundle_urls(page["response"]["body"].as_str().unwrap());
    // The extension's script and the stylesheet-free list: Kick's own scripts only, each once.
    assert!(urls.len() >= 2 && urls.iter().all(|u| u.starts_with("https://assets.kick.com/main/_next/static/chunks/")));
    assert!(urls.windows(2).all(|w| w[0] != w[1]));
    // The one that has the token is among them, and gives it up (its value is blanked in the recording).
    let bundle = read(&named("viewer", "0001-bundle")[0]);
    assert!(urls.contains(&bundle["request"]["url"].as_str().unwrap().to_owned()));
    let token = kicksdk::viewer::find_client_token(bundle["response"]["body"].as_str().unwrap());
    assert_eq!(token.as_deref(), Some("0".repeat(64).as_str()));
    // The other scripts, a page's own `NEXT_PUBLIC_` keys among them, are not mistaken for it.
    assert_eq!(
        kicksdk::viewer::find_client_token(
            "NEXT_PUBLIC_BASE_WEBSOCKET_URL:n.z.string().optional().default(\"https://websockets.kick.com\")"
        ),
        None
    );
}

#[test]
fn viewer_token_and_watch_answers_are_read() {
    let (status, body) = response(&named("viewer", "0002-token")[0]);
    assert_eq!(kicksdk::viewer::parse_token(status, &body).unwrap(), "[redacted]");
    let (status, body) = response(&named("viewer", "0003-info")[0]);
    let w = kicksdk::viewer::parse_watch(status, &body).unwrap();
    assert_eq!((w.channel_id.0, w.livestream_id), (900000001, 900000002));
    assert_eq!(w.livestream_uuid, "00000000-0000-4000-8000-000000000001");
}

/// The web player's socket, replayed: the session sends, at the same moments,
/// what the player sent, and a pong keeps it alive.
#[test]
fn viewer_session_replays_the_recorded_socket() {
    use kicksdk::viewer::{Action, Session, Watch};
    let path = named("viewer", "socket")[0].clone();
    let lines: Vec<Value> =
        fs::read_to_string(path).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let frame = |l: &Value| serde_json::from_str::<Value>(l["frame"].as_str().unwrap()).unwrap();
    let watch =
        Watch::new(kicksdk::ids::ChannelId(900000001), 900000002, "00000000-0000-4000-8000-000000000001").unwrap();
    let mut session = Session::new(watch);
    let (mut sent, mut recorded) = (Vec::new(), Vec::new());
    for (i, l) in lines.iter().enumerate() {
        let ms = l["ms"].as_u64().unwrap();
        let actions = match (l["direction"].as_str().unwrap(), i) {
            ("out", 0) => session.open(ms),
            ("out", _) => session.tick(ms),
            _ => session.receive(l["frame"].as_str().unwrap()),
        };
        if l["direction"] == "out" {
            recorded.push(frame(l));
        }
        for a in actions {
            match a {
                Action::Send { text } => sent.push(serde_json::from_str::<Value>(&text).unwrap()),
                other => panic!("unexpected {other:?}"),
            }
        }
    }
    // `open` sends two frames (the watch event and the first handshake), which the
    // recording lists as two lines; every later line is one tick's frame.
    assert_eq!(sent, recorded);
}
