/// Kick answered with an error, or a call could not be made.
class KickException implements Exception {
  /// `status`, `shape`, `json`, `invalid`, `webhook`, `call` or `panic`.
  final String kind;

  /// Kick's HTTP status, for `status`.
  final int? status;
  final String message;

  KickException(this.kind, this.status, this.message);

  @override
  String toString() => 'KickException($kind${status == null ? '' : ' $status'}): $message';
}
