// WebAssembly backend over dart:js_interop, speaking the same JSON-envelope
// dispatch protocol as native.dart (crates/kicksdk-wasm).
library;

import 'dart:async';
import 'dart:convert';
import 'dart:js_interop';
import 'dart:js_interop_unsafe';

import 'exception.dart';

export 'exception.dart' show KickException;

/// The ABI this package was written against.
const abiVersion = 1;

/// Maximum milliseconds a `Duration` holds safely in JavaScript (`(2^53 - 1) ~/ 1000`).
const maxDurationMs = 9007199254740;

_WasmApi? _wasm;
Future<void>? _loading;

extension type _WasmModule._(JSObject _) implements JSObject {
  @JS('default')
  external JSFunction? get initFn;
  external JSFunction? get dispatchAbiVersion;
  external JSFunction? get dispatchCall;
  @JS('DispatchSession')
  external JSFunction? get dispatchSessionCtor;
}

final class _WasmApi {
  final JSFunction _call;
  final JSFunction _sessionCtor;

  _WasmApi(this._call, this._sessionCtor);

  String dispatchCall(String name, String argsJson) =>
      (_call.callAsFunction(null, name.toJS, argsJson.toJS) as JSString).toDart;

  JSObject newSession(String channelsJson) => _sessionCtor.callAsConstructor<JSObject>(channelsJson.toJS);
}

/// Loads and initializes `kicksdk-wasm` (`kicksdk.js` + `kicksdk_bg.wasm`).
///
/// Pass the ES module URL in [moduleOrUrl] (default `'./kicksdk/kicksdk.js'`),
/// or an already-imported JS module object. [wasmModuleOrUrl] optionally
/// overrides where `kicksdk_bg.wasm` is fetched from (or passes bytes / a
/// `Response` / a compiled `WebAssembly.Module`); when omitted, `kicksdk.js`
/// loads `kicksdk_bg.wasm` beside itself.
///
/// Safe to call more than once; after a failure, the next call tries again.
Future<void> init([Object? moduleOrUrl, Object? wasmModuleOrUrl]) {
  final pending = _loading;
  if (pending != null) return pending;
  late final Future<void> loading;
  loading = _init(moduleOrUrl, wasmModuleOrUrl).catchError((Object e) {
    if (identical(_loading, loading)) _loading = null;
    throw e;
  });
  return _loading = loading;
}

Future<void> _init(Object? moduleOrUrl, Object? wasmModuleOrUrl) async {
  final _WasmModule mod;
  switch (moduleOrUrl) {
    case null:
      mod = _WasmModule._(await importModule('./kicksdk/kicksdk.js'.toJS).toDart);
    case String url:
      mod = _WasmModule._(await importModule(url.toJS).toDart);
    case Uri url:
      mod = _WasmModule._(await importModule(url.toString().toJS).toDart);
    case final JSObject obj:
      mod = _WasmModule._(obj);
    default:
      throw ArgumentError.value(moduleOrUrl, 'moduleOrUrl', 'expected a URL String, Uri, or JS module object');
  }

  final initFn = mod.initFn;
  if (initFn == null) {
    throw StateError('kicksdk: JS module has no default wasm init export');
  }
  final JSPromise<JSAny?> ready;
  if (wasmModuleOrUrl == null) {
    ready = initFn.callAsFunction(null) as JSPromise<JSAny?>;
  } else {
    final arg = switch (wasmModuleOrUrl) {
      Uri u => u.toString().toJS,
      String s => s.toJS,
      _ => wasmModuleOrUrl.jsify(),
    };
    final opts = JSObject()..['module_or_path'] = arg;
    ready = initFn.callAsFunction(null, opts) as JSPromise<JSAny?>;
  }
  await ready.toDart;

  final abiFn = mod.dispatchAbiVersion;
  final callFn = mod.dispatchCall;
  final sessionCtor = mod.dispatchSessionCtor;
  if (abiFn == null || callFn == null || sessionCtor == null) {
    throw StateError('kicksdk: JS module is missing dispatch exports (needs kicksdk-wasm with dispatch)');
  }
  final found = (abiFn.callAsFunction(null) as JSNumber).toDartInt;
  if (found != abiVersion) {
    throw StateError('kicksdk: wasm module has ABI $found, this package wants $abiVersion');
  }
  _wasm = _WasmApi(callFn, sessionCtor);
}

Object? _open(String out) {
  final envelope = jsonDecode(out) as Map<String, dynamic>;
  if (envelope.containsKey('ok')) return envelope['ok'];
  final e = envelope['error'] as Map<String, dynamic>;
  throw KickException(e['kind'] as String, (e['status'] as num?)?.toInt(), e['message'] as String);
}

/// Calls one core function by name (see `kicksdk::dispatch`).
Object? call(String name, [Map<String, Object?> args = const {}]) {
  final wasm = _wasm;
  if (wasm == null) {
    throw StateError('kicksdk: call init() before using kicksdk on the web');
  }
  return _open(wasm.dispatchCall(name, jsonEncode(args)));
}

/// A realtime session in WASM, freed when [close]d.
class NativeSession {
  JSObject? _session;

  NativeSession(List<String> channels) {
    final wasm = _wasm;
    if (wasm == null) {
      throw StateError('kicksdk: call init() before using kicksdk on the web');
    }
    try {
      _session = wasm.newSession(jsonEncode(channels));
    } catch (_) {
      throw ArgumentError.value(channels, 'channels');
    }
  }

  Object? call(String method, [Map<String, Object?> args = const {}]) {
    final s = _session;
    if (s == null) throw StateError('kicksdk: session closed');
    return _open(s.callMethodVarArgs<JSString>('call'.toJS, [method.toJS, jsonEncode(args).toJS]).toDart);
  }

  void close() {
    final s = _session;
    if (s == null) return;
    _session = null;
    s.callMethod<JSAny?>('free'.toJS);
  }
}
