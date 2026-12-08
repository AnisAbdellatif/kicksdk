// The Dart package against the repository's shared fixtures.
import 'dart:convert';
import 'dart:io';

import 'package:kicksdk/kicksdk.dart';
import 'package:test/test.dart';

final fixtures = Directory.current.uri.resolve('../../fixtures/');

List<File> files(String dir, [String part = '']) => Directory.fromUri(
  fixtures.resolve('$dir/'),
).listSync().whereType<File>().where((f) => f.path.contains(part)).toList()..sort((a, b) => a.path.compareTo(b.path));

(int, String) response(File f) {
  final r = (jsonDecode(f.readAsStringSync()) as Map)['response'] as Map;
  return (r['status'] as int, r['body'] as String);
}

void main() {
  test('init is a no-op on native platforms', () async {
    await init();
  });

  test('events are typed; unknown ones kept by name', () {
    final host = Events.parse(r'App\Events\StreamHostEvent', '{"host_username":"A","number_viewers":3}');
    expect(host, containsPair('type', 'host'));
    expect(host['viewers'], 3);
    expect(Events.parse('New', '{}'), {'type': 'unknown', 'name': 'New'});
    expect(Content.parse('[emote:1:X] [emote:1:X]', combine: true).single['count'], 2);
    expect(Content.parseRich('@a https://x.y'), [
      {'type': 'mention', 'username': 'a'},
      {'type': 'text', 'text': ' '},
      {'type': 'link', 'url': 'https://x.y'},
    ]);
  });

  test('requests carry the origin; endpoints can be overridden', () {
    final r = Realtime.chatConnectionRequest(668, 'c1', endpoints: {'realtime': 'http://x/rt'});
    expect(r.method, 'POST');
    expect(r.url.toString(), 'http://x/rt/channels/668/chat/connection');
    expect(r.headers, contains(('origin', 'https://kick.com')));
    final batches = PublicApi.livestreamsRequests(
      't',
      List.generate(250, (i) => i + 1),
      endpoints: {'api': 'http://x'},
    );
    expect(batches, hasLength(3));
    expect(batches[0].url.toString(), startsWith('http://x/public/v1/users/livestreams?user_id=1&'));
    expect(
      PublicApi.livestreamsPageRequest(
        't',
        categoryIds: [5],
        languageCodes: ['en'],
        limit: 10,
        cursor: 'c',
      ).url.toString(),
      'https://api.kick.com/public/v2/livestreams?category_id=5&language_code=en&limit=10&cursor=c',
    );
  });

  test('errors carry the kind and Kick\'s status', () {
    expect(
      () => Website.parseChannel(404, '{}'),
      throwsA(isA<KickException>().having((e) => e.status, 'status', 404).having((e) => e.kind, 'kind', 'status')),
    );
  });

  test('website followedRequest and sessionRequest', () {
    final r = Website.followedRequest('sess', cursor: 2);
    expect(r.url.toString(), 'https://kick.com/api/v2/channels/followed?cursor=2');
    expect(r.headers, contains(('authorization', 'Bearer sess')));

    final u = Website.userRequest('sess');
    expect(u.url.toString(), 'https://kick.com/api/v1/user');
    expect(u.headers, contains(('authorization', 'Bearer sess')));

    final ladder = Website.parseHlsMaster(
      'https://e.invalid/a/m.m3u8?t=1',
      '#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=900,RESOLUTION=1280x720,CODECS="avc1.4D401F,mp4a.40.2",VIDEO="720p60",FRAME-RATE=60.000\nv.m3u8\n',
    );
    expect(ladder.single, containsPair('id', '720p60'));
    expect(ladder.single, containsPair('url', 'https://e.invalid/a/v.m3u8'));
    expect(
      Website.rewriteHlsPrefetch('https://e.invalid/a/m.m3u8', '#EXT-X-PREFETCH:s.ts\n'),
      contains('https://e.invalid/a/s.ts'),
    );
    expect(
      Website.thumbnailUrl(205, height: 360),
      'https://web.kick.com/api/v1/channels/205/thumbnail.jpeg?height=360',
    );
    expect(Website.emotesRequest('abc').url.toString(), 'https://kick.com/emotes/abc');
    expect(() => Website.sessionRequest('sess', 'GET', '/api/../x'), throwsA(isA<KickException>()));
    expect(Website.searchRequest('a b').url.toString(), 'https://kick.com/api/search?searched_word=a%20b');
    expect(Website.chatroomSettingsRequest('abc').url.toString(), 'https://kick.com/api/v2/channels/abc/chatroom');
    final f = Website.followRequest('sess', 'somechannel');
    expect(f.method, 'POST');
    expect(f.url.toString(), 'https://kick.com/api/v2/channels/somechannel/follow');
    expect(Website.unfollowRequest('sess', 'somechannel').method, 'DELETE');
    expect(() => Website.followRequest('sess', '..'), throwsA(isA<KickException>()));

    final cReq = Website.challengesRequest('sess');
    expect(cReq.url.toString(), 'https://web.kick.com/api/v1/gamification/challenges');
    expect(cReq.method, 'GET');
    expect(cReq.headers, contains(('authorization', 'Bearer sess')));
    expect(cReq.headers, contains(('x-app-platform', 'web')));

    final clReq = Website.claimChallengeRequest('sess', 'ch_1');
    expect(clReq.url.toString(), 'https://web.kick.com/api/v1/gamification/challenges/ch_1/claim');
    expect(clReq.method, 'POST');
    expect(clReq.body, isNull);

    final ulReq = Website.levelRequest('sess');
    expect(ulReq.url.toString(), 'https://web.kick.com/api/v1/gamification/user/level');
    expect(ulReq.method, 'GET');

    final challenges = Website.parseChallenges(200, '{"data":[{"id":"1","status":"in_progress"}]}');
    expect(challenges.first['id'], '1');
    expect(challenges.first['status'], 'in_progress');

    final claim = Website.parseChallengeClaim(200, '{"data":{"reveal_type":"instant","winner":{"id":"c1"}}}');
    expect(claim['reveal_type'], 'instant');
    expect(claim['winner']['id'], 'c1');

    final level = Website.parseLevel(200, '{"data":{"level":5,"progress_xp":10,"xp_to_next_level":20}}');
    expect(level['level'], 5);
  });

  test('website channel socials and links parse', () {
    final (cs, cb) = response(files('website', '0011-channel').single);
    final c = Website.parseChannel(cs, cb);
    expect(c['instagram'], isA<String>());
    expect(c['twitter'], isNull);
    expect(c['facebook'], isNull);
    expect(Website.channelLinksRequest('abc').url.toString(), 'https://kick.com/api/v2/channels/abc/links');
    final (ls, lb) = response(files('website', 'channel-links.json').single);
    final links = Website.parseChannelLinks(ls, lb);
    expect(links.map((l) => l['order']), [0, 1, 2]);
    expect(links[0]['title'], isNull);
    expect(links[2]['link'], isNull);
    expect(links[2]['image_url'], isNull);
    final (ms, mb) = response(files('website', 'links-missing').single);
    expect(() => Website.parseChannelLinks(ms, mb), throwsA(isA<KickException>()));
  });

  test('website channel videos and video parse', () {
    expect(Website.channelVideosRequest(668).url.toString(), 'https://web.kick.com/api/v1/channels/668/videos');
    final (wvs, wvb) = response(files('website', 'channel-videos-web.json').single);
    final webVideos = Website.parseChannelVideos(wvs, wvb);
    expect(webVideos.length, 2);
    expect(webVideos.first['uuid'], '00000000-0000-4000-8000-000000000001');
    expect(webVideos.first['thumbnail_url'], 'https://example.invalid/asset/1');

    final (vs, vb) = response(files('website', 'channel-videos.json').single);
    final videos = Website.parseChannelVideos(vs, vb);
    expect(videos.length, 3);
    expect(videos.first['uuid'], '00000000-0000-4000-8000-000000000001');
    final (ms, mb) = response(files('website', 'channel-videos-missing').single);
    expect(() => Website.parseChannelVideos(ms, mb), throwsA(isA<KickException>()));

    expect(Website.videoRequest(668, 'u-1').url.toString(), 'https://web.kick.com/api/v1/channels/668/videos/u-1');
    final (wOneS, wOneB) = response(files('website', '0022-video-web.json').single);
    final webVideo = Website.parseVideo(wOneS, wOneB);
    expect(webVideo['source'], 'https://example.invalid/asset/3');
    final (wvms, wvmb) = response(files('website', 'web-video-missing').single);
    expect(() => Website.parseVideo(wvms, wvmb), throwsA(isA<KickException>()));

    final (oneS, oneB) = response(files('website', '0018-video').single);
    final video = Website.parseVideo(oneS, oneB);
    expect(video['channel_slug'], 'user0001');
    final (vms, vmb) = response(files('website', '0019-video-missing').single);
    expect(() => Website.parseVideo(vms, vmb), throwsA(isA<KickException>()));
  });

  test('website channel points rewards, balance and redeem', () {
    expect(Website.rewardsRequest('abc').url.toString(), 'https://kick.com/api/v2/channels/abc/rewards');
    final (rs, rb) = response(files('website', 'rewards.json').single);
    final rewards = Website.parseRewards(rs, rb);
    expect(rewards.length, 3);
    expect(rewards[0]['id'], '01JX00000000000000000000A1');
    expect(rewards[0]['prompt'], isNull);
    expect(rewards[1]['prompt'], 'str-9');
    expect(rewards[2]['description'], isNull);

    final pointsReq = Website.pointsRequest('sess', 'abc');
    expect(pointsReq.url.toString(), 'https://kick.com/api/v2/channels/abc/points');
    expect(pointsReq.headers, contains(('authorization', 'Bearer sess')));
    expect(pointsReq.headers, contains(('x-app-platform', 'web')));
    expect(Website.parsePoints(200, '{"data":{"points":1234}}'), 1234);

    final red1 = Website.redeemRequest('sess', 'abc', '01JX', 't1');
    expect(red1.url.toString(), 'https://kick.com/api/v2/channels/abc/rewards/01JX/redeem');
    expect(red1.headers, contains(('authorization', 'Bearer sess')));
    final red1Body = jsonDecode(red1.body!) as Map<String, dynamic>;
    expect(red1Body['transaction_id'], 't1');
    expect(red1Body.containsKey('message'), isFalse);

    final red2 = Website.redeemRequest('sess', 'abc', '01JX', 't1', message: 'hello');
    final red2Body = jsonDecode(red2.body!) as Map<String, dynamic>;
    expect(red2Body['message'], 'hello');

    expect(Realtime.pointsChannel(7), 'private-channelpoints-7');
  });

  test('website recommendations parse', () {
    final (ss, sb) = response(files('website', 'recommended-sidebar').single);
    final live = Website.parseSidebar(ss, sb);
    expect(live.length, greaterThan(1));
    expect(live.first, containsPair('live', true));
    final (ms, mb) = response(files('website', 'similar-channels').single);
    final similar = Website.parseSimilar(ms, mb);
    expect(similar.any((c) => c['viewers'] == null && c['live'] == true), isTrue);
    expect(
      Website.similarRequest('s', [7, 9], limit: 3).url.toString(),
      'https://web.kick.com/api/v1/recommendations/channels/similar?lang_code=en&channel_ids=7,9&limit=3',
    );
    expect(
      Website.sidebarRequest('s').url.toString(),
      'https://web.kick.com/api/v1/recommendations/livestreams/sidebar?lang_code=en',
    );
    final (fs, fb) = response(files('website', 'featured').single);
    expect(Website.parseFeatured(fs, fb).length, greaterThan(1));
    expect(Website.featuredRequest().url.toString(), 'https://web.kick.com/api/v1/livestreams/featured?language=en');
    final (us, ub) = response(files('website', 'recommendations-unauthorized').single);
    expect(() => Website.parseSidebar(us, ub), throwsA(isA<KickException>()));
  });

  test('website gamification level and streak', () {
    final lr = Website.levelRequest('sess');
    expect(lr.url.toString(), 'https://web.kick.com/api/v1/gamification/user/level');
    expect(lr.headers, contains(('authorization', 'Bearer sess')));

    final sr = Website.streakRequest('sess', windowSize: 7);
    expect(sr.url.toString(), 'https://web.kick.com/api/v1/gamification/streak?window_size=7');
    expect(sr.headers, contains(('authorization', 'Bearer sess')));

    expect(() => Website.streakRequest('sess', windowSize: 0), throwsA(isA<KickException>()));
    expect(() => Website.streakRequest('sess', windowSize: 32), throwsA(isA<KickException>()));

    final level = Website.parseLevel(
      200,
      '{"data": {"level": 49, "progress_xp": 830, "xp_to_next_level": 170, "badge": {"image_url": "img"}}}',
    );
    expect(level['level'], 49);
    expect(level['progress_xp'], 830);
    expect(level['xp_to_next_level'], 170);
    expect(level['badge_image'], 'img');

    expect(
      () => Website.parseLevel(403, '{"data":{"type":"Forbidden"}}'),
      throwsA(isA<KickException>().having((e) => e.status, 'status', 403)),
    );

    final streak = Website.parseStreak(
      200,
      '{"data": {"current_streak": 3, "window": {"cells": [{"streak_number": 1, "status": "claimed"}]}, "recharge": {"balance": 1, "unavailable_reason": null}}}',
    );
    expect(streak['current_streak'], 3);
    expect(streak['recharges'], 1);
    expect(streak['can_recharge'], isTrue);
    expect((streak['cells'] as List).length, 1);
  });

  test('website search parses', () {
    for (final f in files('website', 'search')) {
      final (s, b) = response(f);
      expect(Website.parseSearch(s, b).first['username'], isNotNull);
    }
  });

  test('website chatroom settings parse', () {
    for (final f in files('website', 'chatroom')) {
      final (s, b) = response(f);
      expect(Website.parseChatroomSettings(s, b)['chatroom_id'], isNotNull);
    }
  });

  test('website current viewers', () {
    expect(
      Website.currentViewersRequest([1, 2]).url.toString(),
      'https://kick.com/current-viewers?ids%5B%5D=1&ids%5B%5D=2',
    );
    expect(() => Website.currentViewersRequest([]), throwsA(isA<KickException>()));
    for (final f in files('website', 'current-viewers')) {
      final (s, b) = response(f);
      expect(Website.parseCurrentViewers(s, b).first['viewers'], isPositive);
    }
  });

  test('website channels and livestreams parse', () {
    for (final f in files('v2')) {
      final (s, b) = response(f);
      expect(Website.parseChannel(s, b)['chatroom_id'], greaterThan(0));
      expect(Website.parseChannel(s, b), containsPair('verified', isA<bool>()));
    }
    for (final f in files('public_api', 'livestreams-poll')) {
      final (s, b) = response(f);
      for (final l in PublicApi.parseLivestreams(s, b)) {
        expect(l['started_at'], endsWith('Z'));
      }
    }
    final (s, b) = response(File.fromUri(fixtures.resolve('docs/public_api/v2-livestreams.json')));
    final page = PublicApi.parseLivestreamsPage(s, b);
    expect((page['data'] as List).single['slug'], 'streamer-123');
    expect(page['next_cursor'], isNotNull);
  });

  test('webhook signatures verify', () {
    final dir = fixtures.resolve('signing/');
    final pem = File.fromUri(dir.resolve('test-public-key.pem')).readAsStringSync();
    final body = File.fromUri(dir.resolve('body.json')).readAsStringSync();
    final headers = [
      ('kick-event-message-id', '01M38M9K3YRKV8E6Q68C18ZWG4'),
      ('kick-event-message-timestamp', '2026-09-24T02:35:42Z'),
      ('kick-event-signature', File.fromUri(dir.resolve('signature.b64')).readAsStringSync().trim()),
      ('kick-event-type', 'channel.followed'),
      ('kick-event-version', '1'),
    ];
    final sent = DateTime.utc(2026, 9, 24, 2, 35, 42);
    final now = sent.add(const Duration(seconds: 100));
    expect(Webhooks.verify(pem, headers, body, now: now)['event']['type'], 'followed');
    expect(Webhooks.verify(pem, headers, utf8.encode(body), now: now)['event']['type'], 'followed');
    expect(Webhooks.verify(pem, headers, body, skipFreshness: true)['event']['type'], 'followed');
    final refused = throwsA(isA<KickException>().having((e) => e.kind, 'kind', 'webhook'));
    expect(() => Webhooks.verify(pem, headers, '$body ', now: now), refused);
    expect(() => Webhooks.verify(pem, headers, utf8.encode('$body '), now: now), refused);
    // Stale: an hour later, or past a tighter tolerance; and the default
    // `now` is this machine's clock, long after the fixture was signed.
    expect(() => Webhooks.verify(pem, headers, body, now: sent.add(const Duration(hours: 1))), refused);
    expect(() => Webhooks.verify(pem, headers, body, now: now, tolerance: const Duration(seconds: 10)), refused);
    expect(() => Webhooks.verify(pem, headers, body), refused);
    expect(() => Webhooks.verify(pem, headers, 42, now: now), throwsArgumentError);
    expect(Webhooks.parse('channel.followed', utf8.encode(body))['type'], 'followed');
    expect(
      () => Webhooks.parse('kicks.gifted', body),
      throwsA(isA<KickException>().having((e) => e.kind, 'kind', 'shape')),
    );
  });

  test('a recorded realtime session replays', () {
    for (final f in files('realtime', '.jsonl')) {
      final records = [for (final l in f.readAsLinesSync()) jsonDecode(l) as Map<String, dynamic>];
      final sent = [
        for (final r in records)
          if (r['direction'] == 'out') r['frame'] as String,
      ];
      final channels = [
        for (final frame in sent)
          for (final line in frame.split('\n'))
            if ((jsonDecode(line) as Map)['subscribe'] case {'channel': final String c}) c,
      ];
      final s = Session(channels);
      final ours = [for (final a in s.open('[redacted]', 0)) a['text'] as String];
      var chat = 0;
      for (final r in records.where((r) => r['direction'] == 'in')) {
        for (final a in s.receive(r['frame'] as String, r['ms'] as int)) {
          if (a['action'] == 'send') ours.add(a['text'] as String);
          if (a['action'] == 'event' && a['event']['type'] == 'chat_message') chat++;
        }
      }
      expect(ours, sent);
      expect(chat, greaterThan(0));
      expect(s.isSubscribed(channels.first), isTrue);
      s.dispose();
    }
  });

  test('backoff doubles to the cap', () {
    final b = Backoff();
    expect([for (var i = 0; i < 7; i++) b.next().inSeconds], [1, 2, 4, 8, 16, 30, 30]);
    b.reset();
    expect(b.next(), const Duration(seconds: 1));
    final zero = Backoff(initial: Duration.zero, max: Duration.zero);
    expect([zero.next(), zero.next()], [const Duration(milliseconds: 1), const Duration(milliseconds: 1)]);
    expect(Backoff(initial: const Duration(seconds: 5), max: const Duration(seconds: 1)).max.inSeconds, 5);
  });

  test('jittered backoff spreads each delay over its second half', () {
    final b = Backoff();
    expect(b.nextDelayJittered(0).inMilliseconds, 500);
    expect(b.nextDelayJittered(0.5).inMilliseconds, 1500);
    expect(b.nextDelayJittered(0.999999).inMilliseconds, 3999);
    expect(b.nextDelayJittered(double.nan).inMilliseconds, 4000);
    expect(b.nextDelayJittered(7).inMilliseconds, 16000);
    expect(b.nextDelayJittered(-1).inMilliseconds, 15000);
    expect(Backoff(initial: const Duration(milliseconds: 1)).nextDelayJittered(0).inMilliseconds, 1);
  });

  test('terminal backoff: 5, 10, 20, 30 minutes, then 30; reset starts over', () {
    // The CHANGELOG's vectors for every binding.
    final b = Backoff();
    expect(
      [for (var i = 0; i < 5; i++) b.nextDelayFor(300000, 0.0).inMilliseconds],
      [300000, 600000, 1200000, 1800000, 1800000],
    );
    b.reset();
    expect(b.nextDelayFor(300000, 0.0).inMilliseconds, 300000);
    expect(Backoff().nextDelayFor(300000, 0.5).inMilliseconds, 337500);
    expect(Backoff().nextDelayFor(0, 0.0).inMilliseconds, 500);
  });

  test('terminal backoff leaves the ordinary stage alone, and saturates', () {
    final b = Backoff();
    expect(b.nextDelayFor(0, 0).inMilliseconds, 500);
    expect(b.nextDelayFor(300000, 1).inMilliseconds, 375000);
    expect(b.nextDelayFor(300000, double.nan).inMilliseconds, 600000);
    expect(b.nextDelayFor(300000, -3).inMilliseconds, 1200000);
    // The ordinary stage went on from where it was: 2 s, halved at 0.
    expect(b.nextDelayFor(0, 0).inMilliseconds, 1000);
    expect(b.nextDelayFor(1, 0.99).inMilliseconds, 6);
    final huge = Backoff().nextDelayFor(0x7fffffffffffffff, 1);
    expect(huge.inMilliseconds, 0x7fffffffffffffff ~/ 1000);
    expect(() => Backoff().nextDelayFor(-1, 0), throwsRangeError);
  });

  test('close codes: terminal ones wait 5 minutes, others the ordinary backoff', () {
    expect(Realtime.retryAfterMs(1006), 0);
    expect(Realtime.retryAfterMs(3000), 0);
    expect(Realtime.retryAfterMs(3501), 300000);
    expect(Realtime.retryAfterMs(4499), 0);
    expect(Realtime.retryAfterMs(4500), 300000);
    expect(() => Realtime.retryAfterMs(70000), throwsA(isA<KickException>().having((e) => e.kind, 'kind', 'call')));
  });

  test('arguments JSON cannot hold are refused before the call', () {
    expect(() => Events.parse('x', Object()), throwsA(isA<JsonUnsupportedObjectError>()));
    expect(() => Website.historyRequest(-1), throwsA(isA<KickException>().having((e) => e.kind, 'kind', 'call')));
  });

  test('a viewer session sends what Kick expects, in order', () {
    const uuid = '00000000-0000-4000-8000-000000000001';
    var out = Viewer.open(900000001, 900000002, uuid, 0);
    final sent = (out['actions'] as List).cast<Map>().map((a) => jsonDecode(a['text'] as String) as Map).toList();
    expect(((sent[0]['data'] as Map)['message'] as Map)['vod_id'], uuid);
    expect(sent[1]['type'], 'channel_handshake');
    out = Viewer.tick(out['state'] as Map<String, Object?>, 15001);
    expect(jsonDecode(((out['actions'] as List).single as Map)['text'] as String)['type'], 'channel_handshake');
    out = Viewer.tick(out['state'] as Map<String, Object?>, 30002);
    // The ping is due first, then the handshake that came due a moment before.
    expect(jsonDecode(((out['actions'] as List).first as Map)['text'] as String)['type'], 'ping');
  });
}
