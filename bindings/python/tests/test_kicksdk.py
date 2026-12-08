"""The Python package against the repository's shared fixtures."""

import json
from pathlib import Path
from typing import Any

import pytest

import kicksdk
from kicksdk import KickError, content, events, public_api, realtime, webhooks, website

FIXTURES = Path(__file__).resolve().parents[3] / "fixtures"


def files(d: str, part: str = "") -> list[Path]:
    return sorted(p for p in (FIXTURES / d).iterdir() if part in p.name)


def response(p: Path) -> tuple[int, str]:
    r = json.loads(p.read_text(encoding="utf-8"))["response"]
    return r["status"], r["body"]


def test_events_are_typed_and_unknown_ones_kept() -> None:
    host = events.parse("App\\Events\\StreamHostEvent", '{"host_username":"A","number_viewers":3}')
    assert host["type"] == "host" and host["viewers"] == 3
    assert events.parse("New", "{}") == {"type": "unknown", "name": "New"}
    assert content.parse("[emote:1:X] [emote:1:X]", combine=True)[0]["count"] == 2
    assert content.parse_rich("@a https://x.y") == [
        {"type": "mention", "username": "a"},
        {"type": "text", "text": " "},
        {"type": "link", "url": "https://x.y"},
    ]


def test_requests_and_endpoints() -> None:
    r = realtime.chat_connection_request(668, "c1", {"realtime": "http://x/rt"})
    assert (r.method, r.url) == ("POST", "http://x/rt/channels/668/chat/connection")
    assert ("origin", "https://kick.com") in r.headers
    batches = public_api.livestreams_requests("t", list(range(1, 251)), {"api": "http://x"})
    assert len(batches) == 3
    assert batches[0].url.startswith("http://x/public/v1/users/livestreams?user_id=1&")
    page = public_api.livestreams_page_request("t", [5], ["en"], 10, "c")
    assert page.url == "https://api.kick.com/public/v2/livestreams?category_id=5&language_code=en&limit=10&cursor=c"
    assert public_api.livestreams_page_request("t").url == "https://api.kick.com/public/v2/livestreams"


def test_errors_carry_kicks_status() -> None:
    with pytest.raises(KickError) as e:
        website.parse_channel(404, "{}")
    assert (e.value.kind, e.value.status) == ("status", 404)
    with pytest.raises(KickError) as e:
        public_api.channels_by_ids_request("t", [])
    assert e.value.kind == "invalid"


def test_website_session_endpoints() -> None:
    r = website.followed_request("sess", cursor=2)
    assert r.url == "https://kick.com/api/v2/channels/followed?cursor=2"
    assert ("authorization", "Bearer sess") in r.headers

    u = website.user_request("sess")
    assert u.url == "https://kick.com/api/v1/user"
    assert ("authorization", "Bearer sess") in u.headers
    assert website.thumbnail_url(205, 360) == "https://web.kick.com/api/v1/channels/205/thumbnail.jpeg?height=360"
    assert website.emotes_request("abc").url == "https://kick.com/emotes/abc"

    with pytest.raises(KickError):
        website.session_request("sess", "GET", "/api/../x")
    assert website.search_request("a b").url == "https://kick.com/api/search?searched_word=a%20b"
    assert website.chatroom_settings_request("abc").url == "https://kick.com/api/v2/channels/abc/chatroom"
    assert website.current_viewers_request([1, 2]).url == "https://kick.com/current-viewers?ids%5B%5D=1&ids%5B%5D=2"
    r = website.follow_request("sess", "somechannel")
    assert (r.method, r.url) == ("POST", "https://kick.com/api/v2/channels/somechannel/follow")
    assert website.unfollow_request("sess", "somechannel").method == "DELETE"
    with pytest.raises(KickError):
        website.follow_request("sess", "..")


def test_parsers_read_the_recordings() -> None:
    for p in files("v2"):
        assert website.parse_channel(*response(p))["chatroom_id"] > 0
    for p in files("public_api", "livestreams-poll"):
        for s in public_api.parse_livestreams(*response(p)):
            assert s["started_at"].endswith("Z")
    docs = FIXTURES / "docs" / "public_api" / "v2-livestreams.json"
    page = public_api.parse_livestreams_page(*response(docs))
    assert page["data"][0]["slug"] == "streamer-123" and page["next_cursor"]


def test_channel_socials_and_links() -> None:
    (p,) = files("website", "0011-channel")
    c = website.parse_channel(*response(p))
    assert c["instagram"] and c["tiktok"] and c["twitter"] is None and c["facebook"] is None
    assert website.channel_links_request("abc").url == "https://kick.com/api/v2/channels/abc/links"
    (p,) = files("website", "channel-links.json")
    links = website.parse_channel_links(*response(p))
    assert [x["order"] for x in links] == [0, 1, 2]
    assert links[0]["title"] is None and links[0]["image_url"] and links[2]["link"] is None
    (p,) = files("website", "links-missing")
    with pytest.raises(KickError) as e:
        website.parse_channel_links(*response(p))
    assert e.value.status == 404


def test_channel_videos_and_video() -> None:
    assert website.channel_videos_request(668).url == "https://web.kick.com/api/v1/channels/668/videos"
    (p,) = files("website", "channel-videos-web.json")
    web_videos = website.parse_channel_videos(*response(p))
    assert len(web_videos) == 2
    assert web_videos[0]["thumbnail_url"] == "https://example.invalid/asset/1"
    (p,) = files("website", "channel-videos.json")
    videos = website.parse_channel_videos(*response(p))
    assert len(videos) == 3
    assert videos[0]["uuid"] == "00000000-0000-4000-8000-000000000001"
    (p,) = files("website", "channel-videos-missing")
    with pytest.raises(KickError) as e:
        website.parse_channel_videos(*response(p))
    assert e.value.status == 404

    assert website.video_request(668, "u-1").url == "https://web.kick.com/api/v1/channels/668/videos/u-1"
    (p,) = files("website", "0022-video-web.json")
    web_video = website.parse_video(*response(p))
    assert web_video["source"] == "https://example.invalid/asset/3"
    (p,) = files("website", "web-video-missing")
    with pytest.raises(KickError) as e:
        website.parse_video(*response(p))
    assert e.value.status == 404
    (p,) = files("website", "0018-video")
    video = website.parse_video(*response(p))
    assert video["channel_slug"] == "user0001"
    (p,) = files("website", "0019-video-missing")
    with pytest.raises(KickError) as e:
        website.parse_video(*response(p))
    assert e.value.status == 404


def test_channel_points() -> None:
    assert website.rewards_request("abc").url == "https://kick.com/api/v2/channels/abc/rewards"
    (p,) = files("website", "rewards.json")
    rewards = website.parse_rewards(*response(p))
    assert len(rewards) == 3
    assert rewards[0]["id"] == "01JX00000000000000000000A1"
    assert rewards[0]["cost"] == 40000
    assert rewards[0]["prompt"] is None
    assert rewards[1]["prompt"] == "str-9"
    assert rewards[2]["description"] is None

    p_req = website.points_request("sess", "abc")
    assert p_req.url == "https://kick.com/api/v2/channels/abc/points"
    assert dict(p_req.headers)["authorization"] == "Bearer sess"
    assert dict(p_req.headers)["x-app-platform"] == "web"
    assert website.parse_points(200, '{"data":{"points":1234}}') == 1234

    red1 = website.redeem_request("sess", "abc", "01JX", "t1")
    assert red1.url == "https://kick.com/api/v2/channels/abc/rewards/01JX/redeem"
    import json
    assert red1.body is not None
    body1 = json.loads(red1.body)
    assert body1["transaction_id"] == "t1" and "message" not in body1

    red2 = website.redeem_request("sess", "abc", "01JX", "t1", message="hello")
    assert red2.body is not None
    body2 = json.loads(red2.body)
    assert body2["message"] == "hello"

    assert realtime.points_channel(7) == "private-channelpoints-7"


def test_recommendations() -> None:
    (p,) = files("website", "recommended-sidebar")
    live = website.parse_sidebar(*response(p))
    assert len(live) > 1 and live[0]["live"] is True
    (p,) = files("website", "similar-channels")
    assert any(c["viewers"] is None and c["live"] for c in website.parse_similar(*response(p)))
    assert website.similar_request("s", [7, 9], limit=3).url == (
        "https://web.kick.com/api/v1/recommendations/channels/similar?lang_code=en&channel_ids=7,9&limit=3"
    )
    assert website.sidebar_request("s").url.endswith("/recommendations/livestreams/sidebar?lang_code=en")
    (p,) = files("website", "featured")
    assert len(website.parse_featured(*response(p))) > 1
    assert website.featured_request().url == "https://web.kick.com/api/v1/livestreams/featured?language=en"
    (p,) = files("website", "recommendations-unauthorized")
    with pytest.raises(KickError) as e:
        website.parse_sidebar(*response(p))
    assert e.value.status == 403

    req = website.level_request("sess")
    assert req.url == "https://web.kick.com/api/v1/gamification/user/level"
    assert ("authorization", "Bearer sess") in req.headers

    req = website.streak_request("sess", 7)
    assert req.url == "https://web.kick.com/api/v1/gamification/streak?window_size=7"
    assert ("authorization", "Bearer sess") in req.headers

    with pytest.raises(KickError):
        website.streak_request("sess", 0)
    with pytest.raises(KickError):
        website.streak_request("sess", 32)

    level = website.parse_level(
        200,
        '{"data": {"level": 49, "progress_xp": 830, "xp_to_next_level": 170, "badge": {"image_url": "img"}}}',
    )
    assert level["level"] == 49
    assert level["progress_xp"] == 830
    assert level["xp_to_next_level"] == 170
    assert level["badge_image"] == "img"

    with pytest.raises(KickError) as e:
        website.parse_level(403, '{"data":{"type":"Forbidden"}}')
    assert e.value.status == 403

    streak = website.parse_streak(
        200,
        '{"data": {"current_streak": 3, "window": {"cells": [{"streak_number": 1, "status": "claimed"}]}, "recharge": {"balance": 1, "unavailable_reason": null}}}',
    )
    assert streak["current_streak"] == 3
    assert streak["recharges"] == 1
    assert streak["can_recharge"] is True
    assert len(streak["cells"]) == 1


def test_webhook_signatures() -> None:
    d = FIXTURES / "signing"
    pem, body = (d / "test-public-key.pem").read_text(encoding="utf-8"), (d / "body.json").read_text(encoding="utf-8")
    headers = {
        "Kick-Event-Message-Id": "01M38M9K3YRKV8E6Q68C18ZWG4",
        "Kick-Event-Message-Timestamp": "2026-09-24T02:35:42Z",
        "Kick-Event-Signature": (d / "signature.b64").read_text(encoding="utf-8").strip(),
        "Kick-Event-Type": "channel.followed",
        "Kick-Event-Version": "1",
    }
    sent = 1_790_217_342  # the timestamp header, in Unix seconds
    out = webhooks.verify(pem, headers, body, now=sent + 2)
    assert out["event"]["type"] == "followed"
    assert out["headers"]["message_id"] == "01M38M9K3YRKV8E6Q68C18ZWG4"
    # Bytes are verified byte for byte (sent as body_base64); a float clock is fine.
    assert webhooks.verify(pem, list(headers.items()), body.encode(), now=sent + 0.9)["event"]["type"] == "followed"
    assert webhooks.verify(pem, headers, bytearray(body.encode()), skip_freshness=True)["event"]["type"] == "followed"

    def refused(**kw: Any) -> str:
        with pytest.raises(KickError) as e:
            webhooks.verify(pem, headers, kw.pop("body", body), **kw)
        return e.value.kind

    assert refused(body=body + " ", now=sent) == "webhook"
    assert refused(body=(body + " ").encode(), now=sent) == "webhook"
    # Stale: an hour late, outside a given tolerance, and by default (the
    # machine's clock, which is past the fixture's day).
    assert refused(now=sent + 3_600) == "webhook"
    assert refused(now=sent + 60, tolerance_secs=10) == "webhook"
    assert refused() == "webhook"
    assert refused(now=-1) == "call"
    # `now` is a finite number of seconds, at least 0, floored.
    for bad in (float("inf"), float("-inf"), float("nan"), -0.5):
        assert refused(now=bad) == "call", bad
    for wrong in ("1790217342", b"1", True, [1]):
        with pytest.raises(TypeError):
            webhooks.verify(pem, headers, body, now=wrong)  # type: ignore[arg-type]
    assert webhooks.verify(pem, headers, body, now=float(sent) + 0.99)["event"]["type"] == "followed"
    with pytest.raises(ValueError):
        webhooks.verify(pem, headers, body, now=sent, skip_freshness=True)
    with pytest.raises(TypeError):
        webhooks.verify(pem, headers, 3)  # type: ignore[arg-type]

    assert webhooks.parse("channel.followed", body.encode())["type"] == "followed"
    with pytest.raises(KickError) as e:
        webhooks.parse("kicks.gifted", body)
    assert e.value.kind == "shape"


def test_a_recorded_session_replays() -> None:
    for p in files("realtime", ".jsonl"):
        records = [json.loads(line) for line in p.read_text(encoding="utf-8").splitlines()]
        sent = [r["frame"] for r in records if r["direction"] == "out"]
        channels = [
            json.loads(line)["subscribe"]["channel"]
            for f in sent
            for line in f.split("\n")
            if "subscribe" in json.loads(line)
        ]
        s = realtime.Session(channels)
        ours = [a["text"] for a in s.open("[redacted]", 0)]
        actions = []
        for r in records:
            if r["direction"] == "in":
                for a in s.receive(r["frame"], r["ms"]):
                    if a["action"] == "send":
                        ours.append(a["text"])
                    actions.append(a)
        assert ours == sent
        assert any(a["action"] == "event" and a["event"]["type"] == "chat_message" for a in actions)
        assert any(a["action"] == "subscribe_failed" and a["code"] == 103 and a["temporary"] is False for a in actions)
        assert s.is_subscribed(channels[0])


def test_reconnect_codes_and_backoff() -> None:
    assert realtime.retry_after_ms(3501) == realtime.retry_after_ms(4500) == realtime.TERMINAL_RETRY_MS == 300_000
    assert realtime.retry_after_ms(1006) == realtime.retry_after_ms(3000) == realtime.retry_after_ms(4499) == 0
    with pytest.raises(KickError) as e:
        realtime.retry_after_ms(70_000)
    assert e.value.kind == "call"

    b = realtime.Backoff()
    assert [b.next_delay() for _ in range(7)] == [1_000, 2_000, 4_000, 8_000, 16_000, 30_000, 30_000]
    b.reset()
    assert (b.next_delay_jittered(0.0), b.next_delay_jittered(0.5), b.next()) == (500, 1_500, 4.0)
    assert (b.initial, b.maximum) == (1.0, 30.0)
    assert realtime.Backoff(0, 0).next_delay() == 1, "never a busy loop"


def test_backoff_has_a_slower_stage_for_terminal_closes() -> None:
    b = realtime.Backoff()
    assert [b.next_delay_for(300_000, 0.0) for _ in range(5)] == [300_000, 600_000, 1_200_000, 1_800_000, 1_800_000]
    assert b.next_delay_for(0, 0.0) == 500, "the ordinary stage is left as it was"
    b.reset()
    assert b.next_delay_for(300_000, 0.5) == 337_500
    assert b.next_delay_for(300_000, float("nan")) == 600_000


def test_backoff_bounds_can_be_set() -> None:
    b = realtime.Backoff()
    b.maximum = 4
    assert [b.next() for _ in range(4)] == [1.0, 2.0, 4.0, 4.0]
    b.initial = 2
    b.reset()
    assert (b.initial, b.maximum, b.next()) == (2.0, 4.0, 2.0)
    b.initial = -1
    b.reset()
    assert b.initial == 0.0 and b.next() == 0.001, "never a busy loop"


def test_every_core_function_is_reachable() -> None:
    assert "website.channel_request" in kicksdk._native.FUNCTIONS
    assert kicksdk._native.NativeError.__module__ == "kicksdk._native"


def test_packaged_licenses_are_the_repositorys() -> None:
    # pyproject's license-files cannot reach above the package directory,
    # so the package keeps copies; they must not drift.
    here, root = Path(__file__).resolve().parents[1], Path(__file__).resolve().parents[3]
    for name in ("LICENSE-MIT", "LICENSE-APACHE"):
        if not (root / name).exists():
            pytest.skip("not in the repository (an sdist)")
        assert (here / name).read_bytes() == (root / name).read_bytes(), name


def test_next_delay_for_refuses_a_bad_wait() -> None:
    b = kicksdk.realtime.Backoff()
    for bad in (-1, 1.5, "300000", True):
        with pytest.raises((TypeError, ValueError)):
            b.next_delay_for(bad, 0.0)  # type: ignore[arg-type]


def test_viewer_session_sends_what_kick_expects() -> None:
    from kicksdk import viewer

    uuid = "00000000-0000-4000-8000-000000000001"
    out = viewer.open(900000001, 900000002, uuid, 0)
    texts = [a["text"] for a in out["actions"] if a["action"] == "send"]
    assert json.loads(texts[0])["data"]["message"]["vod_id"] == uuid
    assert json.loads(texts[1])["type"] == "channel_handshake"
    out = viewer.tick(out["state"], 15001)
    assert [json.loads(a["text"])["type"] for a in out["actions"]] == ["channel_handshake"]
    out = viewer.tick(out["state"], 30002)
    assert json.loads(out["actions"][0]["text"]) == {"type": "ping"}
