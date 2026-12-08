export * from './pkg/kicksdk.js';
import type { Endpoints, Pkce, FollowedChannel } from './pkg/kicksdk.js';

/** The Origin Kick's realtime server accepts. */
export const REQUIRED_ORIGIN: 'https://kick.com';

/**
 * A new PKCE pair from 32 bytes of `crypto.getRandomValues`, for
 * `oauthAuthorizeUrl` and `oauthCodeRequest`. The verifier is a secret: keep
 * it until the user comes back, never log it.
 */
export function newPkce(): Pkce;

/** A new OAuth `state`: 32 bytes of `crypto.getRandomValues`, base64url without padding. */
export function newState(): string;

/**
 * Loads the WebAssembly: a URL, a Response (or a promise of one), the .wasm
 * bytes or a compiled module. Safe to call more than once; after a failure,
 * the next call tries again.
 */
export function init(
  input?: string | URL | Request | Response | Promise<Response> | BufferSource | WebAssembly.Module
): Promise<void>;

export interface ChatEvent {
  /** The feed it came on, e.g. `chatrooms.668.v2`. */
  channel: string;
  /** Kick's event name, e.g. `App\\Events\\ChatMessageEvent`. */
  name: string;
  /** Its data as Kick sent it (usually a JSON string). */
  data: unknown;
  /** The same, typed: `{ type: 'chat_message', … }`. */
  event: { type: string; [key: string]: unknown };
}

/** What connectChat knows of the connection. */
export interface ChatState {
  /** Kick accepted the connection. */
  connected: boolean;
  /** The feeds subscribed now. */
  subscribed: string[];
}

/** Why a connection, or an attempt at one, ended, and when the next one starts. */
export interface ChatDrop {
  /**
   * Kick's disconnect or error code, the socket's close code (1006 for a
   * network drop or a refused handshake), or 0 (a timeout, a failed request,
   * silence).
   */
  code: number;
  /**
   * Kick will not take this client back as it is (a refused token, a ban, a
   * connection limit: codes 3500-3999 and 4500-4999, among others). Not the
   * end: connectChat waits longer (`waitMs`, 5 minutes or more) and comes
   * back as a new guest client. Worth a warning.
   */
  terminal: boolean;
  /**
   * How long connectChat waits before connecting again, ms: the ordinary
   * backoff (0.5 s growing to 30 s, jittered), or after a terminal close 5,
   * 10, 20, then 30 minutes in a row, plus up to a quarter.
   */
  waitMs: number;
}

/**
 * The part of a WebSocket connectChat uses: the browser's, Node's (22 and
 * later), and the `ws` package's all fit.
 */
export interface ChatSocket {
  readonly readyState: number;
  send(data: string): void;
  close(): void;
  onopen: ((ev: any) => any) | null;
  onmessage: ((ev: any) => any) | null;
  onclose: ((ev: any) => any) | null;
  onerror: ((ev: any) => any) | null;
}

/**
 * A WebSocket class. In Node it is given `{ headers: { Origin } }` as its
 * second argument, as Node's own and the `ws` package's take it.
 */
export type ChatSocketConstructor = new (url: string, options?: any) => ChatSocket;

/**
 * connectChat's options. Every optional one may be left out or given as
 * undefined (as a `Partial<>` or optional config carries it), with the same
 * meaning.
 */
export interface ChatOptions {
  /** The chatroom (website API `chatroom.id`). */
  chatroomId: number;
  /** The channel; also locates the chat's region. */
  channelId?: number | undefined;
  /**
   * The feeds to subscribe to; `chatChannels(chatroomId, channelId)` by
   * default. The first is taken for the chat feed: its subscribe resets the
   * reconnect backoff (with none listed, Kick accepting the connection does).
   * A feed listed twice is subscribed and reported once.
   */
  channels?: readonly string[] | undefined;
  /** An event on a feed. */
  onEvent(e: ChatEvent): void;
  /** The connection or its subscriptions changed. */
  onState?: ((s: ChatState) => void) | undefined;
  /** A connection, or an attempt at one, ended; another follows after `drop.waitMs`. */
  onDrop?: ((reason: string, drop: ChatDrop) => void) | undefined;
  /**
   * A callback above threw, or `now` gave a reading it cannot use. Default:
   * console.error. The connection carries on either way. Not called after
   * `close()`: what throws then goes to console.error.
   */
  onError?: ((error: unknown) => void) | undefined;
  /** The fetch to make Kick's requests with. Default: the global fetch. */
  fetch?: typeof fetch | undefined;
  /**
   * The WebSocket class, where the runtime has none (Node before 22: pass the
   * `ws` package's). Default: the global WebSocket.
   */
  WebSocket?: ChatSocketConstructor | undefined;
  /** Opens the socket yourself, instead of `WebSocket`. */
  createSocket?: ((url: string) => ChatSocket) | undefined;
  /** Kick's URLs to use instead; a key left out or undefined stays Kick's. */
  endpoints?: Endpoints | undefined;
  /**
   * The session's clock, ms, only ever going forward. Default:
   * `performance.now()`. A reading that is not a number from 0 to
   * `Number.MAX_SAFE_INTEGER` (or a throw) is reported to `onError` once,
   * and connectChat carries on with `performance.now()`.
   */
  now?: (() => number) | undefined;
  /**
   * How long a request, or the WebSocket handshake, may take, ms: above 0
   * and at most 2147483647 (setTimeout's limit; there is no "no timeout").
   * Default 10000. Out of range, or not a number: connectChat throws a
   * RangeError.
   */
  timeoutMs?: number | undefined;
}

/**
 * Connects to one channel's chat and keeps it up until `close()`: whatever
 * ends a connection, `onDrop` says why and how long connectChat waits before
 * the next (long after a `terminal` one). No callback fires after `close()`,
 * which may be called more than once, and from inside a callback. Throws at
 * once on a mistake in the options, or when the runtime has no WebSocket and
 * none is given.
 */
export function connectChat(options: ChatOptions): { close(): void };

export interface FetchAllFollowedOptions {
  /** The viewer's session token. Keep it secret, never log it. */
  session: string;
  /** Kick's URLs to use instead; a key left out or undefined stays Kick's. */
  endpoints?: Endpoints | undefined;
  /** The fetch to make Kick's requests with. Default: the global fetch. */
  fetch?: typeof fetch | undefined;
  /** Maximum number of pages to fetch before stopping. Default: 1000. */
  maxPages?: number | undefined;
  /** Abort signal to cancel the operation. */
  signal?: AbortSignal | undefined;
}

/**
 * Fetches every followed channel for the viewer session. Sequential requests (5 per page)
 * until all channels are retrieved.
 */
export function fetchAllFollowed(options: FetchAllFollowedOptions): Promise<FollowedChannel[]>;


/** What connectViewer needs; every optional one may be left out or undefined. */
export interface ViewerOptions {
  /**
   * The channel being watched. Each connection asks Kick which livestream it is
   * on (an offline channel is retried), and the client token is looked for here.
   */
  channelSlug: string;
  /** A client token you hold; skips the lookup, and the retry with a fresh one. */
  clientToken?: string;
  endpoints?: Endpoints;
  /** Called when the presence socket opens (true) or is lost (false). */
  onState?: (connected: boolean) => void;
  /** Why a connection was lost or not made; a reconnect follows. */
  onDrop?: (reason: string) => void;
  onError?: (error: unknown) => void;
  fetch?: typeof fetch;
  WebSocket?: ChatSocketConstructor;
  createSocket?: (url: string) => ChatSocket;
  /** Whole ms from a clock that only goes forward. Default performance.now(). */
  now?: () => number;
  /** Bounds each HTTP request. Default 10000. */
  timeoutMs?: number;
}

/**
 * Kick's presence client token, read out of the scripts a channel page loads.
 * Kept for the process; `refresh` looks again.
 */
export function discoverViewerClientToken(options: {
  channelSlug: string;
  endpoints?: Endpoints;
  fetch?: typeof fetch;
  refresh?: boolean;
  timeoutMs?: number;
}): Promise<string>;

/**
 * Keeps one viewer presence socket up for a stream being watched, until close().
 * This is what makes a player count as a viewer: one per stream a person is
 * actually watching, opened when playback starts and closed when it stops.
 */
export function connectViewer(options: ViewerOptions): { close(): void };
