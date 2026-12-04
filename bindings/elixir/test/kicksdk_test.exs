defmodule KicksdkTest do
  # The NIF against the shared fixtures in the repository's fixtures/: the
  # same recordings the Rust and JavaScript tests read.
  use ExUnit.Case, async: true

  alias Kicksdk.{Events, PublicApi, Realtime, Website}
  alias Kicksdk.Realtime.Session

  @fixtures Path.expand("../../../fixtures", __DIR__)

  defp files(dir, part \\ ""),
    do:
      Path.wildcard(Path.join([@fixtures, dir, "*"]))
      |> Enum.filter(&String.contains?(&1, part))
      |> Enum.sort()

  defp response(path) do
    %{"response" => %{"status" => status, "body" => body}} = path |> File.read!() |> JSON.decode!()
    {status, body}
  end

  test "events are typed with string keys, unknown ones kept by name" do
    assert %{"type" => "host", "host_username" => "A", "viewers" => 3} =
             Events.parse("App\\Events\\StreamHostEvent", ~s({"host_username":"A","number_viewers":3}))

    assert Events.parse("NewThing", "{}") == %{"type" => "unknown", "name" => "NewThing"}
    assert [%{"type" => "emote", "count" => 2}] = Events.parse_content("[emote:1:X] [emote:1:X]", true)

    assert [
             %{"type" => "mention", "username" => "a"},
             %{"type" => "text"},
             %{"type" => "link", "url" => "https://x.y"}
           ] =
             Events.parse_content_rich("@a https://x.y")
  end

  test "requests carry Kick's origin and tuple headers; endpoints can be overridden" do
    r = Realtime.chat_connection_request(668, "c1", %{realtime: "http://localhost:9/rt"})
    assert r["method"] == "POST"
    assert r["url"] == "http://localhost:9/rt/channels/668/chat/connection"
    assert {"origin", "https://kick.com"} in r["headers"]

    assert {:ok, [first, _, _]} =
             PublicApi.livestreams_requests("t", Enum.to_list(1..250), %{api: "http://x"})

    assert String.starts_with?(first["url"], "http://x/public/v1/users/livestreams?user_id=1&")

    assert {:ok,
            %{
              "url" =>
                "https://api.kick.com/public/v2/livestreams?category_id=5&language_code=en&limit=10&cursor=c"
            }} =
             PublicApi.livestreams_page_request("t",
               category_ids: [5],
               language_codes: ["en"],
               limit: 10,
               cursor: "c"
             )

    assert {:error, {:invalid, _}} = PublicApi.channels_by_ids_request("t", [])
  end

  test "livestreams polls are read" do
    for path <- files("public_api", "livestreams-poll") do
      {status, body} = response(path)
      assert {:ok, streams} = PublicApi.parse_livestreams(status, body)
      for s <- streams, do: assert(String.ends_with?(s["started_at"], "Z"))
    end

    {status, body} = response(Path.join(@fixtures, "docs/public_api/v2-livestreams.json"))

    assert {:ok, %{"data" => [%{"slug" => "streamer-123"}], "next_cursor" => cursor}} =
             PublicApi.parse_livestreams_page(status, body)

    assert is_binary(cursor)
  end

  test "one unknown slug fails a /channels batch" do
    for path <- files("public_api", "-channels") do
      case response(path) do
        {400, body} -> assert {:error, {:status, 400, _}} = PublicApi.parse_channels(400, body)
        {status, body} -> assert {:ok, [_ | _]} = PublicApi.parse_channels(status, body)
      end
    end
  end

  test "website channel socials and links" do
    [path] = files("website", "0011-channel")
    {status, body} = response(path)

    assert {:ok, %{"instagram" => ig, "twitter" => nil, "facebook" => nil}} =
             Website.parse_channel(status, body)

    assert is_binary(ig)

    assert {:ok, %{"url" => "https://kick.com/api/v2/channels/abc/links"}} =
             Website.channel_links_request("abc")

    [path] = files("website", "channel-links.json")
    {status, body} = response(path)

    assert {:ok, [%{"title" => nil, "order" => 0}, %{"order" => 1}, %{"link" => nil, "order" => 2}]} =
             Website.parse_channel_links(status, body)

    [path] = files("website", "links-missing")
    {status, body} = response(path)
    assert {:error, {:status, 404, _}} = Website.parse_channel_links(status, body)
  end

  test "website channel videos and video" do
    assert {:ok, %{"url" => "https://web.kick.com/api/v1/channels/668/videos"}} =
             Website.channel_videos_request(668)

    [path] = files("website", "channel-videos-web.json")
    {status, body} = response(path)

    assert {:ok, [%{"thumbnail_url" => "https://example.invalid/asset/1"} | _]} =
             Website.parse_channel_videos(status, body)

    [path] = files("website", "channel-videos.json")
    {status, body} = response(path)

    assert {:ok, [%{"uuid" => "00000000-0000-4000-8000-000000000001"} | _] = videos} =
             Website.parse_channel_videos(status, body)

    assert length(videos) == 3

    [path] = files("website", "channel-videos-missing")
    {status, body} = response(path)
    assert {:error, {:status, 404, _}} = Website.parse_channel_videos(status, body)

    assert {:ok, %{"url" => "https://web.kick.com/api/v1/channels/668/videos/u-1"}} =
             Website.video_request(668, "u-1")

    [path] = files("website", "0022-video-web.json")
    {status, body} = response(path)

    assert {:ok, %{"source" => "https://example.invalid/asset/3"}} =
             Website.parse_video(status, body)

    [path] = files("website", "web-video-missing")
    {status, body} = response(path)
    assert {:error, {:status, 404, _}} = Website.parse_video(status, body)

    [path] = files("website", "0018-video")
    {status, body} = response(path)

    assert {:ok, %{"channel_slug" => "user0001"}} =
             Website.parse_video(status, body)

    [path] = files("website", "0019-video-missing")
    {status, body} = response(path)
    assert {:error, {:status, 404, _}} = Website.parse_video(status, body)
  end

  test "website channel points rewards, balance and redeem" do
    assert {:ok, %{"url" => "https://kick.com/api/v2/channels/abc/rewards"}} = Website.rewards_request("abc")

    [path] = files("website", "rewards.json")
    {status, body} = response(path)

    assert {:ok,
            [
              %{"id" => "01JX00000000000000000000A1", "prompt" => nil},
              %{"prompt" => "str-9"},
              %{"description" => nil}
            ]} =
             Website.parse_rewards(status, body)

    assert {:ok, %{"url" => "https://kick.com/api/v2/channels/abc/points"}} =
             Website.points_request("sess", "abc")

    assert {:ok, 1234} = Website.parse_points(200, ~s({"data":{"points":1234}}))

    assert {:ok, %{"url" => "https://kick.com/api/v2/channels/abc/rewards/01JX/redeem"}} =
             Website.redeem_request("sess", "abc", "01JX", "t1")

    assert {:ok, "private-channelpoints-7"} = Kicksdk.Realtime.points_channel(7)
  end

  test "website recommendations" do
    [path] = files("website", "recommended-sidebar")
    {status, body} = response(path)
    assert {:ok, [%{"live" => true} | _] = live} = Website.parse_sidebar(status, body)
    assert length(live) > 1

    [path] = files("website", "similar-channels")
    {status, body} = response(path)
    assert {:ok, similar} = Website.parse_similar(status, body)
    assert Enum.any?(similar, &(&1["viewers"] == nil and &1["live"]))

    assert {:ok, %{"url" => url}} = Website.similar_request("s", [7, 9], "en", 3)

    assert url ==
             "https://web.kick.com/api/v1/recommendations/channels/similar?lang_code=en&channel_ids=7,9&limit=3"

    [path] = files("website", "featured")
    {status, body} = response(path)
    assert {:ok, [_, _ | _]} = Website.parse_featured(status, body)

    assert {:ok, %{"url" => "https://web.kick.com/api/v1/livestreams/featured?language=en"}} =
             Website.featured_request()

    [path] = files("website", "recommendations-unauthorized")
    {status, body} = response(path)
    assert {:error, {:status, 403, _}} = Website.parse_sidebar(status, body)

    assert {:ok, req} = Website.level_request("sess")
    assert req["url"] == "https://web.kick.com/api/v1/gamification/user/level"
    assert {"authorization", "Bearer sess"} in req["headers"]

    assert {:ok, req} = Website.streak_request("sess")
    assert req["url"] == "https://web.kick.com/api/v1/gamification/streak?window_size=7"
    assert {"authorization", "Bearer sess"} in req["headers"]

    assert {:error, {:invalid, _}} = Website.streak_request("sess", 0)
    assert {:error, {:invalid, _}} = Website.streak_request("sess", 32)

    assert {:ok, level} =
             Website.parse_level(
               200,
               ~s({"data": {"level": 49, "progress_xp": 830, "xp_to_next_level": 170, "badge": {"image_url": "img"}}})
             )

    assert level["level"] == 49
    assert level["progress_xp"] == 830
    assert level["xp_to_next_level"] == 170
    assert level["badge_image"] == "img"

    assert {:error, {:status, 403, _}} = Website.parse_level(403, ~s({"data":{"type":"Forbidden"}}))

    assert {:ok, streak} =
             Website.parse_streak(
               200,
               ~s({"data": {"current_streak": 3, "window": {"cells": [{"streak_number": 1, "status": "claimed"}]}, "recharge": {"balance": 1, "unavailable_reason": null}}})
             )

    assert streak["current_streak"] == 3
    assert streak["recharges"] == 1
    assert streak["can_recharge"] == true
    assert length(streak["cells"]) == 1
  end

  test "website channels give the chatroom and followers" do
    for path <- files("v2") do
      {status, body} = response(path)

      assert {:ok, %{"chatroom_id" => chatroom, "followers_count" => followers}} =
               Website.parse_channel(status, body)

      assert chatroom > 0 and is_integer(followers)
    end
  end

  test "website session endpoints" do
    assert {:ok, req} = Website.followed_request("sess", 2)
    assert req["url"] == "https://kick.com/api/v2/channels/followed?cursor=2"
    assert {"authorization", "Bearer sess"} in req["headers"]

    assert {:ok, user} = Website.user_request("sess")
    assert user["url"] == "https://kick.com/api/v1/user"
    assert {"authorization", "Bearer sess"} in user["headers"]

    assert {:ok, "https://web.kick.com/api/v1/channels/205/thumbnail.jpeg?height=360"} =
             Website.thumbnail_url(205, 360)

    assert {:ok, emotes} = Website.emotes_request("abc")
    assert emotes["url"] == "https://kick.com/emotes/abc"

    assert {:error, {:invalid, _}} = Website.session_request("sess", "GET", "/api/../x")

    assert {:ok, %{"url" => "https://kick.com/api/search?searched_word=a%20b"}} =
             Website.search_request("a b")

    assert {:ok, %{"url" => "https://kick.com/api/v2/channels/abc/chatroom"}} =
             Website.chatroom_settings_request("abc")

    assert {:ok, %{"url" => "https://kick.com/current-viewers?ids%5B%5D=1&ids%5B%5D=2"}} =
             Website.current_viewers_request([1, 2])

    assert {:ok, %{"method" => "POST", "url" => "https://kick.com/api/v2/channels/somechannel/follow"}} =
             Website.follow_request("sess", "somechannel")

    assert {:ok, %{"method" => "DELETE"}} = Website.unfollow_request("sess", "somechannel")
    assert {:error, {:invalid, _}} = Website.follow_request("sess", "..")
  end

  test "a recorded realtime session replays through Session" do
    for path <- files("realtime") do
      records = path |> File.read!() |> String.split("\n", trim: true) |> Enum.map(&JSON.decode!/1)
      sent = for %{"direction" => "out", "frame" => f} <- records, do: f

      channels =
        for f <- sent,
            line <- String.split(f, "\n"),
            %{"subscribe" => %{"channel" => c}} <- [JSON.decode!(line)],
            do: c

      session = Session.new(channels)
      opened = for %{"action" => "send", "text" => t} <- Session.open(session, "[redacted]", 0), do: t

      actions =
        for %{"direction" => "in", "frame" => f, "ms" => ms} <- records,
            action <- Session.receive(session, f, ms),
            do: action

      ours = opened ++ for(%{"action" => "send", "text" => t} <- actions, do: t)
      assert ours == sent
      assert Session.subscribed?(session, hd(channels))

      assert Enum.any?(actions, &match?(%{"action" => "event", "event" => %{"type" => "chat_message"}}, &1))

      assert Enum.any?(
               actions,
               &match?(
                 %{
                   "action" => "subscribe_failed",
                   "code" => 103,
                   "temporary" => false,
                   "channel" => "private-" <> _
                 },
                 &1
               )
             )

      assert Session.closed(session) |> Enum.all?(&(&1["action"] == "unsubscribed"))
      refute Session.connected?(session)
    end
  end
end
