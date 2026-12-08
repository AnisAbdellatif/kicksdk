"""Viewer presence: how kick.com's player makes a viewer count.

Kick counts the socket ``wss://websockets.kick.com/viewer/v1/connect``, not the
video fetch. This is for a real viewer's player: one socket per stream being
watched, open only while it plays. The socket needs ``Origin: https://kick.com``
(:data:`REQUIRED_ORIGIN`).

The client token (``X-CLIENT-TOKEN``) is not embedded here: Kick ships it in its
own JavaScript and can change it. :func:`page_request` fetches a channel page,
:func:`bundle_urls` lists its scripts, :func:`find_client_token` reads the token
out of the one that has it. Keep it for the process; look again on a 401/403
from :func:`parse_token`.

A session is plain data: ``open`` returns ``{"state", "actions"}`` and the
other calls take that ``state`` back. Call :func:`tick` about once a second.
"""

from __future__ import annotations

from typing import Mapping, Optional

from . import Request, _call, _request

REQUIRED_ORIGIN = "https://kick.com"

E = Optional[Mapping[str, str]]


def watch_request(slug: str, endpoints: E = None) -> Request:
    """A channel's current livestream (``/api/v2/channels/<slug>/info``)."""
    return _request("viewer.watch_request", slug=slug, endpoints=endpoints)


def parse_watch(status: int, body: str) -> dict:
    """``{"channel_id", "livestream_id", "livestream_uuid"}``; an error if the channel is not live."""
    return _call("viewer.parse_watch", status=status, body=body)


def page_request(slug: str, endpoints: E = None) -> Request:
    """Kick's channel page (HTML): hand its body to :func:`bundle_urls`."""
    return _request("viewer.page_request", slug=slug, endpoints=endpoints)


def bundle_urls(html: str) -> list[str]:
    """The Kick-hosted scripts a page loads, absolute, each once."""
    return _call("viewer.bundle_urls", html=html)


def find_client_token(js: str) -> Optional[str]:
    """The presence client token inside one script, or ``None``."""
    return _call("viewer.find_client_token", js=js)


def token_request(client_token: str, endpoints: E = None) -> Request:
    """The connection token request, for Kick's front-end ``client_token``."""
    return _request("viewer.token_request", client_token=client_token, endpoints=endpoints)


def parse_token(status: int, body: str) -> str:
    """The connection token. A 401 or 403 means the client token is stale."""
    return _call("viewer.parse_token", status=status, body=body)


def connect_url(token: str, endpoints: E = None) -> str:
    """The socket to open (with ``Origin: https://kick.com``)."""
    return _call("viewer.connect_url", token=token, endpoints=endpoints)


def open(channel_id: int, livestream_id: int, livestream_uuid: str, now: int) -> dict:  # noqa: A001
    """The socket opened: ``{"state", "actions"}``. ``livestream_uuid`` is :func:`parse_watch`'s."""
    return _call(
        "viewer.open",
        channel_id=channel_id,
        livestream_id=livestream_id,
        livestream_uuid=livestream_uuid,
        now=now,
    )


def receive(state: dict, text: str) -> dict:
    """A text frame arrived: ``{"state", "actions"}``."""
    return _call("viewer.receive", state=state, text=text)


def tick(state: dict, now: int) -> dict:
    """Send what is due, or close when a ping went unanswered: ``{"state", "actions"}``."""
    return _call("viewer.tick", state=state, now=now)
