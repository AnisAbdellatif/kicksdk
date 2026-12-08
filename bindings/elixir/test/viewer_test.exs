defmodule Kicksdk.ViewerTest do
  use ExUnit.Case, async: true

  alias Kicksdk.Viewer

  @uuid "00000000-0000-4000-8000-000000000001"

  test "a session sends what Kick expects, in order" do
    assert {:ok, %{"state" => s, "actions" => [first, second]}} =
             Viewer.open(900_000_001, 900_000_002, @uuid, 0)

    assert %{"data" => %{"message" => %{"vod_id" => @uuid}}} = JSON.decode!(first["text"])
    assert %{"type" => "channel_handshake"} = JSON.decode!(second["text"])

    assert {:ok, %{"state" => s, "actions" => [%{"text" => hs}]}} = Viewer.tick(s, 15_001)
    assert %{"type" => "channel_handshake"} = JSON.decode!(hs)

    assert {:ok, %{"actions" => [%{"text" => ping} | _]}} = Viewer.tick(s, 30_002)
    assert %{"type" => "ping"} = JSON.decode!(ping)
  end
end
