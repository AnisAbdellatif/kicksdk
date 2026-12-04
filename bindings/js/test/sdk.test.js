// The npm package against the shared fixtures, and connectChat against a fake
// Kick: the same recordings the Rust tests replay.

import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import path from 'node:path';

import { sdk, FIXTURES } from './load.js';

const realtimeRecordings = () =>
  readdirSync(path.join(FIXTURES, 'realtime'))
    .filter((f) => f.endsWith('.jsonl'))
    .map((f) => readFileSync(path.join(FIXTURES, 'realtime', f), 'utf8').trim().split('\n').map((l) => JSON.parse(l)));

test('events are typed, unknown ones kept by name', () => {
  const data = JSON.stringify({ chatroom_id: 1, host_username: 'Someone', number_viewers: 16, optional_message: '' });
  assert.deepEqual(sdk.parseEvent('App\\Events\\StreamHostEvent', data), {
    type: 'host',
    host_username: 'Someone',
    viewers: 16,
    message: null
  });
  assert.deepEqual(sdk.parseEvent('NewThing', '{}'), { type: 'unknown', name: 'NewThing' });
});

test('emotes are split out and combined', () => {
  assert.deepEqual(sdk.parseContent('a [emote:1:X][emote:1:X]', true), [
    { type: 'text', text: 'a ' },
    { type: 'emote', id: '1', name: 'X', count: 2 }
  ]);
  assert.deepEqual(sdk.parseContentRich('@a https://x.y', false), [
    { type: 'mention', username: 'a' },
    { type: 'text', text: ' ' },
    { type: 'link', url: 'https://x.y' }
  ]);
  assert.equal(sdk.emoteUrl('37226'), 'https://files.kick.com/emotes/37226/fullsize');
});

test('requests are plain objects for fetch, and endpoints can be overridden', () => {
  const r = sdk.chatConnectionRequest(668, 'c1', { realtime: 'http://localhost:9/rt' });
  assert.equal(r.method, 'POST');
  assert.equal(r.url, 'http://localhost:9/rt/channels/668/chat/connection');
  assert.deepEqual(r.headers.find(([k]) => k === 'origin'), ['origin', 'https://kick.com']);
  const ids = Array.from({ length: 250 }, (_, i) => i + 1);
  const batches = sdk.livestreamsRequests('t', ids, { api: 'http://localhost:9' });
  assert.equal(batches.length, 3, '100 ids a request');
  assert.match(batches[0].url, /^http:\/\/localhost:9\/public\/v1\/users\/livestreams\?user_id=1&/);
});

test('parsers throw with the status', () => {
  assert.throws(() => sdk.parseChannel(404, '{}'), (e) => e.status === 404);
  assert.throws(
    () => sdk.adsParseAdBreak(400, '{"message":"CHANNEL_IS_NOT_LIVE"}'),
    (e) => e.status === 400 && e.excerpt === '{"message":"CHANNEL_IS_NOT_LIVE"}' && e.message.endsWith('CHANNEL_IS_NOT_LIVE"}'),
  );
});

test('a recorded session replays through Session', () => {
  for (const records of realtimeRecordings()) {
    const sent = records.filter((r) => r.direction === 'out').map((r) => r.frame);
    const channels = sent
      .flatMap((f) => f.split('\n'))
      .map((l) => JSON.parse(l))
      .filter((f) => f.subscribe)
      .map((f) => f.subscribe.channel);
    const s = new sdk.Session(channels);
    const ours = s.open('[redacted]', 0).map((a) => a.text);
    let chat = 0;
    for (const r of records.filter((r) => r.direction === 'in')) {
      for (const a of s.receive(r.frame, r.ms)) {
        if (a.action === 'send') ours.push(a.text);
        if (a.action === 'event' && a.event.type === 'chat_message') chat++;
      }
    }
    assert.deepEqual(ours, sent);
    assert.ok(chat > 0);
    assert.ok(s.isSubscribed(channels[0]));
    s.free();
  }
});

test('connectChat: fetches the server and a token, connects, subscribes, delivers', async () => {
  const records = realtimeRecordings()[0];
  const http = records.filter((r) => r.direction === 'http').map((r) => r.frame);
  const incoming = records.filter((r) => r.direction === 'in').map((r) => r.frame);
  const asked = [];
  const fakeFetch = async (url, init) => {
    asked.push([init.method, url]);
    const answer = url.endsWith('/auth/connection') ? http[1] : http[0];
    return { status: answer.status, text: async () => answer.body };
  };
  let socket;
  class FakeSocket {
    constructor(url) {
      this.url = url;
      this.readyState = 0;
      this.sent = [];
      socket = this;
      setTimeout(() => {
        this.readyState = 1;
        this.onopen();
      });
    }
    send(text) {
      this.sent.push(text);
      // Kick answers each frame the recorder sent with the frames that came next.
      const reply = this.sent.length === 1 ? incoming.slice(0, 1) : this.sent.length === 2 ? incoming.slice(1) : [];
      for (const f of reply) setTimeout(() => this.onmessage({ data: f }));
    }
    close() {
      this.readyState = 3;
      if (this.onclose) this.onclose({});
    }
  }

  const events = [];
  const states = [];
  const chat = sdk.connectChat({
    chatroomId: 900000002,
    channelId: 900000001,
    channels: JSON.parse(
      `[${records
        .filter((r) => r.direction === 'out')[1]
        .frame.split('\n')
        .map((l) => JSON.stringify(JSON.parse(l).subscribe.channel))
        .join(',')}]`
    ),
    fetch: fakeFetch,
    createSocket: (url) => new FakeSocket(url),
    onEvent: (e) => events.push(e),
    onState: (s) => states.push(s)
  });
  await new Promise((r) => setTimeout(r, 50));
  chat.close();

  assert.deepEqual(asked.map(([m, u]) => [m, u.replace(/channels\/\d+/, 'channels/N')]), [
    ['POST', 'https://web.kick.com/api/v1/realtime/channels/N/chat/connection'],
    ['POST', 'https://web.kick.com/api/v1/realtime/auth/connection']
  ]);
  assert.match(socket.url, /^wss:\/\/realtime\..*\/connection\/websocket$/);
  assert.ok(states.at(-1).subscribed.includes('chatrooms.900000002.v2'));
  assert.ok(events.some((e) => e.event.type === 'chat_message' && e.channel === 'chatrooms.900000002.v2'));
});

test('parseContent takes combine as a boolean, never coerced', () => {
  assert.throws(() => sdk.parseContent('a', 'false'), TypeError);
  assert.throws(() => sdk.parseContent('a', 1), TypeError);
  assert.ok(Array.isArray(sdk.parseContent('a', false)));
});

test('website channel socials and links', () => {
  const answer = (part) => {
    const dir = path.join(FIXTURES, 'website');
    const name = readdirSync(dir).find((f) => f.includes(part));
    return JSON.parse(readFileSync(path.join(dir, name), 'utf8')).response;
  };
  const ch = answer('0011-channel');
  const c = sdk.parseChannel(ch.status, ch.body);
  assert.ok(c.instagram && c.tiktok);
  assert.equal(c.twitter, null);
  assert.equal(sdk.channelLinksRequest('abc').url, 'https://kick.com/api/v2/channels/abc/links');
  const l = answer('channel-links.json');
  const links = sdk.parseChannelLinks(l.status, l.body);
  assert.deepEqual(links.map((x) => x.order), [0, 1, 2]);
  assert.equal(links[0].title, null);
  assert.equal(links[2].link, null);
  const m = answer('links-missing');
  assert.throws(() => sdk.parseChannelLinks(m.status, m.body), (e) => e.status === 404);
});

test('website channel videos and video', () => {
  const answer = (part) => {
    const dir = path.join(FIXTURES, 'website');
    const name = readdirSync(dir).find((f) => f.includes(part));
    return JSON.parse(readFileSync(path.join(dir, name), 'utf8')).response;
  };
  assert.equal(sdk.channelVideosRequest(668).url, 'https://web.kick.com/api/v1/channels/668/videos');
  const wv = answer('channel-videos-web.json');
  const webVideos = sdk.parseChannelVideos(wv.status, wv.body);
  assert.equal(webVideos.length, 2);
  assert.equal(webVideos[0].uuid, '00000000-0000-4000-8000-000000000001');
  assert.equal(webVideos[0].thumbnail_url, 'https://example.invalid/asset/1');
  const v = answer('channel-videos.json');
  const videos = sdk.parseChannelVideos(v.status, v.body);
  assert.equal(videos.length, 3);
  assert.equal(videos[0].uuid, '00000000-0000-4000-8000-000000000001');
  const vm = answer('channel-videos-missing');
  assert.throws(() => sdk.parseChannelVideos(vm.status, vm.body), (e) => e.status === 404);

  assert.equal(sdk.videoRequest(668, 'u-1').url, 'https://web.kick.com/api/v1/channels/668/videos/u-1');
  const wone = answer('0022-video-web.json');
  const webVideo = sdk.parseVideo(wone.status, wone.body);
  assert.equal(webVideo.source, 'https://example.invalid/asset/3');
  const wmissing = answer('web-video-missing');
  assert.throws(() => sdk.parseVideo(wmissing.status, wmissing.body), (e) => e.status === 404);
  const one = answer('0018-video');
  const video = sdk.parseVideo(one.status, one.body);
  assert.equal(video.channel_slug, 'user0001');
  const missing = answer('0019-video-missing');
  assert.throws(() => sdk.parseVideo(missing.status, missing.body), (e) => e.status === 404);
});

test('website channel points rewards, balance and redeem', () => {
  const answer = (part) => {
    const dir = path.join(FIXTURES, 'website');
    const name = readdirSync(dir).find((f) => f.includes(part));
    return JSON.parse(readFileSync(path.join(dir, name), 'utf8')).response;
  };
  assert.equal(sdk.rewardsRequest('abc').url, 'https://kick.com/api/v2/channels/abc/rewards');
  const rew = answer('rewards.json');
  const rewards = sdk.parseRewards(rew.status, rew.body);
  assert.equal(rewards.length, 3);
  assert.equal(rewards[0].id, '01JX00000000000000000000A1');
  assert.equal(rewards[0].cost, 40000);
  assert.equal(rewards[0].prompt, null);
  assert.equal(rewards[1].prompt, 'str-9');
  assert.equal(rewards[2].description, null);
  assert.equal(sdk.pointsRequest('sess', 'abc').url, 'https://kick.com/api/v2/channels/abc/points');
  assert.equal(sdk.parsePoints(200, JSON.stringify({ data: { points: 1234 } })), 1234);
  assert.equal(
    sdk.redeemRequest('sess', 'abc', '01JX', 't1').url,
    'https://kick.com/api/v2/channels/abc/rewards/01JX/redeem',
  );
  assert.equal(sdk.pointsChannel(7), 'private-channelpoints-7');
});

test('website recommendations', () => {
  const dir = path.join(FIXTURES, 'website');
  const answer = (part) =>
    JSON.parse(readFileSync(path.join(dir, readdirSync(dir).find((f) => f.includes(part))), 'utf8')).response;
  const s = answer('recommended-sidebar');
  const live = sdk.parseSidebar(s.status, s.body);
  assert.ok(live.length > 1 && live[0].live === true);
  const m = answer('similar-channels');
  assert.ok(sdk.parseSimilar(m.status, m.body).some((c) => c.viewers === null && c.live));
  assert.equal(
    sdk.similarRequest('s', 'en', [7, 9], 3).url,
    'https://web.kick.com/api/v1/recommendations/channels/similar?lang_code=en&channel_ids=7,9&limit=3',
  );
  assert.equal(
    sdk.sidebarRequest('s', 'en').url,
    'https://web.kick.com/api/v1/recommendations/livestreams/sidebar?lang_code=en',
  );
  const f = answer('featured');
  assert.ok(sdk.parseFeatured(f.status, f.body).length > 1);
  assert.equal(sdk.featuredRequest('en').url, 'https://web.kick.com/api/v1/livestreams/featured?language=en');
  const u = answer('recommendations-unauthorized');
  assert.throws(() => sdk.parseSidebar(u.status, u.body), (e) => e.status === 403);
});

test('website followedRequest and sessionRequest', () => {
  const r = sdk.followedRequest('sess', 2);
  assert.equal(r.url, 'https://kick.com/api/v2/channels/followed?cursor=2');
  assert.deepEqual(r.headers.find(([k]) => k.toLowerCase() === 'authorization'), ['authorization', 'Bearer sess']);

  const u = sdk.userRequest('sess');
  assert.equal(u.url, 'https://kick.com/api/v1/user');
  assert.deepEqual(u.headers.find(([k]) => k.toLowerCase() === 'authorization'), ['authorization', 'Bearer sess']);

  assert.equal(sdk.thumbnailUrl(205, 360), 'https://web.kick.com/api/v1/channels/205/thumbnail.jpeg?height=360');
  assert.equal(sdk.emotesRequest('abc').url, 'https://kick.com/emotes/abc');
  assert.throws(() => sdk.sessionRequest('sess', 'GET', '/api/../x'));
});

test('website gamification level and streak', () => {
  assert.equal(
    sdk.levelRequest('sess').url,
    'https://web.kick.com/api/v1/gamification/user/level',
  );
  assert.equal(
    sdk.streakRequest('sess', 7).url,
    'https://web.kick.com/api/v1/gamification/streak?window_size=7',
  );
  assert.throws(() => sdk.streakRequest('sess', 0));
  assert.throws(() => sdk.streakRequest('sess', 32));

  const level = sdk.parseLevel(
    200,
    JSON.stringify({
      data: {
        level: 49,
        progress_xp: 830,
        xp_to_next_level: 170,
        badge: { image_url: 'img' },
      },
    }),
  );
  assert.equal(level.level, 49);
  assert.equal(level.progress_xp, 830);
  assert.equal(level.xp_to_next_level, 170);
  assert.equal(level.badge_image, 'img');

  assert.throws(
    () => sdk.parseLevel(403, '{"data":{"type":"Forbidden"}}'),
    (e) => e.status === 403,
  );

  const streak = sdk.parseStreak(
    200,
    JSON.stringify({
      data: {
        current_streak: 3,
        window: { cells: [{ streak_number: 1, status: 'claimed' }] },
        recharge: { balance: 1, unavailable_reason: null },
      },
    }),
  );
  assert.equal(streak.current_streak, 3);
  assert.equal(streak.recharges, 1);
  assert.equal(streak.can_recharge, true);
  assert.equal(streak.cells.length, 1);
});

test('dispatchCall and DispatchSession match kicksdk-ffi envelopes', () => {
  assert.equal(sdk.dispatchAbiVersion(), 1);
  const ok = JSON.parse(sdk.dispatchCall('content.emote_url', JSON.stringify({ id: '7' })));
  assert.equal(ok.ok, 'https://files.kick.com/emotes/7/fullsize');
  const err = JSON.parse(sdk.dispatchCall('website.parse_channel', JSON.stringify({ status: 404, body: '{}' })));
  assert.equal(err.error.kind, 'status');
  assert.equal(err.error.status, 404);
  const bad = JSON.parse(sdk.dispatchCall('content.emote_url', 'not json'));
  assert.equal(bad.error.kind, 'call');

  const s = new sdk.DispatchSession(JSON.stringify(['chatrooms.1.v2']));
  const open = JSON.parse(s.call('open', JSON.stringify({ token: 't', now: 0 })));
  assert.equal(open.ok[0].action, 'send');
  s.free();
});
