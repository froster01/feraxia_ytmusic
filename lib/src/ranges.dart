/// Reading a `Range` header, ported from the desktop's `music/stream.rs` so a
/// phone answers a player exactly as the PC does.
library;

bool _digits(String text) {
  for (final unit in text.codeUnits) {
    if (unit < 0x30 || unit > 0x39) return false;
  }
  return true;
}

/// The bytes one answer carries, `start` included and `end` excluded.
typedef Part = ({int start, int end});

/// `null` when the header cannot be read, or when it starts past the end of the
/// file — which is a 416 and not an empty answer.
///
/// A missing header means the whole file from its start, because a player that
/// asks for no range still gets one part at a time.
Part? part(String? range, int length, {required int partSize}) {
  final header = range ?? 'bytes=0-';
  if (!header.startsWith('bytes=')) return null;
  final spec = header.substring('bytes='.length);
  final dash = spec.indexOf('-');
  if (dash < 0) return null;
  final from = spec.substring(0, dash);
  final last = spec.substring(dash + 1);
  // Several ranges in one header hold a comma, which is not a digit, so they
  // are refused rather than half answered.
  if (!_digits(from) || !_digits(last)) return null;

  final int start;
  int end;
  if (from.isEmpty) {
    // The last bytes of the file.
    final back = int.tryParse(last);
    if (back == null) return null;
    start = back >= length ? 0 : length - back;
    end = length;
  } else {
    final begin = int.tryParse(from);
    if (begin == null) return null;
    if (last.isEmpty) {
      end = length;
    } else {
      final until = int.tryParse(last);
      if (until == null) return null;
      end = until + 1;
    }
    start = begin;
    if (end > length) end = length;
  }
  if (start >= end) return null;
  final capped = start + partSize;
  return (start: start, end: end < capped ? end : capped);
}
