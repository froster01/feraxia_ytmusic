import 'package:feraxia_ytmusic/src/ranges.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  const size = 1024 * 1024;
  const length = 5_000_000;

  Part? read(String? header, {int of = length, int part = size}) =>
      part0(header, of, part);

  test('no header means the file from its start, one part at a time', () {
    expect(read(null), (start: 0, end: size));
    expect(read('bytes=0-'), (start: 0, end: size));
  });

  test('an answer never carries more than one part', () {
    // A player that asks for everything still gets a part, and comes back.
    expect(read('bytes=0-4999999'), (start: 0, end: size));
    expect(read('bytes=100-'), (start: 100, end: 100 + size));
  });

  test('a short range is answered whole', () {
    expect(read('bytes=0-99'), (start: 0, end: 100));
    expect(read('bytes=64000-64099'), (start: 64000, end: 64100));
  });

  test('the end is included, as HTTP counts it', () {
    final part = read('bytes=10-19');
    expect(part, isNotNull);
    expect(part!.end - part.start, 10);
  });

  test('a range reaching past the file stops at the file', () {
    expect(read('bytes=4999990-6000000'), (start: 4999990, end: length));
  });

  test('a suffix range takes the last bytes', () {
    expect(read('bytes=-100'), (start: length - 100, end: length));
    // More than the file holds is the whole file, capped to one part.
    expect(read('bytes=-9999999'), (start: 0, end: size));
  });

  test('a range starting past the end is refused, not answered empty', () {
    expect(read('bytes=5000000-'), isNull);
    expect(read('bytes=6000000-6000100'), isNull);
  });

  test('a header that cannot be read is refused', () {
    expect(read('items=0-10'), isNull);
    expect(read('bytes=0'), isNull);
    expect(read('bytes=abc-def'), isNull);
    expect(read(''), isNull);
    // Several ranges at once are refused rather than half answered.
    expect(read('bytes=0-99,200-299'), isNull);
    expect(read('bytes=-'), isNull);
  });

  test('an empty file has nothing to answer with', () {
    expect(read('bytes=0-', of: 0), isNull);
    expect(read(null, of: 0), isNull);
  });
}

/// The function under test takes named arguments; this keeps the cases short.
Part? part0(String? header, int length, int partSize) =>
    part(header, length, partSize: partSize);
