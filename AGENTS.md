# feraxia_ytmusic

A Flutter plugin that carries the desktop app's music client to Android. Rust
under `rust/`, Dart under `lib/`, Android packaging in Groovy. It is a library:
it is packaged inside the Feraxia APK and is never installed on its own.

## Before editing

Identify the repository and branch, and check `list_projects`, `index_status`
and `check_index_coverage` before relying on Codebase MCP. Read local source
for anything the remote index is missing.

Read the [README](README.md) first. Then read the thing this is a port of:
`feraxia/src-tauri/src/music/` in the desktop repository. `lib.rs`, `model.rs`,
`timed.rs` and `source.rs` exist to stay diffable against it, so a change to the
behaviour of either belongs in both, and a change that makes them harder to
compare needs a reason written down.

## Rules

- **The bridge stays thin.** `rust/src/api/music.rs` is the only thing Dart can
  reach. The catalogue leaves as JSON in `model.rs` shapes; do not invent a
  second wire format, and do not mirror the models as bridge structs.
- **An address never crosses the bridge.** Dart learns a song's id and a
  loopback path, never where the audio comes from. The same holds for logs.
- **A refusal is in the member's words.** `explain` in `lib.rs` owns them.
  Never let a parser name, a URL or a status code reach a person.
- **One client, one runtime, for the process.** `YtMusic::new()` keeps the pace
  YouTube Music allows, and a second client would lose it. The Tokio runtime is
  created once because `flutter_rust_bridge` runs these calls on threads that
  are not a runtime at all.
- **Certificate roots are compiled in**, because Android has none to read. Do
  not "fix" this back to native roots.
- Ship every ABI the app's APK carries: arm64-v8a, armeabi-v7a and x86_64.
  Shipping arm64 alone made music fail to load on an emulator with nothing to
  say why. Measure the libraries after anything that adds a dependency and
  record the numbers in the README.
- The version is written in `pubspec.yaml` and again in `android/build.gradle`,
  and the archive name is built from it. They have to agree, or the task looks
  for an archive nobody wrote.
- Never commit a built library or an archive. They are release assets.
- Keep comments short and explain only what is not obvious from the code.

## Checks

```powershell
cd rust; cargo clippy --all-targets; cargo test
cd rust; cargo test -- --ignored      # reaches YouTube Music; run before a release
flutter analyze; flutter test
./tool/build-android.ps1              # must still cross-compile
```

Run `flutter_rust_bridge_codegen generate` after touching `rust/src/api`, and
commit what it writes. It injects `mod frb_generated;` at the top of `lib.rs`,
above the module documentation, where it does not compile — move it below.

The live tests are the only proof that YouTube Music has not changed shape
underneath the crate. Run them before releasing, and when one fails, fix
`ytmusic` rather than this.
