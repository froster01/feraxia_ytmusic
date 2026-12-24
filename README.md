# feraxia_ytmusic

YouTube Music for Feraxia on Android: the catalogue, lyrics and audio the
desktop app already has, behind a Dart bridge.

This is a **library, not an app**. Its native part is packaged inside the
Feraxia APK the way `media_kit` and `geolocator` already are. Nothing extra is
installed on a phone and there is no second icon.

It exists as its own repository because `feraxia-android` keeps no native code
of its own, for the same reason [`ytmusic`](https://crates.io/crates/ytmusic) is
a crate rather than a folder inside the desktop app.

## What is inside

| | |
| --- | --- |
| `rust/src/lib.rs` | The desktop's `src-tauri/src/music/mod.rs` with Tauri taken out. Keep the two diffable: a change to either belongs in both. |
| `rust/src/model.rs` | Copied from the desktop, unchanged. The shapes `src/features/music/types.ts` reads. |
| `rust/src/timed.rs` | Copied from the desktop, unchanged. Times for lyrics that arrive without them, from LRCLIB. |
| `rust/src/source.rs` | The desktop's `stream.rs` without its URI scheme. Opens a song and hands out one part at a time. |
| `rust/src/api/music.rs` | The only thing Dart can reach. |
| `lib/feraxia_ytmusic.dart` | `YtMusic`, the whole catalogue. |
| `lib/src/server.dart` | `MusicServer`, a loopback address a player can open. |
| `lib/src/ranges.dart` | Reading a `Range` header, ported from `stream.rs`. |

The catalogue crosses to Dart as JSON, in the shapes the desktop renderer
already reads, so one wire format serves both apps and the models are written
once. Audio does not cross as a link: Dart asks for byte ranges and the song's
address on YouTube's side stays in Rust, as it stays in the desktop process.

A refusal arrives as an exception carrying the words meant for the person
holding the phone — "Couldn't reach YouTube Music", "This song can't be
played: …" — never an address or a parser name.

## Using it

```dart
await YtMusic.ready();

final found = await YtMusic.search('sheila on 7', SearchKind.songs);
final id = (found['items']! as List).first['id'] as String;

// Ask first, so a song that cannot play says why before the silence starts.
final file = await YtMusic.open(id);

final server = await MusicServer.start();
await player.open(Media(server.addressOf(id).toString()));
```

`MusicServer` binds to loopback on a port the system picks and answers one
random path per song. The path is the secret: anything on the phone can reach
loopback, so the path is what keeps another app from reading the audio. Call
`clear()` when a queue closes and `YtMusic.forget()` on sign-out.

## Building

```powershell
# Once
rustup target add aarch64-linux-android
cargo install cargo-ndk flutter_rust_bridge_codegen --locked

# After changing anything under rust/src/api
flutter_rust_bridge_codegen generate

# The libraries the APK carries
./tool/build-android.ps1
```

`android/CMakeLists.txt` compiles nothing. It unpacks the archive
`tool/build-android.ps1` writes, and only when there is none does it reach for
the matching GitHub release — so a local build is never silently replaced by a
published one, and an app building against this plugin needs neither Rust nor
an NDK.

Checks:

```powershell
cd rust; cargo clippy --all-targets; cargo test        # offline
cd rust; cargo test -- --ignored                       # reaches YouTube Music
flutter analyze; flutter test
```

## Two things that differ from the desktop

- **Certificate roots are compiled in.** Android carries no certificate
  directory rustls can read, so this builds `ytmusic` and `reqwest` with
  `rustls-tls-webpki-roots` where the desktop keeps the machine's own roots.
  This is the only divergence in the client's configuration, and it is the one
  that would otherwise fail on a phone and nowhere else.
- **Size.** One arm64 library is 3.25 MB on disk and about 1.55 MB compressed
  in the APK. Only `arm64-v8a` ships; `tool/build-android.ps1 -All` adds the
  others for an emulator.

## Licence

Apache-2.0, matching `ytmusic`.
