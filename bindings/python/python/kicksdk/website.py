"""kick.com's own endpoints (``kick.com/api/v2``): undocumented, a grey area
under Kick's terms. From a server, ``User-Agent: Mozilla/5.0`` passes where a
full browser one is refused."""

from __future__ import annotations

from typing import Any, Mapping, Optional

from . import Request, _call, _request

E = Optional[Mapping[str, str]]


def channel_request(slug: str, endpoints: E = None) -> Request:
    return _request("website.channel_request", slug=slug, endpoints=endpoints)


def parse_channel(status: int, body: str) -> dict:
    """Chatroom id, follower total, live state."""
    return _call("website.parse_channel", status=status, body=body)


def history_request(channel_id: int, endpoints: E = None) -> Request:
    return _request("website.history_request", channel_id=channel_id, endpoints=endpoints)


def parse_history(status: int, body: str) -> dict:
    """``{"messages": [...], "pinned": event | None}``"""
    return _call("website.parse_history", status=status, body=body)


def channel_user_request(channel_slug: str, username: str, endpoints: E = None) -> Request:
    return _request("website.channel_user_request", channel_slug=channel_slug, username=username, endpoints=endpoints)


def parse_channel_user(status: int, body: str) -> dict:
    return _call("website.parse_channel_user", status=status, body=body)


def me_request(session: str, channel_slug: str, endpoints: E = None) -> Request:
    return _request("website.me_request", session=session, channel_slug=channel_slug, endpoints=endpoints)


def parse_me(status: int, body: str) -> dict:
    return _call("website.parse_me", status=status, body=body)


def ban_request(session: str, channel_slug: str, username: str, endpoints: E = None) -> Request:
    return _request("website.ban_request", session=session, channel_slug=channel_slug, username=username, endpoints=endpoints)


def timeout_request(session: str, channel_slug: str, username: str, minutes: int, endpoints: E = None) -> Request:
    return _request(
        "website.timeout_request",
        session=session,
        channel_slug=channel_slug,
        username=username,
        minutes=minutes,
        endpoints=endpoints,
    )


def unban_request(session: str, channel_slug: str, username: str, endpoints: E = None) -> Request:
    return _request("website.unban_request", session=session, channel_slug=channel_slug, username=username, endpoints=endpoints)


def delete_message_request(session: str, chatroom_id: int, message_id: str, endpoints: E = None) -> Request:
    return _request(
        "website.delete_message_request", session=session, chatroom_id=chatroom_id, message_id=message_id, endpoints=endpoints
    )


def pin_request(session: str, channel_slug: str, message: Any, minutes: int, endpoints: E = None) -> Request:
    return _request(
        "website.pin_request", session=session, channel_slug=channel_slug, message=message, minutes=minutes, endpoints=endpoints
    )


def unpin_request(session: str, channel_slug: str, endpoints: E = None) -> Request:
    return _request("website.unpin_request", session=session, channel_slug=channel_slug, endpoints=endpoints)


def follow_request(session: str, channel_slug: str, endpoints: E = None) -> Request:
    """Follows a channel as the viewer. Unverified (KICK.md §5.4); read the answer with parse_action."""
    return _request("website.follow_request", session=session, channel_slug=channel_slug, endpoints=endpoints)


def unfollow_request(session: str, channel_slug: str, endpoints: E = None) -> Request:
    """Unfollows a channel as the viewer. Unverified (KICK.md §5.4); read the answer with parse_action."""
    return _request("website.unfollow_request", session=session, channel_slug=channel_slug, endpoints=endpoints)


def send_request(
    session: str,
    chatroom_id: int,
    content: str,
    message_ref: str,
    reply_to: Optional[Mapping[str, Any]] = None,
    endpoints: E = None,
) -> Request:
    """A message, or a reply when ``reply_to`` is
    ``{"message_id", "content", "sender_id", "sender_username"}``."""
    return _request(
        "website.send_request",
        session=session,
        chatroom_id=chatroom_id,
        content=content,
        message_ref=message_ref,
        reply_to=dict(reply_to) if reply_to else None,
        endpoints=endpoints,
    )


def parse_action(status: int, body: str) -> None:
    _call("website.parse_action", status=status, body=body)


def followed_request(session: str, cursor: Optional[int] = None, endpoints: E = None) -> Request:
    return _request("website.followed_request", session=session, cursor=cursor, endpoints=endpoints)


def parse_followed(status: int, body: str) -> dict:
    return _call("website.parse_followed", status=status, body=body)


def user_request(session: str, endpoints: E = None) -> Request:
    return _request("website.user_request", session=session, endpoints=endpoints)


def parse_user(status: int, body: str) -> dict:
    return _call("website.parse_user", status=status, body=body)


def parse_hls_master(base: str, playlist: str) -> list[dict]:
    """The variants of a live channel's HLS master playlist (its ``playback_url``), highest bandwidth first."""
    return _call("hls.parse_master", base=base, playlist=playlist)


def rewrite_hls_prefetch(base: str, playlist: str) -> str:
    """A live variant playlist with ``#EXT-X-PREFETCH`` entries turned into segments."""
    return _call("hls.rewrite_prefetch", base=base, playlist=playlist)


def thumbnail_url(channel_id: int, height: int = 720, endpoints: E = None) -> str:
    """The preview image of a live channel (a plain GET, no session)."""
    return _call("website.thumbnail_url", channel_id=channel_id, height=height, endpoints=endpoints)


def emotes_request(channel_slug: str, endpoints: E = None) -> Request:
    return _request("website.emotes_request", channel_slug=channel_slug, endpoints=endpoints)


def parse_emotes(status: int, body: str) -> list[dict]:
    return _call("website.parse_emotes", status=status, body=body)


def channel_links_request(slug: str, endpoints: E = None) -> Request:
    return _request("website.channel_links_request", slug=slug, endpoints=endpoints)


def parse_channel_links(status: int, body: str) -> list[dict]:
    return _call("website.parse_channel_links", status=status, body=body)


def channel_videos_request(channel_id: int, endpoints: E = None) -> Request:
    return _request("website.channel_videos_request", channel_id=channel_id, endpoints=endpoints)


def parse_channel_videos(status: int, body: str) -> list[dict]:
    return _call("website.parse_channel_videos", status=status, body=body)


def video_request(channel_id: int, uuid: str, endpoints: E = None) -> Request:
    return _request("website.video_request", channel_id=channel_id, uuid=uuid, endpoints=endpoints)


def parse_video(status: int, body: str) -> dict:
    return _call("website.parse_video", status=status, body=body)


def rewards_request(slug: str, endpoints: E = None) -> Request:
    return _request("website.rewards_request", slug=slug, endpoints=endpoints)


def parse_rewards(status: int, body: str) -> list[dict]:
    return _call("website.parse_rewards", status=status, body=body)


def points_request(session: str, channel_slug: str, endpoints: E = None) -> Request:
    return _request("website.points_request", session=session, channel_slug=channel_slug, endpoints=endpoints)


def parse_points(status: int, body: str) -> int:
    return _call("website.parse_points", status=status, body=body)


def redeem_request(
    session: str,
    channel_slug: str,
    reward_id: str,
    transaction_id: str,
    message: Optional[str] = None,
    endpoints: E = None,
) -> Request:
    return _request(
        "website.redeem_request",
        session=session,
        channel_slug=channel_slug,
        reward_id=reward_id,
        transaction_id=transaction_id,
        message=message,
        endpoints=endpoints,
    )


def featured_request(language: str = "en", endpoints: E = None) -> Request:
    return _request("website.featured_request", language=language, endpoints=endpoints)


def parse_featured(status: int, body: str) -> list[dict]:
    return _call("website.parse_featured", status=status, body=body)


def sidebar_request(session: str, lang_code: str = "en", endpoints: E = None) -> Request:
    return _request("website.sidebar_request", session=session, lang_code=lang_code, endpoints=endpoints)


def parse_sidebar(status: int, body: str) -> list[dict]:
    return _call("website.parse_sidebar", status=status, body=body)


def similar_request(
    session: str, channel_ids: list[int], lang_code: str = "en", limit: int = 5, endpoints: E = None
) -> Request:
    return _request(
        "website.similar_request",
        session=session,
        channel_ids=channel_ids,
        lang_code=lang_code,
        limit=limit,
        endpoints=endpoints,
    )


def parse_similar(status: int, body: str) -> list[dict]:
    return _call("website.parse_similar", status=status, body=body)


def challenges_request(session: str, endpoints: E = None) -> Request:
    return _request("website.challenges_request", session=session, endpoints=endpoints)


def parse_challenges(status: int, body: str) -> list[dict]:
    return _call("website.parse_challenges", status=status, body=body)


def claim_challenge_request(session: str, challenge_id: str, endpoints: E = None) -> Request:
    return _request("website.claim_challenge_request", session=session, challenge_id=challenge_id, endpoints=endpoints)


def parse_challenge_claim(status: int, body: str) -> dict:
    return _call("website.parse_challenge_claim", status=status, body=body)


def level_request(session: str, endpoints: E = None) -> Request:
    return _request("website.level_request", session=session, endpoints=endpoints)


def parse_level(status: int, body: str) -> dict:
    return _call("website.parse_level", status=status, body=body)


def streak_request(session: str, window_size: int = 7, endpoints: E = None) -> Request:
    return _request("website.streak_request", session=session, window_size=window_size, endpoints=endpoints)


def parse_streak(status: int, body: str) -> dict:
    return _call("website.parse_streak", status=status, body=body)


def search_request(query: str, endpoints: E = None) -> Request:
    return _request("website.search_request", query=query, endpoints=endpoints)


def parse_search(status: int, body: str) -> list:
    return _call("website.parse_search", status=status, body=body)


def chatroom_settings_request(slug: str, endpoints: E = None) -> Request:
    return _request("website.chatroom_settings_request", slug=slug, endpoints=endpoints)


def parse_chatroom_settings(status: int, body: str) -> dict:
    return _call("website.parse_chatroom_settings", status=status, body=body)


def current_viewers_request(livestream_ids: list[int], endpoints: E = None) -> Request:
    return _request("website.current_viewers_request", livestream_ids=livestream_ids, endpoints=endpoints)


def parse_current_viewers(status: int, body: str) -> list:
    return _call("website.parse_current_viewers", status=status, body=body)


def session_request(
    session: str,
    method: str,
    path: str,
    body: Optional[Any] = None,
    endpoints: E = None,
) -> Request:
    return _request(
        "website.session_request",
        session=session,
        method=method,
        path=path,
        body=body,
        endpoints=endpoints,
    )


def parse_json(status: int, body: str) -> Any:
    return _call("website.parse_json", status=status, body=body)

