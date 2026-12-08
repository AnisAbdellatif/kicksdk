defmodule Kicksdk.Viewer do
  @moduledoc """
  Viewer presence: how kick.com's player makes a viewer count.

  Kick counts the socket `wss://websockets.kick.com/viewer/v1/connect`, not the
  video fetch. This is for a real viewer's player: one socket per stream being
  watched, open only while it plays. The socket needs `Origin: https://kick.com`.

  The client token (`X-CLIENT-TOKEN`) is not embedded: Kick ships it in its own
  JavaScript and can change it. `page_request/2` fetches a channel page,
  `bundle_urls/1` lists its scripts, `find_client_token/1` reads the token out of
  the one that has it. Keep it for the process; look again on a 401/403 from
  `parse_token/2`.

  A session is plain data: `open/4` returns `%{"state" => _, "actions" => _}` and the
  other calls take that `"state"` back. Call `tick/2` about once a second.
  """

  @doc "A channel's current livestream (`/api/v2/channels/<slug>/info`)."
  @spec watch_request(String.t(), Kicksdk.endpoints()) :: Kicksdk.result(Kicksdk.request())
  def watch_request(slug, endpoints \\ nil),
    do: Kicksdk.call("viewer.watch_request", %{slug: slug, endpoints: endpoints})

  @doc "`%{\"channel_id\" => _, \"livestream_id\" => _, \"livestream_uuid\" => _}`; an error if the channel is not live."
  @spec parse_watch(integer(), binary()) :: Kicksdk.result(map())
  def parse_watch(status, body),
    do: Kicksdk.call("viewer.parse_watch", %{status: status, body: body})

  @doc "Kick's channel page (HTML): hand its body to `bundle_urls/1`."
  @spec page_request(String.t(), Kicksdk.endpoints()) :: Kicksdk.result(Kicksdk.request())
  def page_request(slug, endpoints \\ nil),
    do: Kicksdk.call("viewer.page_request", %{slug: slug, endpoints: endpoints})

  @doc "The Kick-hosted scripts a page loads, absolute, each once."
  @spec bundle_urls(binary()) :: Kicksdk.result([String.t()])
  def bundle_urls(html), do: Kicksdk.call("viewer.bundle_urls", %{html: html})

  @doc "The presence client token inside one script, or `nil`."
  @spec find_client_token(binary()) :: Kicksdk.result(String.t() | nil)
  def find_client_token(js), do: Kicksdk.call("viewer.find_client_token", %{js: js})

  @doc "The connection token request, for Kick's front-end `client_token`."
  @spec token_request(String.t(), Kicksdk.endpoints()) :: Kicksdk.result(Kicksdk.request())
  def token_request(client_token, endpoints \\ nil),
    do: Kicksdk.call("viewer.token_request", %{client_token: client_token, endpoints: endpoints})

  @doc "The connection token. A 401 or 403 means the client token is stale."
  @spec parse_token(integer(), binary()) :: Kicksdk.result(String.t())
  def parse_token(status, body),
    do: Kicksdk.call("viewer.parse_token", %{status: status, body: body})

  @doc "The socket to open (with `Origin: https://kick.com`)."
  @spec connect_url(String.t(), Kicksdk.endpoints()) :: Kicksdk.result(String.t())
  def connect_url(token, endpoints \\ nil),
    do: Kicksdk.call("viewer.connect_url", %{token: token, endpoints: endpoints})

  @doc "The socket opened. `livestream_uuid` is `parse_watch/2`'s."
  @spec open(integer(), integer(), String.t(), integer()) :: Kicksdk.result(map())
  def open(channel_id, livestream_id, livestream_uuid, now),
    do:
      Kicksdk.call("viewer.open", %{
        channel_id: channel_id,
        livestream_id: livestream_id,
        livestream_uuid: livestream_uuid,
        now: now
      })

  @doc "A text frame arrived."
  @spec receive(map(), binary()) :: Kicksdk.result(map())
  def receive(state, text), do: Kicksdk.call("viewer.receive", %{state: state, text: text})

  @doc "Send what is due, or close when a ping went unanswered."
  @spec tick(map(), integer()) :: Kicksdk.result(map())
  def tick(state, now), do: Kicksdk.call("viewer.tick", %{state: state, now: now})
end
