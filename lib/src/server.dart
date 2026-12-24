import 'dart:async';
import 'dart:io';
import 'dart:math';
import 'dart:typed_data';

import 'ranges.dart';
import 'rust/api/music.dart' as rust;

/// Hands a player an address it can open, without handing it the song's own.
///
/// The desktop app serves audio to its window over a private URI scheme. A
/// phone has no such scheme, so this does what the app's video player already
/// does for a relay ticket: a short-lived HTTP server on loopback, a random
/// path per song, and nothing else answered. The address of the file on
/// YouTube's side never leaves Rust.
class MusicServer {
  MusicServer._(this._server, this._partSize) {
    unawaited(_listen());
  }

  final HttpServer _server;
  final int _partSize;

  /// Random path to the song it stands for. A path is a secret: anything on
  /// the phone can reach loopback, so the path is what keeps another app from
  /// reading the audio.
  final _songs = <String, String>{};
  final _random = Random.secure();

  static Future<MusicServer> start() async {
    final server = await HttpServer.bind(InternetAddress.loopbackIPv4, 0);
    // The library tells us its own part size, so one number governs both ends.
    return MusicServer._(server, rust.partSize().toInt());
  }

  int get port => _server.port;

  /// The address for a song. Asking twice gives the same one, so a player that
  /// reopens a song does not leave a path behind it.
  Uri addressOf(String songId) {
    final known = _songs.entries
        .where((entry) => entry.value == songId)
        .map((entry) => entry.key);
    final path = known.isNotEmpty ? known.first : _token();
    _songs[path] = songId;
    return Uri.http('127.0.0.1:${_server.port}', '/$path');
  }

  /// Forgets every path. Closing a queue or signing out calls this, so an
  /// address kept by anything else stops answering.
  void clear() => _songs.clear();

  Future<void> close() async {
    _songs.clear();
    await _server.close(force: true);
  }

  String _token() {
    final bytes = Uint8List.fromList(
      List.generate(24, (_) => _random.nextInt(256)),
    );
    return bytes
        .map((byte) => byte.toRadixString(16).padLeft(2, '0'))
        .join();
  }

  Future<void> _listen() async {
    await for (final request in _server) {
      // Not awaited: a player opens the next part before the last one is done.
      unawaited(_answer(request).catchError((_) {}));
    }
  }

  Future<void> _answer(HttpRequest request) async {
    final response = request.response;
    try {
      if (request.method != 'GET' && request.method != 'HEAD') {
        response.statusCode = HttpStatus.methodNotAllowed;
        return;
      }
      // A page in a browser must not be able to reach this, and neither must
      // another app through a name that resolves to loopback.
      final host = request.headers.host;
      if (host != '127.0.0.1' || request.headers.value('origin') != null) {
        response.statusCode = HttpStatus.forbidden;
        return;
      }
      final path = request.uri.path.replaceFirst('/', '');
      final songId = _songs[path];
      if (songId == null) {
        response.statusCode = HttpStatus.notFound;
        return;
      }

      final file = await rust.open(id: songId);
      final length = file.length.toInt();
      final wanted = part(
        request.headers.value(HttpHeaders.rangeHeader),
        length,
        partSize: _partSize,
      );
      if (wanted == null) {
        response.statusCode = HttpStatus.requestedRangeNotSatisfiable;
        response.headers.set(HttpHeaders.contentRangeHeader, 'bytes */$length');
        return;
      }

      response.statusCode = HttpStatus.partialContent;
      response.headers
        ..contentType = ContentType.parse(file.mime)
        ..set(HttpHeaders.acceptRangesHeader, 'bytes')
        ..set(
          HttpHeaders.contentRangeHeader,
          'bytes ${wanted.start}-${wanted.end - 1}/$length',
        );
      response.headers.contentLength = wanted.end - wanted.start;
      if (request.method == 'HEAD') return;

      final bytes = await rust.read(
        id: songId,
        start: BigInt.from(wanted.start),
        end: BigInt.from(wanted.end),
      );
      response.add(bytes);
    } on Object {
      // The player is mid-request, so it learns of a refusal as a failed read
      // rather than as a message. The message belongs to whoever called `open`.
      try {
        response.statusCode = HttpStatus.badGateway;
      } on Object {
        // The headers were already sent.
      }
    } finally {
      await response.close().catchError((_) {});
    }
  }
}
