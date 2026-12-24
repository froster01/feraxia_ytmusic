/// YouTube Music for Feraxia on Android.
///
/// The catalogue arrives as decoded JSON in the shapes the desktop app's
/// renderer already reads, so one wire format serves both and the models can be
/// written once. Audio never arrives as a link: [MusicServer] hands a player a
/// loopback address and the song's own address stays inside the library.
library;

import 'dart:convert';

import 'src/rust/api/music.dart' as rust;
import 'src/rust/frb_generated.dart';

export 'src/rust/api/music.dart' show AudioFile, SearchKind;
export 'src/server.dart' show MusicServer;

/// Everything the library can be asked for.
///
/// A refusal is thrown, carrying the words meant for the person holding the
/// phone — "Couldn't reach YouTube Music", "This song can't be played: …" —
/// never an address or a parser name.
abstract final class YtMusic {
  /// Loads the native library. Everything else waits on this having happened.
  ///
  /// Safe to call more than once, and from more than one place at once: the
  /// first call is remembered and the rest wait on it. `RustLib.init()` is
  /// not safe that way — a second call throws "Should not initialize
  /// flutter_rust_bridge twice" — and an app with a player and a catalogue
  /// has two honest reasons to ask for the library, which is exactly how that
  /// was found.
  static Future<void>? _loading;
  static Future<void> ready() => _loading ??= _load();

  static Future<void> _load() async {
    try {
      await RustLib.init();
    } on StateError {
      // Already up: a hot restart keeps the native side and loses this flag.
    }
  }

  static Map<String, Object?> _object(String text) =>
      jsonDecode(text) as Map<String, Object?>;

  /// Shelves for somebody with no account, and the token for the next page.
  static Future<Map<String, Object?>> home({String? next}) async =>
      _object(await rust.home(next: next));

  /// What a shelf's "more" opens.
  static Future<Map<String, Object?>> browse({
    required String browseId,
    String? params,
  }) async => _object(await rust.browse(browseId: browseId, params: params));

  static Future<Map<String, Object?>> browseNext(String next) async =>
      _object(await rust.browseNext(next: next));

  /// The moods and genres of the Search page.
  static Future<Map<String, Object?>> moods() async =>
      _object(await rust.moods());

  /// The artists played most in the country of this connection.
  static Future<Map<String, Object?>> topArtists() async =>
      _object(await rust.topArtists());

  /// Every kind of result for one query, as the first page of Search shows it.
  static Future<Map<String, Object?>> searchAll(String query) async =>
      _object(await rust.searchAll(query: query));

  static Future<Map<String, Object?>> search(
    String query,
    rust.SearchKind kind, {
    String? next,
  }) async => _object(await rust.search(query: query, kind: kind, next: next));

  static Future<Map<String, Object?>> album(String id) async =>
      _object(await rust.album(id: id));

  static Future<Map<String, Object?>> artist(String id) async =>
      _object(await rust.artist(id: id));

  /// An album or a playlist. A generated mix arrives as its queue, since it has
  /// no page of its own.
  static Future<Map<String, Object?>> playlist(String id) async =>
      _object(await rust.playlist(id: id));

  static Future<Map<String, Object?>> playlistNext(String next) async =>
      _object(await rust.playlistNext(next: next));

  /// Songs that go with one song. The first row is the song itself.
  static Future<Map<String, Object?>> radio(String id, {String? next}) async =>
      _object(await rust.radio(id: id, next: next));

  /// `null` when YouTube Music and LRCLIB both have nothing. The title, the
  /// artist and the length are what finds times for words that arrive without
  /// them.
  static Future<Map<String, Object?>?> lyrics({
    required String id,
    required String title,
    required String artist,
    double? duration,
  }) async {
    final found = await rust.lyrics(
      id: id,
      title: title,
      artist: artist,
      duration: duration,
    );
    final value = jsonDecode(found);
    return value == null ? null : value as Map<String, Object?>;
  }

  /// Finds a song's audio before a player asks for it, so a refusal has a
  /// reason to show and arrives before the silence does. Opening the same song
  /// again costs nothing.
  static Future<rust.AudioFile> open(String id) => rust.open(id: id);

  /// Drops every open song. Call it on sign-out, so nothing of the last viewer
  /// is left to read.
  static Future<void> forget() => rust.forget();
}
