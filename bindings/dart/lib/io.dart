/// [connectChat]: Kick's chat feed over `dart:io`'s HttpClient and WebSocket.
/// [connectViewer]: the viewer presence socket, the same way.
library;

import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:math';

import 'kicksdk.dart';

export 'kicksdk.dart';

/// A live connection to one channel's chat, from [connectChat].
class ChatConnection {
  final void Function() _close;

  /// Completes once [close] has been called. Nothing else ends a connection:
  /// a terminal close from Kick (a refused token, a limit, a ban) is waited
  /// out and followed by a reconnect as a new client (docs/KICK.md §6.1).
  final Future<void> done;

  ChatConnection._(this._close, this.done);

  /// Disconnects for good. Nothing is called back after this, not even
  /// `onDrop`. Safe to call more than once, and from inside a callback.
  void close() => _close();
}

/// A connection lost or not made, for `onDropInfo` in [connectChat]. A
/// reconnect follows after [retryIn], unless the connection is closed first.
final class ChatDrop {
  /// What `onDrop` gets.
  final String reason;

  /// The close code: Kick's disconnect code, or its error code for a refused
  /// connect or refresh (0 when the session gave up on a silent socket), or
  /// the code the WebSocket closed with. Null for a failure without one: a
  /// request or the handshake failing, a network error.
  final int? code;

  /// Whether Kick would refuse the same client again right away (a refused
  /// token, a connection limit, a ban: Centrifugo's 3500-3999 and
  /// 4500-4999). The reconnect then waits 5 minutes or more, longer for
  /// each terminal close in a row, and comes back as a new client.
  final bool terminal;

  /// How long until the next attempt.
  final Duration retryIn;

  const ChatDrop(this.reason, {this.code, this.terminal = false, required this.retryIn});

  @override
  String toString() =>
      '$reason (${terminal ? 'terminal, ' : ''}retrying in ${(retryIn.inMilliseconds / 1000).toStringAsFixed(1)} s)';
}

String _uuid() {
  final r = Random.secure();
  final b = List<int>.generate(16, (_) => r.nextInt(256));
  b[6] = (b[6] & 0x0f) | 0x40;
  b[8] = (b[8] & 0x3f) | 0x80;
  final h = b.map((x) => x.toRadixString(16).padLeft(2, '0')).join();
  return '${h.substring(0, 8)}-${h.substring(8, 12)}-${h.substring(12, 16)}-${h.substring(16, 20)}-${h.substring(20)}';
}

/// Sends `r` and reads the whole answer within `timeout`, start to end (the
/// client's connection timeout only covers the TCP connect).
Future<(int, String)> _send(HttpClient http, KickRequest r, Duration timeout) {
  HttpClientRequest? open;
  Future<(int, String)> go() async {
    final req = open = await http.openUrl(r.method, r.url);
    for (final (k, v) in r.headers) {
      req.headers.set(k, v);
    }
    if (r.body != null) req.write(r.body);
    final res = await req.close();
    return (res.statusCode, await res.transform(utf8.decoder).join());
  }

  return go().timeout(
    timeout,
    onTimeout: () {
      open?.abort();
      throw TimeoutException('${r.method} ${r.url.replace(query: '')}: no answer', timeout);
    },
  );
}

/// Opens the WebSocket within `timeout`, handshake included. One that opens
/// after the timeout is closed straight away.
Future<WebSocket> _openSocket(String url, HttpClient http, Duration timeout) async {
  final pending = WebSocket.connect(url, headers: {'Origin': Realtime.requiredOrigin}, customClient: http);
  try {
    return await pending.timeout(timeout);
  } on TimeoutException {
    // Whatever comes of it, the handshake or the close, is of no interest.
    pending.then((s) => s.close()).ignore();
    throw TimeoutException('WebSocket ${Uri.parse(url).replace(query: '')}: no handshake', timeout);
  }
}

/// Closes `socket` without waiting: on a half-open socket, dart:io waits
/// several seconds for the other side's close. Its errors are of no interest.
void _discard(WebSocket socket) {
  try {
    socket.close().ignore();
  } catch (_) {
    // Already closing.
  }
}

/// Connects to one channel's chat and keeps it up until [ChatConnection.close].
///
/// `onEvent` gets `{"channel", "name", "data", "event"}` for each event, the
/// typed one in `event`. `onState` gets whether the socket is connected and
/// which feeds are subscribed, whenever that changes.
///
/// `onDrop` gets why a connection was lost or could not be made, and
/// `onDropInfo` the same with what comes next, as a [ChatDrop]. A reconnect
/// always follows (docs/KICK.md §6.1), after `backoff`'s wait
/// ([Backoff.nextDelayFor], jittered): 1 s doubling to 30 s for an ordinary
/// drop or failure, and 5, 10, 20, then 30 minutes for terminal closes in a
/// row (Kick refused the token or the connection, or closed with a code that
/// means it would refuse the same client again), each followed by a new
/// client id. The chat feed subscribing starts the backoff over. Only
/// [ChatConnection.close] stops it.
///
/// `onError` gets what the connection carried on through: an exception
/// thrown by `onEvent`, `onState`, `onDrop` or `onDropInfo` (the rest of
/// that batch of frames is still handled), and a token refresh that failed
/// (retried while the connection lasts). Without `onError`, or after
/// [ChatConnection.close], these are printed to stderr.
///
/// `timeout` bounds each HTTP request and the WebSocket handshake. Running
/// out is a failed attempt, retried like any other.
///
/// Sends `Origin: https://kick.com`, which Kick's realtime server requires.
ChatConnection connectChat({
  required int chatroomId,
  int? channelId,
  List<String>? channels,
  required void Function(Map<String, dynamic> event) onEvent,
  void Function(bool connected, List<String> subscribed)? onState,
  void Function(String reason)? onDrop,
  void Function(ChatDrop drop)? onDropInfo,
  void Function(Object error, StackTrace stack)? onError,
  Map<String, String>? endpoints,
  Duration timeout = const Duration(seconds: 10),
  Backoff? backoff,
}) {
  final feeds = channels ?? Realtime.chatChannels(chatroomId, channelId);
  Session? session = Session(feeds);
  final http = HttpClient()..connectionTimeout = timeout;
  final delays = backoff ?? Backoff();
  final random = Random();
  final clock = Stopwatch()..start();
  int now() => clock.elapsedMilliseconds;
  final done = Completer<void>();
  var closed = false;
  WebSocket? ws;
  StreamSubscription<dynamic>? frames;
  Timer? deadline;
  Timer? retry;
  Timer? refreshRetry;
  var clientId = '';

  // After close(), nothing is called back, onError included: what still
  // goes wrong (a callback that closed the connection, then threw) goes to
  // stderr.
  void report(Object error, StackTrace stack) {
    final handler = onError;
    if (!closed && handler != null) {
      try {
        handler(error, stack);
        return;
      } catch (e, s) {
        stderr.writeln('kicksdk: onError threw: $e\n$s');
      }
    }
    stderr.writeln('kicksdk: $error\n$stack');
  }

  // Runs a user callback. What it throws is reported, never thrown into the
  // middle of a batch of actions.
  void guard(void Function() callback) {
    try {
      callback();
    } catch (e, s) {
      report(e, s);
    }
  }

  // Lets go of the socket in `ws`, if any, at once: its frames are no longer
  // read, and its close is not waited for.
  WebSocket? detach() {
    final socket = ws;
    ws = null;
    frames?.cancel().ignore();
    frames = null;
    deadline?.cancel();
    refreshRetry?.cancel();
    if (socket != null) _discard(socket);
    return socket;
  }

  void stop() {
    if (closed) return;
    closed = true;
    retry?.cancel();
    detach();
    session?.dispose();
    session = null;
    http.close(force: true);
    done.complete();
  }

  void state() {
    final s = session;
    final handler = onState;
    if (closed || handler == null || s == null) return;
    final connected = s.isConnected;
    final subscribed = [
      for (final f in feeds)
        if (s.isSubscribed(f)) f,
    ];
    guard(() => handler(connected, subscribed));
  }

  late final void Function() refreshToken;
  late final void Function(List<Map<String, dynamic>> Function(Session s) call) run;
  late final void Function(List<Map<String, dynamic>>) apply;
  late final Future<void> Function() connect;

  void schedule() {
    deadline?.cancel();
    deadline = null;
    final s = session;
    if (closed || s == null || ws == null) return;
    final at = s.deadline;
    if (at == null) return;
    deadline = Timer(Duration(milliseconds: max(0, at - now())), () => run((s) => s.tick(now())));
  }

  // The connection in `ws` is lost, or none could be made: report it, and
  // reconnect after the backoff's wait for `retryAfterMs` (KICK.md §6.1).
  // connect() makes a new client id for every connection, which a terminal
  // close needs.
  void lost(String reason, {int? code, bool terminal = false, int retryAfterMs = 0}) {
    final hadSocket = detach() != null;
    if (closed) return;
    // The feeds it had come back unsubscribed, which reports the state.
    var lostFeeds = const <Map<String, dynamic>>[];
    if (hadSocket) {
      try {
        lostFeeds = session?.closed() ?? const [];
      } catch (e, s) {
        // Should closed() itself fail, start over with a new session.
        report(e, s);
        session?.dispose();
        session = Session(feeds);
      }
    }
    final wait = delays.nextDelayFor(retryAfterMs, random.nextDouble());
    final info = ChatDrop(reason, code: code, terminal: terminal, retryIn: wait);
    final handler = onDrop;
    if (handler != null) guard(() => handler(reason));
    final infoHandler = onDropInfo;
    if (!closed && infoHandler != null) guard(() => infoHandler(info));
    if (closed) return;
    if (lostFeeds.isNotEmpty) {
      apply(lostFeeds);
    } else if (hadSocket) {
      state();
    }
    if (closed) return;
    retry?.cancel();
    retry = Timer(wait, () => connect().catchError(report));
  }

  // The socket closed by itself (no close action first): its close code
  // says whether that was terminal.
  void ended(WebSocket socket, [Object? error]) {
    if (ws != socket) return;
    final code = socket.closeCode;
    if (code == null) {
      lost(error == null ? 'socket closed' : 'socket failed: $error');
      return;
    }
    final text = socket.closeReason ?? '';
    var retryAfterMs = 0;
    try {
      retryAfterMs = Realtime.retryAfterMs(code);
    } catch (e, s) {
      report(e, s);
    }
    lost(
      'socket closed: $code${text.isEmpty ? '' : ' $text'}',
      code: code,
      terminal: retryAfterMs > 0,
      retryAfterMs: retryAfterMs,
    );
  }

  // Runs a session call on the open socket and carries out its actions. A
  // call that fails (a panic in the core, after which the session refuses
  // every call until closed()) is reported and ends the connection; lost()
  // resets the session for the reconnect.
  run = (call) {
    final s = session;
    if (closed || s == null) return;
    final List<Map<String, dynamic>> actions;
    try {
      actions = call(s);
    } catch (e, st) {
      report(e, st);
      lost('kicksdk: $e');
      return;
    }
    apply(actions);
  };

  apply = (actions) {
    if (closed) return;
    var changed = false;
    try {
      batch:
      for (final a in actions) {
        if (closed) return;
        switch (a['action']) {
          case 'send':
            try {
              ws?.add(a['text'] as String);
            } on StateError {
              // The socket is closing; its onDone takes it from here.
            }
          case 'close':
            // Treated as lost at once: dart:io would hold the socket's
            // onDone for seconds on a half-open connection. What the batch
            // has after it was for that connection.
            changed = false;
            lost(
              a['reason'] as String,
              code: a['code'] as int,
              terminal: a['terminal'] == true,
              retryAfterMs: a['retry_after_ms'] as int,
            );
            break batch;
          case 'refresh_token':
            refreshToken();
          case 'subscribed':
            if (a['channel'] == feeds.first) delays.reset();
            changed = true;
          case 'connected' || 'unsubscribed' || 'subscribe_failed':
            changed = true;
          case 'event':
            guard(() => onEvent(a));
        }
      }
      if (changed) state();
    } finally {
      // Always, so that a batch cut short cannot leave the session without
      // its next tick (silence, token refresh).
      schedule();
    }
  };

  // Fetches a new token for the socket now open. A failure is reported and
  // tried again, with a backoff, while that socket lasts: if it never works,
  // Kick ends the connection when the old token runs out, and the reconnect
  // gets a new one.
  refreshToken = () {
    final socket = ws;
    if (socket == null) return;
    final id = clientId;
    final wait = Backoff();
    Future<void> attempt() async {
      try {
        final r = await _send(http, Realtime.tokenRequest(id, endpoints: endpoints), timeout);
        final token = Realtime.parseToken(r.$1, r.$2);
        if (!closed && ws == socket) run((s) => s.refresh(token, now()));
      } catch (e, st) {
        if (closed || ws != socket) return;
        report(e, st);
        refreshRetry?.cancel();
        refreshRetry = Timer(wait.nextDelayJittered(random.nextDouble()), attempt);
      }
    }

    attempt();
  };

  connect = () async {
    if (closed) return;
    // A new client, so a new guest token, for every connection: after a
    // terminal close, Kick would refuse the old one.
    final id = clientId = _uuid();
    final String token;
    final WebSocket socket;
    try {
      final where = channelId != null
          ? Realtime.chatConnectionRequest(channelId, id, endpoints: endpoints)
          : Realtime.connectionRequest(id, endpoints: endpoints);
      final c = await _send(http, where, timeout);
      final found = Realtime.parseConnection(c.$1, c.$2).firstWhere(
        (x) => x['provider'] == 'centrifugo',
        orElse: () => throw StateError('Kick offered no Centrifugo server'),
      );
      if (closed) return;
      final t = await _send(http, Realtime.tokenRequest(id, endpoints: endpoints), timeout);
      token = Realtime.parseToken(t.$1, t.$2);
      if (closed) return;
      socket = await _openSocket(found['url'] as String, http, timeout);
    } catch (e) {
      // After close(), a request fails because the client was shut: nothing
      // to report then.
      if (closed) return;
      lost('$e');
      return;
    }
    final s = session;
    if (closed || s == null) {
      _discard(socket);
      return;
    }
    ws = socket;
    frames = socket.listen(
      (frame) {
        if (ws == socket && frame is String) run((s) => s.receive(frame, now()));
      },
      onError: (Object e) => ended(socket, e),
      onDone: () => ended(socket),
      cancelOnError: true,
    );
    run((s) => s.open(token, now()));
  };

  connect().catchError(report);
  return ChatConnection._(stop, done.future);
}

/// A live presence connection, from [connectViewer].
class ViewerConnection {
  final void Function() _close;

  /// Completes once [close] has been called.
  final Future<void> done;

  ViewerConnection._(this._close, this.done);

  /// Stops for good and closes the socket. Safe to call more than once.
  void close() => _close();
}

String? _viewerClientToken;
Future<String>? _viewerLookup;

/// Kick's presence client token (`X-CLIENT-TOKEN`), read out of the scripts the
/// channel page loads: nothing about it is built in, because Kick can change it.
///
/// Kept for the process and shared by concurrent callers; `refresh` looks
/// again (after a 401/403 from [Viewer.parseToken]). Fetches the page, then up
/// to six of its scripts at a time until one has the token.
Future<String> discoverViewerClientToken({
  required String channelSlug,
  Map<String, String>? endpoints,
  Duration timeout = const Duration(seconds: 10),
  bool refresh = false,
}) {
  final known = _viewerClientToken;
  if (!refresh && known != null) return Future.value(known);
  final pending = _viewerLookup;
  if (!refresh && pending != null) return pending;
  final lookup = _lookUpViewerClientToken(channelSlug, endpoints, timeout);
  _viewerLookup = lookup;
  lookup.then(
    (t) {
      _viewerClientToken = t;
      if (identical(_viewerLookup, lookup)) _viewerLookup = null;
    },
    onError: (Object _) {
      if (identical(_viewerLookup, lookup)) _viewerLookup = null;
    },
  );
  return lookup;
}

Future<String> _lookUpViewerClientToken(String slug, Map<String, String>? endpoints, Duration timeout) async {
  final http = HttpClient()..connectionTimeout = timeout;
  try {
    final page = await _send(http, Viewer.pageRequest(slug, endpoints: endpoints), timeout);
    if (page.$1 != 200) throw HttpException('kick.com/$slug answered ${page.$1}');
    final urls = Viewer.bundleUrls(page.$2);
    var next = 0;
    String? found;
    Future<void> worker() async {
      while (found == null && next < urls.length) {
        final url = Uri.parse(urls[next++]);
        try {
          final r = await _send(http, KickRequest('GET', url, const [], null), timeout);
          if (r.$1 == 200) found ??= Viewer.findClientToken(r.$2);
        } catch (_) {
          // One script failing to load is not the answer: try the others.
        }
      }
    }

    await Future.wait([for (var i = 0; i < 6; i++) worker()]);
    return found ?? (throw StateError('no presence client token in ${urls.length} Kick scripts'));
  } finally {
    http.close(force: true);
  }
}

/// Keeps one viewer presence socket up for a stream that is being watched, until
/// [ViewerConnection.close]. Open it when playback starts and close it when it
/// stops: this is what makes a player count as a viewer (docs/KICK.md §6.4), so
/// it is for the stream a person is actually watching, one per stream.
///
/// Every connection first asks Kick which livestream `channelSlug` is on
/// ([Viewer.watchRequest]), so a stream that restarted, or a channel that went
/// offline (retried until it is live again), needs nothing from the caller. The
/// client token is looked for in Kick's scripts ([discoverViewerClientToken]);
/// pass `clientToken` to use one you hold instead (no lookup, and no retry with
/// a fresh one).
///
/// Whatever ends a connection (a failed request, an offline channel, a refused
/// token, the socket closing, no pong), it waits as [backoff] says (1 s doubling
/// to 30 s, jittered) and connects again; a 401/403 on the token also looks for
/// the client token again. `onDrop` gets why, `onState` whether the socket is open, `onError` what
/// a callback threw (else stderr). Sends `Origin: https://kick.com`.
ViewerConnection connectViewer({
  required String channelSlug,
  String? clientToken,
  void Function(bool connected)? onState,
  void Function(String reason)? onDrop,
  void Function(Object error, StackTrace stack)? onError,
  Map<String, String>? endpoints,
  Duration timeout = const Duration(seconds: 10),
  Backoff? backoff,
}) {
  final http = HttpClient()..connectionTimeout = timeout;
  final delays = backoff ?? Backoff();
  final random = Random();
  final clock = Stopwatch()..start();
  int now() => clock.elapsedMilliseconds;
  final done = Completer<void>();
  var closed = false;
  var stale = false;
  WebSocket? ws;
  Timer? ticker;
  Timer? retry;
  late void Function() connect;

  void report(Object error, StackTrace stack) {
    final handler = onError;
    if (!closed && handler != null) {
      try {
        handler(error, stack);
        return;
      } catch (_) {}
    }
    stderr.writeln('kicksdk connectViewer: $error\n$stack');
  }

  void guard(void Function() f) {
    try {
      f();
    } catch (e, st) {
      report(e, st);
    }
  }

  void stop() {
    if (closed) return;
    closed = true;
    ticker?.cancel();
    retry?.cancel();
    final socket = ws;
    ws = null;
    if (socket != null) _discard(socket);
    http.close(force: true);
    done.complete();
  }

  void lost(String reason) {
    if (closed) return;
    ticker?.cancel();
    final socket = ws;
    ws = null;
    if (socket != null) {
      _discard(socket);
      guard(() => onState?.call(false));
    }
    guard(() => onDrop?.call(reason));
    retry = Timer(delays.nextDelayJittered(random.nextDouble()), connect);
  }

  connect = () async {
    if (closed) return;
    final String token;
    final Json watch;
    final WebSocket socket;
    try {
      final w = await _send(http, Viewer.watchRequest(channelSlug, endpoints: endpoints), timeout);
      watch = Viewer.parseWatch(w.$1, w.$2);
      if (closed) return;
      var client =
          clientToken ??
          await discoverViewerClientToken(
            channelSlug: channelSlug,
            endpoints: endpoints,
            timeout: timeout,
            refresh: stale,
          );
      stale = false;
      var t = await _send(http, Viewer.tokenRequest(client, endpoints: endpoints), timeout);
      if ((t.$1 == 401 || t.$1 == 403) && clientToken == null) {
        // Kick changed it: look again, once, before backing off.
        client = await discoverViewerClientToken(
          channelSlug: channelSlug,
          endpoints: endpoints,
          timeout: timeout,
          refresh: true,
        );
        t = await _send(http, Viewer.tokenRequest(client, endpoints: endpoints), timeout);
      }
      token = Viewer.parseToken(t.$1, t.$2);
      if (closed) return;
      socket = await _openSocket(Viewer.connectUrl(token, endpoints: endpoints), http, timeout);
    } catch (e) {
      if (closed) return;
      lost('$e');
      return;
    }
    if (closed) {
      _discard(socket);
      return;
    }
    ws = socket;
    var state = <String, dynamic>{};
    // Applies a call's result: keeps the state, sends what is due, and gives up
    // on the connection if the session asks.
    void apply(Json out) {
      if (ws != socket) return;
      state = out['state'] as Json;
      for (final a in (out['actions'] as List).cast<Json>()) {
        switch (a['action']) {
          case 'send':
            socket.add(a['text'] as String);
          case 'close':
            lost(a['reason'] as String);
            return;
        }
      }
    }

    socket.listen(
      (frame) {
        if (ws == socket && frame is String) guard(() => apply(Viewer.receive(state, frame)));
      },
      onError: (Object e) {
        if (ws == socket) lost('$e');
      },
      onDone: () {
        if (ws == socket) lost('socket closed');
      },
      cancelOnError: true,
    );
    guard(() {
      apply(
        Viewer.open(
          watch["channel_id"] as int,
          watch["livestream_id"] as int,
          watch["livestream_uuid"] as String,
          now(),
        ),
      );
      guard(() => onState?.call(true));
    });
    ticker = Timer.periodic(const Duration(seconds: 1), (_) {
      if (ws == socket) guard(() => apply(Viewer.tick(state, now())));
    });
    delays.reset();
  };

  connect();
  return ViewerConnection._(stop, done.future);
}

/// Fetches every followed channel for the viewer session.
///
/// Pages are requested sequentially (5 per page) until all channels are returned.
Future<List<Json>> fetchAllFollowed(
  String session, {
  HttpClient? http,
  Map<String, String>? endpoints,
  int maxPages = 1000,
  Duration timeout = const Duration(seconds: 10),
}) async {
  final client = http ?? HttpClient();
  final own = http == null;
  try {
    final channels = <Json>[];
    final seen = <Object>{};
    int? cursor;
    var pages = 0;
    while (true) {
      if (pages == maxPages) {
        throw StateError('followed: more than $maxPages pages; stopping');
      }
      final req = Website.followedRequest(session, cursor: cursor, endpoints: endpoints);
      final (status, body) = await _send(client, req, timeout);
      pages++;
      final page = Website.parseFollowed(status, body);
      final list = (page['channels'] as List?)?.cast<Json>() ?? const <Json>[];
      for (final c in list) {
        final key = c['channel_id'] ?? c['slug'];
        if (key != null && seen.add(key)) {
          channels.add(c);
        }
      }
      final nxt = page['next_cursor'] as int?;
      if (nxt == null) return channels;
      if (cursor != null && nxt <= cursor) {
        throw StateError('followed: cursor did not advance ($cursor -> $nxt)');
      }
      cursor = nxt;
    }
  } finally {
    if (own) client.close(force: true);
  }
}

/// Fetches the signed-in viewer's own account (`{id, username, channel_slug, channel_id, profile_picture}`).
///
/// Throws [KickException] with status 401/403 when the session is not signed in.
Future<Json> fetchSessionUser(
  String session, {
  HttpClient? http,
  Map<String, String>? endpoints,
  Duration timeout = const Duration(seconds: 10),
}) async {
  final client = http ?? HttpClient();
  try {
    final (status, body) = await _send(client, Website.userRequest(session, endpoints: endpoints), timeout);
    return Website.parseUser(status, body);
  } finally {
    if (http == null) client.close(force: true);
  }
}

/// Fetches the viewer's Daily Reward and event challenges.
///
/// Throws [KickException] with status 401/403 when the session is not signed in.
Future<List<Json>> fetchChallenges(
  String session, {
  HttpClient? http,
  Map<String, String>? endpoints,
  Duration timeout = const Duration(seconds: 10),
}) async {
  final client = http ?? HttpClient();
  try {
    final (status, body) = await _send(client, Website.challengesRequest(session, endpoints: endpoints), timeout);
    return Website.parseChallenges(status, body);
  } finally {
    if (http == null) client.close(force: true);
  }
}

/// Claims one Daily Reward or event challenge.
///
/// Throws [KickException] with status 401/403 when the session is not signed in.
Future<Json> claimChallenge(
  String session,
  String challengeId, {
  HttpClient? http,
  Map<String, String>? endpoints,
  Duration timeout = const Duration(seconds: 10),
}) async {
  final client = http ?? HttpClient();
  try {
    final (status, body) = await _send(
      client,
      Website.claimChallengeRequest(session, challengeId, endpoints: endpoints),
      timeout,
    );
    return Website.parseChallengeClaim(status, body);
  } finally {
    if (http == null) client.close(force: true);
  }
}

/// Fetches the viewer's global level (`{level, progress_xp, xp_to_next_level, badge_image}`).
///
/// Throws [KickException] with status 401/403 when the session is not signed in.
Future<Json> fetchLevel(
  String session, {
  HttpClient? http,
  Map<String, String>? endpoints,
  Duration timeout = const Duration(seconds: 10),
}) async {
  final client = http ?? HttpClient();
  try {
    final (status, body) = await _send(client, Website.levelRequest(session, endpoints: endpoints), timeout);
    return Website.parseLevel(status, body);
  } finally {
    if (http == null) client.close(force: true);
  }
}

/// Fetches the viewer's daily-reward streak (`{current_streak, cells: [{streak_number, status}], recharges, can_recharge}`).
///
/// Throws [KickException] with status 401/403 when the session is not signed in.
Future<Json> fetchStreak(
  String session, {
  int windowSize = 7,
  HttpClient? http,
  Map<String, String>? endpoints,
  Duration timeout = const Duration(seconds: 10),
}) async {
  final client = http ?? HttpClient();
  try {
    final (status, body) = await _send(
      client,
      Website.streakRequest(session, windowSize: windowSize, endpoints: endpoints),
      timeout,
    );
    return Website.parseStreak(status, body);
  } finally {
    if (http == null) client.close(force: true);
  }
}

/// Fetches a channel's emote sets (no session): `[{id, name, emotes: [{id, name, channel_id, subscribers_only}]}]`.
Future<List<Json>> fetchEmotes(
  String channelSlug, {
  HttpClient? http,
  Map<String, String>? endpoints,
  Duration timeout = const Duration(seconds: 10),
}) async {
  final client = http ?? HttpClient();
  try {
    final (status, body) = await _send(client, Website.emotesRequest(channelSlug, endpoints: endpoints), timeout);
    return Website.parseEmotes(status, body);
  } finally {
    if (http == null) client.close(force: true);
  }
}

/// Fetches a channel's link cards (no session): `[{id, title, description, link, image_url, order}]` by `order`.
Future<List<Json>> fetchChannelLinks(
  String slug, {
  HttpClient? http,
  Map<String, String>? endpoints,
  Duration timeout = const Duration(seconds: 10),
}) async {
  final client = http ?? HttpClient();
  try {
    final (status, body) = await _send(client, Website.channelLinksRequest(slug, endpoints: endpoints), timeout);
    return Website.parseChannelLinks(status, body);
  } finally {
    if (http == null) client.close(force: true);
  }
}

/// Fetches a channel's past broadcasts (no session), resolving [slug] to its channel id unless [channelId] is given.
Future<List<Json>> fetchChannelVideos(
  String slug, {
  int? channelId,
  HttpClient? http,
  Map<String, String>? endpoints,
  Duration timeout = const Duration(seconds: 10),
}) async {
  final client = http ?? HttpClient();
  try {
    final id = switch (channelId) {
      final id? => id,
      null => switch (await fetchChannel(slug, http: client, endpoints: endpoints, timeout: timeout)) {
        {'id': final int id} => id,
        _ => throw KickException('invalid', null, '$slug has no channel id'),
      },
    };
    final (status, body) = await _send(client, Website.channelVideosRequest(id, endpoints: endpoints), timeout);
    return Website.parseChannelVideos(status, body);
  } finally {
    if (http == null) client.close(force: true);
  }
}

/// Fetches one past broadcast by [channelId] and [uuid] (no session).
Future<Json> fetchVideo(
  int channelId,
  String uuid, {
  HttpClient? http,
  Map<String, String>? endpoints,
  Duration timeout = const Duration(seconds: 10),
}) async {
  final client = http ?? HttpClient();
  try {
    final (status, body) = await _send(client, Website.videoRequest(channelId, uuid, endpoints: endpoints), timeout);
    return Website.parseVideo(status, body);
  } finally {
    if (http == null) client.close(force: true);
  }
}

/// Fetches a channel's channel-points rewards, enabled or not (no session).
Future<List<Json>> fetchRewards(
  String slug, {
  HttpClient? http,
  Map<String, String>? endpoints,
  Duration timeout = const Duration(seconds: 10),
}) async {
  final client = http ?? HttpClient();
  try {
    final (status, body) = await _send(client, Website.rewardsRequest(slug, endpoints: endpoints), timeout);
    return Website.parseRewards(status, body);
  } finally {
    if (http == null) client.close(force: true);
  }
}

/// Fetches the viewer's channel-points balance on a channel.
Future<int> fetchPoints(
  String session,
  String channelSlug, {
  HttpClient? http,
  Map<String, String>? endpoints,
  Duration timeout = const Duration(seconds: 10),
}) async {
  final client = http ?? HttpClient();
  try {
    final (status, body) = await _send(
      client,
      Website.pointsRequest(session, channelSlug, endpoints: endpoints),
      timeout,
    );
    return Website.parsePoints(status, body);
  } finally {
    if (http == null) client.close(force: true);
  }
}

/// Redeems a reward as the viewer; throws [KickException] with Kick's reason when refused.
Future<void> redeemReward(
  String session,
  String channelSlug,
  String rewardId,
  String transactionId, {
  String? message,
  HttpClient? http,
  Map<String, String>? endpoints,
  Duration timeout = const Duration(seconds: 10),
}) async {
  final client = http ?? HttpClient();
  try {
    final (status, body) = await _send(
      client,
      Website.redeemRequest(session, channelSlug, rewardId, transactionId, message: message, endpoints: endpoints),
      timeout,
    );
    Website.parseAction(status, body);
  } finally {
    if (http == null) client.close(force: true);
  }
}

/// Fetches the live channels kick.com's sidebar shows: the personal recommendations for [session], or the featured
/// ones signed out (no [session]). `[{channel_id, slug, username, profile_picture, live, viewers, title, category,
/// thumbnail}]`. A [session] Kick refuses throws [KickException] (401/403).
Future<List<Json>> fetchRecommended({
  String? session,
  String language = 'en',
  HttpClient? http,
  Map<String, String>? endpoints,
  Duration timeout = const Duration(seconds: 10),
}) async {
  final client = http ?? HttpClient();
  try {
    final signedIn = session != null;
    final req = signedIn
        ? Website.sidebarRequest(session, langCode: language, endpoints: endpoints)
        : Website.featuredRequest(language: language, endpoints: endpoints);
    final (status, body) = await _send(client, req, timeout);
    return signedIn ? Website.parseSidebar(status, body) : Website.parseFeatured(status, body);
  } finally {
    if (http == null) client.close(force: true);
  }
}

/// Fetches a channel by slug (`Website.parseChannel`'s map: chatroom id, live card, bio, ...). No session.
Future<Json> fetchChannel(
  String slug, {
  HttpClient? http,
  Map<String, String>? endpoints,
  Duration timeout = const Duration(seconds: 10),
}) async {
  final client = http ?? HttpClient();
  try {
    final (status, body) = await _send(client, Website.channelRequest(slug, endpoints: endpoints), timeout);
    return Website.parseChannel(status, body);
  } finally {
    if (http == null) client.close(force: true);
  }
}

/// Sends a plain chat message as the viewer with `session`.
///
/// Throws [KickException]; a refusal carries Kick's own reason (slow mode, banned, ...).
Future<void> sendChatMessage(
  String session,
  int chatroomId,
  String content, {
  HttpClient? http,
  Map<String, String>? endpoints,
  Duration timeout = const Duration(seconds: 10),
}) async {
  final client = http ?? HttpClient();
  try {
    final ref = DateTime.now().millisecondsSinceEpoch.toString();
    final request = Website.sendRequest(session, chatroomId, content, ref, endpoints: endpoints);
    final (status, body) = await _send(client, request, timeout);
    Website.parseAction(status, body);
  } finally {
    if (http == null) client.close(force: true);
  }
}

/// Fetches a live channel's HLS ladder: `[{url, id, bandwidth, height, fps, codec}]`, highest bandwidth first.
///
/// Throws [KickException] when the channel is offline (it has no `playback_url`). The URLs are signed: a
/// credential for the stream, so never log or store them.
Future<List<Json>> fetchLiveVariants(
  String slug, {
  HttpClient? http,
  Map<String, String>? endpoints,
  Duration timeout = const Duration(seconds: 10),
}) async {
  final client = http ?? HttpClient();
  try {
    final channel = await fetchChannel(slug, http: client, endpoints: endpoints, timeout: timeout);
    final master = channel['playback_url'];
    if (channel['live'] != true || master is! String) {
      throw KickException('invalid', null, '$slug is offline');
    }
    final request = KickRequest('GET', Uri.parse(master), const [], null);
    final (status, body) = await _send(client, request, timeout);
    if (status != 200) throw KickException('status', status, 'Kick answered $status');
    return Website.parseHlsMaster(master, body);
  } finally {
    if (http == null) client.close(force: true);
  }
}
