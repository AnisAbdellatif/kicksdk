// kicksdk for JavaScript: the WebAssembly build of the Rust core, plus
// connectChat(), which drives the realtime protocol with fetch, WebSocket and
// timers.
//
// Call `await init()` once before anything else (in Node, or anywhere the .wasm
// cannot be fetched beside this file, pass its bytes: `init(bytes)`).
//
// Where it works: Kick's realtime server only takes a socket whose Origin is
// https://kick.com. Node sets that header itself (see `socketFactory` below); a
// browser cannot, so in a browser connectChat only works on kick.com - a page
// there, or an extension's content script. Elsewhere, relay through a server.

import initWasm, {
  initSync,
  Session,
  Backoff,
  viewerOpen,
  viewerReceive,
  viewerTick,
  viewerWatchRequest,
  parseViewerWatch,
  viewerPageRequest,
  viewerBundleUrls,
  findViewerClientToken,
  viewerTokenRequest,
  parseViewerToken,
  viewerConnectUrl,
  chatChannels,
  chatConnectionRequest,
  connectionRequest,
  parseConnection,
  tokenRequest,
  parseToken,
  retryAfterMs,
  oauthPkce,
  followedRequest,
  parseFollowed
} from './pkg/kicksdk.js';

export * from './pkg/kicksdk.js';

export const REQUIRED_ORIGIN = 'https://kick.com';

// The core draws no random numbers: these two take them from the platform's
// CSPRNG (crypto.getRandomValues, in browsers and Node alike).

const randomBytes = (n) => crypto.getRandomValues(new Uint8Array(n));

/**
 * A new PKCE pair, from 32 random bytes. The verifier is a secret: keep it
 * until the user comes back, never log it.
 */
export function newPkce() {
  return oauthPkce(randomBytes(32));
}

/** A new OAuth `state`: 32 random bytes, base64url without padding. */
export function newState() {
  return btoa(String.fromCharCode(...randomBytes(32)))
    .replace(/\+/g, '-')
    .replace(/\//g, '_')
    .replace(/=+$/, '');
}

let ready = null;

/**
 * Loads the WebAssembly. Safe to call more than once; if loading fails, the
 * next call tries again.
 */
export function init(input) {
  if (!ready) {
    const bytes =
      input instanceof Uint8Array ||
      input instanceof ArrayBuffer ||
      (typeof WebAssembly !== 'undefined' && input instanceof WebAssembly.Module);
    if (bytes) {
      try {
        initSync({ module: input });
      } catch (e) {
        return Promise.reject(e);
      }
      ready = Promise.resolve();
    } else {
      // A failed load (a fetch that did not get through) is not kept: a
      // later init() starts over instead of returning the same rejection.
      const loading = initWasm(input === undefined ? undefined : { module_or_path: input }).then(
        () => undefined,
        (e) => {
          if (ready === loading) ready = null;
          throw e;
        }
      );
      ready = loading;
    }
  }
  return ready;
}

const isNode = typeof process !== 'undefined' && !!(process.versions && process.versions.node);

/** How long one step of connecting (a fetch, the WebSocket handshake) may take. */
const DEFAULT_TIMEOUT_MS = 10_000;

/** The longest wait setTimeout holds; a longer one fires at once. */
const MAX_TIMEOUT_MS = 2 ** 31 - 1;

const NO_WEBSOCKET =
  'no WebSocket in this runtime (Node 22 and later have one): pass connectChat a `WebSocket` ' +
  "constructor (the `ws` package's will do) or `createSocket`";

const noop = () => {};

const message = (e) => String((e && e.message) || e);

/** A clock that only goes forward, so a wall-clock jump cannot fake silence. */
function monotonicClock() {
  const p = globalThis.performance;
  return p && typeof p.now === 'function' ? () => p.now() : () => Date.now();
}

/**
 * The session's clock, whole ms: the caller's `now`, or performance.now().
 * A reading of the caller's that is not a number from 0 to
 * Number.MAX_SAFE_INTEGER (or a `now` that throws) is reported once, and the
 * clock goes on with performance.now() from the last good reading: the
 * session could do nothing with it, and every attempt would fail the same way.
 */
function sessionClock(given, report) {
  const mono = monotonicClock();
  if (!given) return () => Math.floor(mono());
  let last = 0;
  let fallback = null;
  return () => {
    if (!fallback) {
      let bad;
      try {
        const t = given();
        if (typeof t === 'number' && t >= 0 && t <= Number.MAX_SAFE_INTEGER) return (last = Math.floor(t));
        bad = new RangeError(`connectChat: now() returned ${String(t)}, not milliseconds; using performance.now()`);
      } catch (e) {
        bad = e;
      }
      report(bad);
      const base = last;
      const start = mono();
      fallback = () => base + Math.floor(mono() - start);
    }
    return fallback();
  };
}

/** A guest client id, a v4 UUID. Not a secret: it names the connection. */
function guestId() {
  const c = globalThis.crypto;
  // randomUUID is missing outside secure contexts, and Node 18 has no
  // global crypto at all.
  if (c && typeof c.randomUUID === 'function') return c.randomUUID();
  const b = new Uint8Array(16);
  if (c && typeof c.getRandomValues === 'function') c.getRandomValues(b);
  else for (let i = 0; i < b.length; i++) b[i] = Math.floor(Math.random() * 256);
  b[6] = (b[6] & 0x0f) | 0x40;
  b[8] = (b[8] & 0x3f) | 0x80;
  const h = Array.from(b, (x) => x.toString(16).padStart(2, '0')).join('');
  return `${h.slice(0, 8)}-${h.slice(8, 12)}-${h.slice(12, 16)}-${h.slice(16, 20)}-${h.slice(20)}`;
}

function socketFactory(o) {
  if (o.createSocket) return (url) => o.createSocket(url);
  const WS = o.WebSocket || globalThis.WebSocket;
  if (typeof WS !== 'function') return null;
  // Node's WebSocket (undici) and the `ws` package take headers; a browser's
  // would read the object as a subprotocol, and sends its page's origin
  // whatever it is given.
  return isNode ? (url) => new WS(url, { headers: { Origin: REQUIRED_ORIGIN } }) : (url) => new WS(url);
}

/**
 * Connects to one channel's chat and keeps the connection up until close().
 * Whatever ends a connection, connectChat waits and connects again; after one
 * of Kick's terminal closes (a refused token, a ban, a connection limit) the
 * wait is long - 5, 10, 20, then 30 minutes in a row, see KICK.md §6.1 - and
 * each new connection is a new guest client.
 *
 * Callbacks are isolated: one that throws is reported to `onError` (or
 * console.error) and the connection carries on. None is called after
 * close(), which may be called from inside one; what throws after it goes
 * to console.error. A panic in the WebAssembly ends the connection, and the
 * reconnect starts on a new Session.
 *
 * @param {object} o  ChatOptions, in index.d.ts
 * @returns {{ close(): void }}
 */
export function connectChat(o) {
  if (!o || typeof o.onEvent !== 'function') throw new TypeError('connectChat: onEvent is required');
  for (const name of ['onState', 'onDrop', 'onError', 'fetch', 'createSocket', 'WebSocket', 'now']) {
    if (o[name] != null && typeof o[name] !== 'function') {
      throw new TypeError(`connectChat: ${name} must be a function`);
    }
  }
  const timeoutMs = o.timeoutMs ?? DEFAULT_TIMEOUT_MS;
  // setTimeout fires a longer wait (Infinity among them) at once: every
  // request would time out before it began, and nothing would connect.
  if (typeof timeoutMs !== 'number' || !(timeoutMs > 0 && timeoutMs <= MAX_TIMEOUT_MS)) {
    throw new RangeError(`connectChat: timeoutMs must be a number of ms above 0, at most ${MAX_TIMEOUT_MS}`);
  }
  // Ids and endpoints are checked here, where a mistake throws, rather than
  // failing every reconnect.
  // A feed listed twice is subscribed once, and reported once.
  const channels = [...new Set(o.channels ?? chatChannels(o.chatroomId, o.channelId))];
  const hasChannel = o.channelId !== undefined && o.channelId !== null;
  if (hasChannel) chatConnectionRequest(o.channelId, 'x', o.endpoints);
  else connectionRequest('x', o.endpoints);

  const fetchImpl = o.fetch || ((...a) => globalThis.fetch(...a));
  const createSocket = socketFactory(o);
  // It would fail the same way on every attempt.
  if (!createSocket) throw new TypeError(`connectChat: ${NO_WEBSOCKET}`);
  const now = sessionClock(o.now, (e) => report(e));

  let session = new Session(channels);
  let backoff = new Backoff();
  let closed = false; // close() was called
  let ws = null;
  let attempt = null; // aborts the current connection's fetches
  let clientId = null;
  let timer = null; // session.deadline()
  let handshake = null;
  let retry = null;

  function report(error) {
    // After close() no callback runs, onError included.
    if (o.onError && !closed) {
      try {
        o.onError(error);
        return;
      } catch (e) {
        error = e;
      }
    }
    console.error('kicksdk connectChat:', error);
  }

  /** A user callback, by name: never after close(), and never fatal. */
  function callback(name, ...args) {
    const fn = o[name];
    if (closed || typeof fn !== 'function') return;
    try {
      fn.apply(o, args);
    } catch (e) {
      report(e);
    }
  }

  /** An entry point (a socket event, a timer): a failure ends the connection, not the driver. */
  function guard(fn) {
    return (...args) => {
      try {
        return fn(...args);
      } catch (e) {
        report(e);
        if (!closed) end(`kicksdk: ${message(e)}`, 0, 0, false);
      }
    };
  }

  /** A fetch that gives up after timeoutMs, or when `signal` aborts. */
  function request(req, what, signal) {
    return new Promise((resolve, reject) => {
      const ctrl = new AbortController();
      const cleanup = () => {
        clearTimeout(timeout);
        signal.removeEventListener('abort', onAbort);
      };
      const fail = (e) => {
        cleanup();
        ctrl.abort(e);
        reject(e);
      };
      const onAbort = () => fail(new Error(`${what}: cancelled`));
      const timeout = setTimeout(() => fail(new Error(`${what}: no answer in ${timeoutMs} ms`)), timeoutMs);
      if (signal.aborted) return onAbort();
      signal.addEventListener('abort', onAbort);
      (async () => {
        // A browser drops the headers it forbids (origin, referer) and sends its own.
        const res = await fetchImpl(req.url, {
          method: req.method,
          headers: Object.fromEntries(req.headers),
          body: req.body ?? undefined,
          credentials: 'omit',
          signal: ctrl.signal
        });
        return { status: res.status, body: await res.text() };
      })().then(
        (r) => {
          cleanup();
          resolve(r);
        },
        (e) => {
          cleanup();
          reject(e);
        }
      );
    });
  }

  function state() {
    if (closed) return;
    callback('onState', {
      connected: session.isConnected(),
      subscribed: channels.filter((c) => session.isSubscribed(c))
    });
  }

  function arm() {
    clearTimeout(timer);
    timer = null;
    if (closed) return;
    const at = session.deadline();
    if (at === undefined || at === null) return;
    timer = setTimeout(
      guard(() => {
        timer = null;
        if (!closed) apply(session.tick(now()));
      }),
      // A clock that jumped could ask for more than setTimeout holds; a tick
      // before the deadline does nothing, and arms the rest.
      Math.min(MAX_TIMEOUT_MS, Math.max(0, at - now()))
    );
  }

  function apply(actions) {
    let changed = false;
    for (const a of actions) {
      // A callback may have called close().
      if (closed) return;
      switch (a.action) {
        case 'send':
          if (ws && ws.readyState === 1) ws.send(a.text);
          break;
        case 'close':
          // Kick said goodbye, or went quiet. The socket is finished now: a
          // dead connection may not deliver its close event for minutes.
          end(a.reason, a.code, a.retry_after_ms, a.terminal);
          return;
        case 'refresh_token':
          refresh();
          break;
        case 'subscribed':
          // The chat feed (the first listed) is up: back to short waits, and
          // a terminal streak is over.
          if (a.channel === channels[0]) backoff.reset();
          changed = true;
          break;
        case 'connected':
          // With no feed to subscribe to, the connection is all there is.
          if (channels.length === 0) backoff.reset();
          changed = true;
          break;
        case 'unsubscribed':
        case 'subscribe_failed':
          changed = true;
          break;
        case 'event':
          callback('onEvent', { channel: a.channel, name: a.name, data: a.data, event: a.event });
          break;
      }
    }
    if (changed) state();
    arm();
  }

  function refresh() {
    const ctrl = attempt;
    if (!ctrl) return;
    request(tokenRequest(clientId, o.endpoints), 'token refresh', ctrl.signal)
      .then((r) => parseToken(r.status, r.body))
      .then(
        guard((token) => {
          if (!closed && attempt === ctrl) apply(session.refresh(token, now()));
        }),
        // Kick ends the connection when the old token runs out; the
        // reconnect fetches a new one.
        noop
      );
  }

  /** Lets go of the socket, without waiting for it, and of what hangs on it. */
  function detach() {
    clearTimeout(timer);
    clearTimeout(handshake);
    timer = handshake = null;
    if (attempt) {
      attempt.abort();
      attempt = null;
    }
    const s = ws;
    ws = null;
    if (s) {
      s.onopen = s.onmessage = s.onclose = null;
      // The `ws` package emits an error on closing a socket still
      // connecting, and throws one that nobody listens to.
      s.onerror = noop;
      try {
        s.close();
      } catch {
        // Closed already.
      }
    }
  }

  /**
   * Frees `x`, if any. After a panic in the WebAssembly (a trap) a Session
   * stays borrowed and throws on every call, free included: it is let go
   * all the same.
   */
  function free(x) {
    try {
      x?.free();
    } catch {
      // Unusable; nothing more to do with it.
    }
  }

  function release() {
    free(session);
    free(backoff);
    session = backoff = null;
  }

  /**
   * A connection, or an attempt at one, ended: wait, then connect again.
   * `retryAfterMs` is the least wait the end asked for (0: the ordinary
   * backoff); `terminal`, that Kick will not take this client back.
   */
  function drop(reason, code, retryAfterMs, terminal) {
    if (closed) return;
    const waitMs = Math.min(backoff.nextDelayFor(retryAfterMs, Math.random()), MAX_TIMEOUT_MS);
    callback('onDrop', reason, { code, terminal, waitMs });
    if (closed) return;
    clearTimeout(retry);
    // connect() makes a new client id (so a new guest token) every time,
    // which a terminal close needs; after any other end it does no harm.
    retry = setTimeout(start, waitMs);
  }

  /** The socket is finished, however it ended. */
  function end(reason, code, retryAfterMs, terminal) {
    detach();
    if (closed) return;
    try {
      session.closed();
    } catch {
      // A panic (a trap, reported where it happened) left the session
      // unusable: start over with a new one, which the reconnect opens.
      free(session);
      session = new Session(channels);
    }
    state();
    drop(reason, code, retryAfterMs, terminal);
  }

  function start() {
    retry = null;
    connect().catch((e) => {
      report(e);
      if (!closed) end(`kicksdk: ${message(e)}`, 0, 0, false);
    });
  }

  async function connect() {
    if (closed) return;
    const ctrl = new AbortController();
    attempt = ctrl;
    const mine = () => !closed && attempt === ctrl;
    let url;
    let token;
    try {
      // A guest identity: the token is issued to this id, and so is every
      // refreshed one for this connection.
      clientId = guestId();
      const where = hasChannel
        ? chatConnectionRequest(o.channelId, clientId, o.endpoints)
        : connectionRequest(clientId, o.endpoints);
      const c = await request(where, 'connection', ctrl.signal);
      if (!mine()) return;
      const found = parseConnection(c.status, c.body).find((x) => x.provider === 'centrifugo');
      if (!found) throw new Error('Kick offered no Centrifugo server');
      url = found.url;
      const t = await request(tokenRequest(clientId, o.endpoints), 'token', ctrl.signal);
      if (!mine()) return;
      token = parseToken(t.status, t.body);
    } catch (e) {
      // Closed meanwhile: nobody is left to tell.
      if (!mine()) return;
      attempt = null;
      drop(message(e), 0, 0, false);
      return;
    }

    let socket;
    try {
      socket = createSocket(url);
    } catch (e) {
      attempt = null;
      drop(`could not open a WebSocket: ${message(e)}`, 0, 0, false);
      return;
    }
    ws = socket;
    handshake = setTimeout(
      guard(() => {
        handshake = null;
        if (ws === socket) end(`WebSocket handshake: no answer in ${timeoutMs} ms`, 0, 0, false);
      }),
      timeoutMs
    );
    socket.onopen = guard(() => {
      if (ws !== socket) return;
      clearTimeout(handshake);
      handshake = null;
      apply(session.open(token, now()));
    });
    socket.onmessage = guard((e) => {
      if (ws === socket) apply(session.receive(String(e.data), now()));
    });
    socket.onclose = guard((e) => {
      if (ws !== socket) return;
      // A refused handshake ends here too, with no open before it. A close
      // without a code a peer can send (1000-4999) is 1006, abnormal
      // closure: Node 22's WebSocket reports a refused handshake as 0.
      const code = e && Number.isInteger(e.code) && e.code >= 1000 && e.code <= 4999 ? e.code : 1006;
      const why = e && e.reason ? `: ${e.reason}` : '';
      // 3500-3999 and 4500-4999 are terminal: a long wait, then a new client.
      const after = retryAfterMs(code);
      end(`WebSocket closed (${code})${why}`, code, after, after > 0);
    });
    // After the handshake a close event follows an error. A refused
    // handshake may end with the error alone (Node 22's WebSocket fires no
    // close then), so an error before the open ends the socket here, as a
    // close would have, rather than at the handshake timeout.
    socket.onerror = guard(() => {
      if (ws === socket && handshake !== null) end('WebSocket handshake failed (1006)', 1006, 0, false);
    });
  }

  retry = setTimeout(start, 0);
  return {
    close() {
      if (closed) return;
      closed = true;
      clearTimeout(retry);
      retry = null;
      detach();
      release();
    }
  };
}

let viewerClientToken = null;
let viewerLookup = null;

/**
 * Kick's presence client token (`X-CLIENT-TOKEN`), read out of the scripts a
 * channel page loads: nothing about it is built in, because Kick can change
 * it. Kept for the process and shared by concurrent callers; `refresh` looks
 * again (after a 401 or 403 from parseViewerToken). Fetches the page, then up
 * to six scripts at a time until one has the token. In a browser this only
 * works from kick.com (CORS); elsewhere pass a `fetch`.
 *
 * @param {{channelSlug: string, endpoints?: object, fetch?: Function, refresh?: boolean, timeoutMs?: number}} o
 * @returns {Promise<string>}
 */
export function discoverViewerClientToken(o) {
  if (!o.refresh && viewerClientToken) return Promise.resolve(viewerClientToken);
  if (!o.refresh && viewerLookup) return viewerLookup;
  const lookup = lookUpViewerClientToken(o).then(
    (t) => {
      viewerClientToken = t;
      if (viewerLookup === lookup) viewerLookup = null;
      return t;
    },
    (e) => {
      if (viewerLookup === lookup) viewerLookup = null;
      throw e;
    },
  );
  viewerLookup = lookup;
  return lookup;
}

/** One GET or request within `timeoutMs`, whole body as text. */
async function timedFetch(fetchImpl, url, init, timeoutMs) {
  const ctrl = new AbortController();
  const timer = setTimeout(() => ctrl.abort(), timeoutMs);
  try {
    const res = await fetchImpl(url, { ...init, signal: ctrl.signal });
    return { status: res.status, body: await res.text() };
  } finally {
    clearTimeout(timer);
  }
}

const asInit = (r) => ({ method: r.method, headers: Object.fromEntries(r.headers), body: r.body ?? undefined });

async function lookUpViewerClientToken(o) {
  const fetchImpl = o.fetch || ((...a) => globalThis.fetch(...a));
  const timeoutMs = o.timeoutMs ?? DEFAULT_TIMEOUT_MS;
  const page = viewerPageRequest(o.channelSlug, o.endpoints);
  const { status, body } = await timedFetch(fetchImpl, page.url, asInit(page), timeoutMs);
  if (status !== 200) throw new Error(`kick.com/${o.channelSlug} answered ${status}`);
  const urls = viewerBundleUrls(body);
  let next = 0;
  let found = null;
  const worker = async () => {
    while (!found && next < urls.length) {
      try {
        const r = await timedFetch(fetchImpl, urls[next++], { method: 'GET' }, timeoutMs);
        if (r.status === 200) found ||= findViewerClientToken(r.body) ?? null;
      } catch {
        // One script failing to load is not the answer: try the others.
      }
    }
  };
  await Promise.all(Array.from({ length: 6 }, worker));
  if (!found) throw new Error(`no presence client token in ${urls.length} Kick scripts`);
  return found;
}

/**
 * Keeps one viewer presence socket up for a stream that is being watched,
 * until close(). Open it when playback starts and close it when it stops:
 * this is what makes a player count as a viewer (KICK.md 6.5), so it is for
 * the stream a person is actually watching, one per stream. Whatever ends a
 * connection (a failed request, a refused token, the socket closing, no
 * pong, an offline channel), it waits (1 s doubling to 30 s) and connects again,
 * asking Kick which livestream the channel is on each time; a 401 or 403 on
 * the token also looks for the client token again. Needs
 * `Origin: https://kick.com` on the socket, so in a browser only from kick.com.
 *
 * @param {object} o  ViewerOptions, in index.d.ts
 * @returns {{ close(): void }}
 */
export function connectViewer(o) {
  if (!o || typeof o.channelSlug !== 'string') throw new TypeError('connectViewer: channelSlug is required');
  const timeoutMs = o.timeoutMs ?? DEFAULT_TIMEOUT_MS;
  if (typeof timeoutMs !== 'number' || !(timeoutMs > 0 && timeoutMs <= MAX_TIMEOUT_MS)) {
    throw new RangeError(`connectViewer: timeoutMs must be a number of ms above 0, at most ${MAX_TIMEOUT_MS}`);
  }
  // Checked here, where a mistake throws, rather than failing every reconnect.
  viewerWatchRequest(o.channelSlug, o.endpoints);
  viewerConnectUrl('x', o.endpoints);
  const fetchImpl = o.fetch || ((...a) => globalThis.fetch(...a));
  const createSocket = socketFactory(o);
  if (!createSocket) throw new TypeError(`connectViewer: ${NO_WEBSOCKET}`);
  const now = sessionClock(o.now, (e) => report(e));

  const backoff = new Backoff();
  let closed = false;
  let ws = null;
  let ticker = null;
  let retry = null;
  let stale = false;

  function report(error) {
    if (o.onError && !closed) {
      try {
        o.onError(error);
        return;
      } catch (e) {
        error = e;
      }
    }
    console.error('kicksdk connectViewer:', error);
  }

  function callback(name, ...args) {
    if (closed || typeof o[name] !== 'function') return;
    try {
      o[name](...args);
    } catch (e) {
      report(e);
    }
  }

  function drop(reason) {
    if (closed) return;
    clearInterval(ticker);
    const socket = ws;
    ws = null;
    if (socket) {
      try {
        socket.close();
      } catch {
        // Already closing.
      }
      callback('onState', false);
    }
    callback('onDrop', reason);
    retry = setTimeout(connect, backoff.nextDelayJittered(Math.random()));
  }

  async function connect() {
    if (closed) return;
    let url;
    let watch;
    try {
      const wr = viewerWatchRequest(o.channelSlug, o.endpoints);
      const w = await timedFetch(fetchImpl, wr.url, asInit(wr), timeoutMs);
      watch = parseViewerWatch(w.status, w.body);
      if (closed) return;
      let client =
        o.clientToken ??
        (await discoverViewerClientToken({ ...o, fetch: fetchImpl, timeoutMs, refresh: stale }));
      stale = false;
      const ask = (c) => {
        const r = viewerTokenRequest(c, o.endpoints);
        return timedFetch(fetchImpl, r.url, asInit(r), timeoutMs);
      };
      let t = await ask(client);
      if ((t.status === 401 || t.status === 403) && !o.clientToken) {
        // Kick changed it: look again, once, before backing off.
        client = await discoverViewerClientToken({ ...o, fetch: fetchImpl, timeoutMs, refresh: true });
        t = await ask(client);
      }
      url = viewerConnectUrl(parseViewerToken(t.status, t.body), o.endpoints);
    } catch (e) {
      drop(message(e));
      return;
    }
    if (closed) return;
    let state = null;
    let socket;
    // Keeps the state a call returned, then does what it asks.
    const run = (out) => {
      state = out.state;
      for (const a of out.actions) {
        if (a.action === 'send') socket.send(a.text);
        else if (a.action === 'close') return drop(a.reason);
      }
    };
    const guarded = (fn) => (...args) => {
      if (ws !== socket) return;
      try {
        fn(...args);
      } catch (e) {
        report(e);
        drop(`kicksdk: ${message(e)}`);
      }
    };
    try {
      socket = createSocket(url);
    } catch (e) {
      drop(message(e));
      return;
    }
    ws = socket;
    socket.onopen = guarded(() => {
      run(viewerOpen(watch.channel_id, watch.livestream_id, watch.livestream_uuid, now()));
      callback('onState', true);
      backoff.reset();
      ticker = setInterval(guarded(() => run(viewerTick(state, now()))), 1000);
    });
    socket.onmessage = guarded((ev) => {
      if (typeof ev.data === 'string') run(viewerReceive(state, ev.data));
    });
    socket.onerror = guarded(() => drop('socket error'));
    socket.onclose = guarded(() => drop('socket closed'));
  }

  connect().catch(report);
  return {
    close() {
      if (closed) return;
      closed = true;
      clearInterval(ticker);
      clearTimeout(retry);
      const socket = ws;
      ws = null;
      if (socket) {
        try {
          socket.close();
        } catch {
          // Already closing.
        }
      }
    },
  };
}

/**
 * Fetches every followed channel for the viewer session.
 *
 * @param {object} o
 * @param {string} o.session
 * @param {import('./pkg/kicksdk.js').Endpoints} [o.endpoints]
 * @param {typeof fetch} [o.fetch]
 * @param {number} [o.maxPages=1000]
 * @param {AbortSignal} [o.signal]
 * @returns {Promise<import('./pkg/kicksdk.js').FollowedChannel[]>}
 */
export async function fetchAllFollowed(o) {
  // Unbound window.fetch throws "Illegal invocation" in browsers.
  const fetchImpl = o.fetch || ((...a) => globalThis.fetch(...a));
  const maxPages = o.maxPages ?? 1000;
  const { session, endpoints, signal } = o;
  const channels = [];
  const seen = new Set();
  let cursor = null;
  let pages = 0;
  while (true) {
    if (pages === maxPages) {
      throw new Error(`followed: more than ${maxPages} pages; stopping`);
    }
    const req = followedRequest(session, cursor, endpoints);
    const res = await fetchImpl(req.url, {
      method: req.method,
      headers: Object.fromEntries(req.headers),
      body: req.body ?? undefined,
      credentials: 'omit',
      signal
    });
    pages += 1;
    const page = parseFollowed(res.status, await res.text());
    for (const c of page.channels) {
      const key = c.channel_id ?? c.slug;
      if (!seen.has(key)) {
        seen.add(key);
        channels.push(c);
      }
    }
    const nxt = page.next_cursor;
    if (nxt === null || nxt === undefined) {
      return channels;
    }
    if (cursor !== null && cursor !== undefined && nxt <= cursor) {
      throw new Error(`followed: cursor did not advance (${cursor} -> ${nxt})`);
    }
    cursor = nxt;
  }
}

