defmodule Kicksdk.Website do
  @moduledoc """
  The endpoints kick.com's own frontend uses (`kick.com/api/v2`).

  Undocumented and a grey area under Kick's terms: treat a failure as a gap,
  never a zero. The only source of the **chatroom id** and the **follower
  total**. From a server, a bare `User-Agent: Mozilla/5.0` passes where a full
  browser one is refused ("Request blocked by security policy").

  A slug or username that is empty, `.` or `..`, or not UTF-8, is refused:
  those builders return `{:ok, request}` or `{:error, {:invalid, what}}`.
  """

  import Kicksdk, only: [encode_endpoints: 1, request: 1]
  alias Kicksdk.Native

  @doc "A channel by slug."
  @spec channel_request(String.t(), Kicksdk.endpoints()) :: Kicksdk.result(Kicksdk.request())
  def channel_request(slug, endpoints \\ nil),
    do: request(Native.channel_request(encode_endpoints(endpoints), slug))

  @doc "Reads a channel answer: chatroom id, followers (number or string upstream), live state."
  @spec parse_channel(integer(), binary()) :: Kicksdk.result(map())
  def parse_channel(status, body),
    do:
      if(Native.dirty?(body),
        do: Native.parse_channel_dirty(status, body),
        else: Native.parse_channel(status, body)
      )

  @doc "Recent chat and the pin, by channel id."
  @spec history_request(non_neg_integer(), Kicksdk.endpoints()) :: Kicksdk.request()
  def history_request(channel_id, endpoints \\ nil),
    do: request(Native.history_request(encode_endpoints(endpoints), channel_id))

  @doc ~s(Reads a history answer: `%{"messages" => […], "pinned" => event | nil}`.)
  @spec parse_history(integer(), binary()) :: Kicksdk.result(map())
  def parse_history(status, body),
    do:
      if(Native.dirty?(body),
        do: Native.parse_history_dirty(status, body),
        else: Native.parse_history(status, body)
      )

  @doc "A user as a channel sees them; a 404 means the channel does not know the name."
  @spec channel_user_request(String.t(), String.t(), Kicksdk.endpoints()) :: Kicksdk.result(Kicksdk.request())
  def channel_user_request(slug, username, endpoints \\ nil),
    do: request(Native.channel_user_request(encode_endpoints(endpoints), slug, username))

  @doc "Reads a channel user answer."
  @spec parse_channel_user(integer(), binary()) :: Kicksdk.result(map())
  def parse_channel_user(status, body),
    do:
      if(Native.dirty?(body),
        do: Native.parse_channel_user_dirty(status, body),
        else: Native.parse_channel_user(status, body)
      )

  # Acting as a viewer: `session` is kick.com's `session_token`. Never log it.
  # These go through Kicksdk.call/2 and, like every builder that can refuse
  # its arguments, return `{:ok, request}` or `{:error, reason}`: for what
  # Kick would refuse anyway (a timeout over a week, an empty message), a
  # path segment that is empty, `.` or `..`, a session token with a line
  # break.

  @doc "The signed-in viewer's standing on a channel."
  @spec me_request(String.t(), String.t(), Kicksdk.endpoints()) :: Kicksdk.result(Kicksdk.request())
  def me_request(session, channel_slug, endpoints \\ nil),
    do: Kicksdk.call_request("website.me_request", %{session: session, channel_slug: channel_slug}, endpoints)

  @doc "Reads a `me` answer: `is_moderator`, `is_broadcaster`, `is_super_admin`."
  @spec parse_me(integer(), binary()) :: Kicksdk.result(map())
  def parse_me(status, body), do: Kicksdk.call("website.parse_me", %{status: status, body: body})

  @doc "Bans a user for good."
  @spec ban_request(String.t(), String.t(), String.t(), Kicksdk.endpoints()) ::
          Kicksdk.result(Kicksdk.request())
  def ban_request(session, channel_slug, username, endpoints \\ nil),
    do:
      Kicksdk.call_request(
        "website.ban_request",
        %{session: session, channel_slug: channel_slug, username: username},
        endpoints
      )

  @doc "Times a user out for `minutes` (1 to 10080)."
  @spec timeout_request(String.t(), String.t(), String.t(), pos_integer(), Kicksdk.endpoints()) ::
          Kicksdk.result(Kicksdk.request())
  def timeout_request(session, channel_slug, username, minutes, endpoints \\ nil),
    do:
      Kicksdk.call_request(
        "website.timeout_request",
        %{session: session, channel_slug: channel_slug, username: username, minutes: minutes},
        endpoints
      )

  @doc "Lifts a ban or timeout."
  @spec unban_request(String.t(), String.t(), String.t(), Kicksdk.endpoints()) ::
          Kicksdk.result(Kicksdk.request())
  def unban_request(session, channel_slug, username, endpoints \\ nil),
    do:
      Kicksdk.call_request(
        "website.unban_request",
        %{session: session, channel_slug: channel_slug, username: username},
        endpoints
      )

  @doc "Deletes a message (needs the chatroom id)."
  @spec delete_message_request(String.t(), non_neg_integer(), String.t(), Kicksdk.endpoints()) ::
          Kicksdk.result(Kicksdk.request())
  def delete_message_request(session, chatroom_id, message_id, endpoints \\ nil),
    do:
      Kicksdk.call_request(
        "website.delete_message_request",
        %{session: session, chatroom_id: chatroom_id, message_id: message_id},
        endpoints
      )

  @doc "Pins `message` (the feed's data for it, whole) for `minutes`."
  @spec pin_request(String.t(), String.t(), map() | String.t(), pos_integer(), Kicksdk.endpoints()) ::
          Kicksdk.result(Kicksdk.request())
  def pin_request(session, channel_slug, message, minutes, endpoints \\ nil),
    do:
      Kicksdk.call_request(
        "website.pin_request",
        %{session: session, channel_slug: channel_slug, message: message, minutes: minutes},
        endpoints
      )

  @doc "Removes the pin."
  @spec unpin_request(String.t(), String.t(), Kicksdk.endpoints()) :: Kicksdk.result(Kicksdk.request())
  def unpin_request(session, channel_slug, endpoints \\ nil),
    do:
      Kicksdk.call_request(
        "website.unpin_request",
        %{session: session, channel_slug: channel_slug},
        endpoints
      )

  @doc "Follows a channel as the viewer. Unverified (KICK.md §5.4); read the answer with `parse_action/2`."
  @spec follow_request(String.t(), String.t(), Kicksdk.endpoints()) :: Kicksdk.result(Kicksdk.request())
  def follow_request(session, channel_slug, endpoints \\ nil),
    do:
      Kicksdk.call_request(
        "website.follow_request",
        %{session: session, channel_slug: channel_slug},
        endpoints
      )

  @doc "Unfollows a channel as the viewer. Unverified (KICK.md §5.4); read the answer with `parse_action/2`."
  @spec unfollow_request(String.t(), String.t(), Kicksdk.endpoints()) :: Kicksdk.result(Kicksdk.request())
  def unfollow_request(session, channel_slug, endpoints \\ nil),
    do:
      Kicksdk.call_request(
        "website.unfollow_request",
        %{session: session, channel_slug: channel_slug},
        endpoints
      )

  @doc """
  Sends a message, or a reply when `reply_to` is
  `%{message_id: …, content: …, sender_id: …, sender_username: …}`.
  """
  @spec send_request(
          String.t(),
          non_neg_integer(),
          String.t(),
          String.t(),
          map() | nil,
          Kicksdk.endpoints()
        ) :: Kicksdk.result(Kicksdk.request())
  def send_request(session, chatroom_id, content, message_ref, reply_to \\ nil, endpoints \\ nil),
    do:
      Kicksdk.call_request(
        "website.send_request",
        %{
          session: session,
          chatroom_id: chatroom_id,
          content: content,
          message_ref: message_ref,
          reply_to: reply_to
        },
        endpoints
      )

  @doc "Whether an acting call worked: `{:ok, nil}` or `{:error, {:status, code, excerpt}}`."
  @spec parse_action(integer(), binary()) :: Kicksdk.result(nil)
  def parse_action(status, body), do: Kicksdk.call("website.parse_action", %{status: status, body: body})

  @doc "Followed channels for the viewer."
  @spec followed_request(String.t(), non_neg_integer() | nil, Kicksdk.endpoints()) ::
          Kicksdk.result(Kicksdk.request())
  def followed_request(session, cursor \\ nil, endpoints \\ nil) do
    args = if cursor, do: %{session: session, cursor: cursor}, else: %{session: session}
    Kicksdk.call_request("website.followed_request", args, endpoints)
  end

  @doc "The signed-in viewer's own account (`GET /api/v1/user`)."
  @spec user_request(String.t(), Kicksdk.endpoints()) :: Kicksdk.result(map())
  def user_request(session, endpoints \\ nil),
    do: Kicksdk.call_request("website.user_request", %{session: session}, endpoints)

  @doc "Reads a user answer."
  @spec parse_user(integer(), binary()) :: Kicksdk.result(map())
  def parse_user(status, body),
    do: Kicksdk.call("website.parse_user", %{status: status, body: body})

  @doc "The variants of a live channel's HLS master playlist (its `playback_url`), highest bandwidth first."
  @spec parse_hls_master(String.t(), binary()) :: Kicksdk.result([map()])
  def parse_hls_master(base, playlist),
    do: Kicksdk.call("hls.parse_master", %{base: base, playlist: playlist})

  @doc "A live variant playlist with `#EXT-X-PREFETCH` entries turned into segments."
  @spec rewrite_hls_prefetch(String.t(), binary()) :: Kicksdk.result(String.t())
  def rewrite_hls_prefetch(base, playlist),
    do: Kicksdk.call("hls.rewrite_prefetch", %{base: base, playlist: playlist})

  @doc "The preview image URL of a live channel (a plain GET, no session)."
  @spec thumbnail_url(integer(), integer(), Kicksdk.endpoints()) :: Kicksdk.result(String.t())
  def thumbnail_url(channel_id, height \\ 720, endpoints \\ nil),
    do:
      Kicksdk.call("website.thumbnail_url", %{
        channel_id: channel_id,
        height: height,
        endpoints: endpoints
      })

  @doc "A channel's emote sets (`GET /emotes/<slug>`, no session)."
  @spec emotes_request(String.t(), Kicksdk.endpoints()) :: Kicksdk.result(map())
  def emotes_request(channel_slug, endpoints \\ nil),
    do: Kicksdk.call_request("website.emotes_request", %{channel_slug: channel_slug}, endpoints)

  @doc "Reads an emote sets answer."
  @spec parse_emotes(integer(), binary()) :: Kicksdk.result([map()])
  def parse_emotes(status, body),
    do: Kicksdk.call("website.parse_emotes", %{status: status, body: body})

  @doc "A channel's link cards (`GET /api/v2/channels/<slug>/links`, no session)."
  @spec channel_links_request(String.t(), Kicksdk.endpoints()) :: Kicksdk.result(map())
  def channel_links_request(slug, endpoints \\ nil),
    do: Kicksdk.call_request("website.channel_links_request", %{slug: slug}, endpoints)

  @doc "Reads a channel links answer, by `order` ascending."
  @spec parse_channel_links(integer(), binary()) :: Kicksdk.result([map()])
  def parse_channel_links(status, body),
    do: Kicksdk.call("website.parse_channel_links", %{status: status, body: body})

  @doc "A channel's past broadcasts (`GET web.kick.com/api/v1/channels/<channel_id>/videos`, no session)."
  @spec channel_videos_request(non_neg_integer(), Kicksdk.endpoints()) :: Kicksdk.result(map())
  def channel_videos_request(channel_id, endpoints \\ nil),
    do: Kicksdk.call_request("website.channel_videos_request", %{channel_id: channel_id}, endpoints)

  @doc "Reads a channel videos answer."
  @spec parse_channel_videos(integer(), binary()) :: Kicksdk.result([map()])
  def parse_channel_videos(status, body),
    do: Kicksdk.call("website.parse_channel_videos", %{status: status, body: body})

  @doc """
  One past broadcast by channel id and uuid
  (`GET web.kick.com/api/v1/channels/<channel_id>/videos/<uuid>`, no session).
  """
  @spec video_request(non_neg_integer(), String.t(), Kicksdk.endpoints()) :: Kicksdk.result(map())
  def video_request(channel_id, uuid, endpoints \\ nil),
    do: Kicksdk.call_request("website.video_request", %{channel_id: channel_id, uuid: uuid}, endpoints)

  @doc "Reads a video answer."
  @spec parse_video(integer(), binary()) :: Kicksdk.result(map())
  def parse_video(status, body),
    do: Kicksdk.call("website.parse_video", %{status: status, body: body})

  @doc "A channel's channel-points rewards (`GET /api/v2/channels/<slug>/rewards`, no session)."
  @spec rewards_request(String.t(), Kicksdk.endpoints()) :: Kicksdk.result(map())
  def rewards_request(slug, endpoints \\ nil),
    do: Kicksdk.call_request("website.rewards_request", %{slug: slug}, endpoints)

  @doc "Reads a rewards answer."
  @spec parse_rewards(integer(), binary()) :: Kicksdk.result([map()])
  def parse_rewards(status, body),
    do: Kicksdk.call("website.parse_rewards", %{status: status, body: body})

  @doc "The viewer's channel-points balance on a channel (needs a session)."
  @spec points_request(String.t(), String.t(), Kicksdk.endpoints()) :: Kicksdk.result(map())
  def points_request(session, channel_slug, endpoints \\ nil),
    do:
      Kicksdk.call_request(
        "website.points_request",
        %{session: session, channel_slug: channel_slug},
        endpoints
      )

  @doc "Reads a points answer."
  @spec parse_points(integer(), binary()) :: Kicksdk.result(non_neg_integer())
  def parse_points(status, body),
    do: Kicksdk.call("website.parse_points", %{status: status, body: body})

  @doc "Redeems a reward as the viewer."
  @spec redeem_request(
          String.t(),
          String.t(),
          String.t(),
          String.t(),
          String.t() | nil,
          Kicksdk.endpoints()
        ) :: Kicksdk.result(map())
  def redeem_request(session, channel_slug, reward_id, transaction_id, message \\ nil, endpoints \\ nil),
    do:
      Kicksdk.call_request(
        "website.redeem_request",
        %{
          session: session,
          channel_slug: channel_slug,
          reward_id: reward_id,
          transaction_id: transaction_id,
          message: message
        },
        endpoints
      )

  @doc "The featured live channels signed-out visitors see (no session)."
  @spec featured_request(String.t(), Kicksdk.endpoints()) :: Kicksdk.result(map())
  def featured_request(language \\ "en", endpoints \\ nil),
    do: Kicksdk.call_request("website.featured_request", %{language: language}, endpoints)

  @doc "Reads a featured channels answer."
  @spec parse_featured(integer(), binary()) :: Kicksdk.result([map()])
  def parse_featured(status, body),
    do: Kicksdk.call("website.parse_featured", %{status: status, body: body})

  @doc "The live channels kick.com's sidebar recommends (needs a session)."
  @spec sidebar_request(String.t(), String.t(), Kicksdk.endpoints()) :: Kicksdk.result(map())
  def sidebar_request(session, lang_code \\ "en", endpoints \\ nil),
    do:
      Kicksdk.call_request(
        "website.sidebar_request",
        %{session: session, lang_code: lang_code},
        endpoints
      )

  @doc "Reads a sidebar recommendations answer."
  @spec parse_sidebar(integer(), binary()) :: Kicksdk.result([map()])
  def parse_sidebar(status, body),
    do: Kicksdk.call("website.parse_sidebar", %{status: status, body: body})

  @doc "Channels similar to `channel_ids` (needs a session)."
  @spec similar_request(String.t(), [integer()], String.t(), pos_integer(), Kicksdk.endpoints()) ::
          Kicksdk.result(map())
  def similar_request(session, channel_ids, lang_code \\ "en", limit \\ 5, endpoints \\ nil),
    do:
      Kicksdk.call_request(
        "website.similar_request",
        %{session: session, channel_ids: channel_ids, lang_code: lang_code, limit: limit},
        endpoints
      )

  @doc "Reads a similar channels answer."
  @spec parse_similar(integer(), binary()) :: Kicksdk.result([map()])
  def parse_similar(status, body),
    do: Kicksdk.call("website.parse_similar", %{status: status, body: body})

  @doc "The viewer's Daily Reward and event challenges (needs a session)."
  @spec challenges_request(String.t(), Kicksdk.endpoints()) :: Kicksdk.result(map())
  def challenges_request(session, endpoints \\ nil),
    do: Kicksdk.call_request("website.challenges_request", %{session: session}, endpoints)

  @doc "Reads a challenges answer."
  @spec parse_challenges(integer(), binary()) :: Kicksdk.result([map()])
  def parse_challenges(status, body),
    do: Kicksdk.call("website.parse_challenges", %{status: status, body: body})

  @doc "Claims one Daily Reward or event challenge (needs a session)."
  @spec claim_challenge_request(String.t(), String.t(), Kicksdk.endpoints()) :: Kicksdk.result(map())
  def claim_challenge_request(session, challenge_id, endpoints \\ nil),
    do:
      Kicksdk.call_request(
        "website.claim_challenge_request",
        %{session: session, challenge_id: challenge_id},
        endpoints
      )

  @doc "Reads a claim answer."
  @spec parse_challenge_claim(integer(), binary()) :: Kicksdk.result(map())
  def parse_challenge_claim(status, body),
    do: Kicksdk.call("website.parse_challenge_claim", %{status: status, body: body})

  @doc "The viewer's global level (needs a session)."
  @spec level_request(String.t(), Kicksdk.endpoints()) :: Kicksdk.result(map())
  def level_request(session, endpoints \\ nil),
    do: Kicksdk.call_request("website.level_request", %{session: session}, endpoints)

  @doc "Reads a level answer."
  @spec parse_level(integer(), binary()) :: Kicksdk.result(map())
  def parse_level(status, body),
    do: Kicksdk.call("website.parse_level", %{status: status, body: body})

  @doc "The viewer's daily-reward streak (needs a session)."
  @spec streak_request(String.t(), integer(), Kicksdk.endpoints()) :: Kicksdk.result(map())
  def streak_request(session, window_size \\ 7, endpoints \\ nil),
    do:
      Kicksdk.call_request(
        "website.streak_request",
        %{session: session, window_size: window_size},
        endpoints
      )

  @doc "Reads a streak answer."
  @spec parse_streak(integer(), binary()) :: Kicksdk.result(map())
  def parse_streak(status, body),
    do: Kicksdk.call("website.parse_streak", %{status: status, body: body})

  @doc "Reads a followed channels answer."
  @spec parse_followed(integer(), binary()) :: Kicksdk.result(map())
  def parse_followed(status, body),
    do: Kicksdk.call("website.parse_followed", %{status: status, body: body})

  @doc "Channel search by name (Kick wants at least 3 characters); needs no session."
  @spec search_request(String.t(), Kicksdk.endpoints()) :: Kicksdk.result(Kicksdk.request())
  def search_request(query, endpoints \\ nil),
    do: Kicksdk.call_request("website.search_request", %{query: query}, endpoints)

  @doc "Reads a channel search answer: a list of channels."
  @spec parse_search(integer(), binary()) :: Kicksdk.result([map()])
  def parse_search(status, body),
    do: Kicksdk.call("website.parse_search", %{status: status, body: body})

  @doc "A channel's chat rules (slow, followers, subscribers, emotes, account age); needs no session."
  @spec chatroom_settings_request(String.t(), Kicksdk.endpoints()) :: Kicksdk.result(Kicksdk.request())
  def chatroom_settings_request(slug, endpoints \\ nil),
    do: Kicksdk.call_request("website.chatroom_settings_request", %{slug: slug}, endpoints)

  @doc "Reads a channel's chat rules."
  @spec parse_chatroom_settings(integer(), binary()) :: Kicksdk.result(map())
  def parse_chatroom_settings(status, body),
    do: Kicksdk.call("website.parse_chatroom_settings", %{status: status, body: body})

  @doc "Viewers of up to 10 live streams by livestream id; needs no session."
  @spec current_viewers_request([non_neg_integer()], Kicksdk.endpoints()) ::
          Kicksdk.result(Kicksdk.request())
  def current_viewers_request(livestream_ids, endpoints \\ nil),
    do:
      Kicksdk.call_request(
        "website.current_viewers_request",
        %{livestream_ids: livestream_ids},
        endpoints
      )

  @doc "Reads a current viewers answer: a list of `%{livestream_id, viewers, show_view_count}`."
  @spec parse_current_viewers(integer(), binary()) :: Kicksdk.result([map()])
  def parse_current_viewers(status, body),
    do: Kicksdk.call("website.parse_current_viewers", %{status: status, body: body})

  @doc "A generic request to any kick.com website endpoint with the session."
  @spec session_request(
          String.t(),
          String.t(),
          String.t(),
          map() | list() | number() | String.t() | boolean() | nil,
          Kicksdk.endpoints()
        ) :: Kicksdk.result(Kicksdk.request())
  def session_request(session, method, path, body \\ nil, endpoints \\ nil) do
    args =
      if is_nil(body),
        do: %{session: session, method: method, path: path},
        else: %{session: session, method: method, path: path, body: body}

    Kicksdk.call_request("website.session_request", args, endpoints)
  end

  @doc "Reads a JSON answer."
  @spec parse_json(integer(), binary()) :: Kicksdk.result(any())
  def parse_json(status, body),
    do: Kicksdk.call("website.parse_json", %{status: status, body: body})
end
