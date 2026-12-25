//! Integration tests for packing payloads whose Huffman trees are hard to fit
//! into the format's table.

use fedit_compress;

/// Packs a payload and checks that it unpacks to the same bytes.
fn check_roundtrip(name: &str, payload: &[u8]) {
  let packed = fedit_compress::repack(&[], payload)
    .unwrap_or_else(|error| panic!("{name}: {error}"));
  let unpacked = fedit_compress::unpack(&packed)
    .unwrap_or_else(|error| panic!("{name}: {error}"));
  assert!(unpacked.payload == payload, "{name}: payload changed");
}

/// Builds a payload that holds each byte value the given number of times.
fn payload_with(counts: impl IntoIterator<Item = usize>) -> Vec<u8> {
  (0..=u8::MAX)
    .zip(counts)
    .flat_map(|(byte, count)| std::iter::repeat_n(byte, count))
    .collect()
}

/// Equal counts give the widest trees there are.
#[test]
fn packs_any_number_of_equally_common_bytes() {
  for values in 0..=256 {
    let payload = payload_with(std::iter::repeat_n(3, values));
    check_roundtrip(&format!("{values} values"), &payload);
  }
}

/// Counts that double give the deepest trees.
#[test]
fn packs_very_uneven_counts() {
  for common in 0..14 {
    let counts = (0..256).map(|value| 1 << (value % (common + 1)));
    check_roundtrip(&format!("doubling {common} times"), &payload_with(counts));
  }
}

#[test]
fn packs_random_counts() {
  let mut state = 0x9E37_79B9_7F4A_7C15_u64;
  let mut random = move || {
    state ^= state << 13;
    state ^= state >> 7;
    state ^= state << 17;
    state
  };
  for round in 0..500 {
    let spread = round % 12;
    let counts: Vec<_> = (0..256)
      .map(|_| {
        let most = 1 << (random() % (spread + 1));
        usize::try_from(random() % (most + 1)).expect("small count")
      })
      .collect();
    check_roundtrip(&format!("round {round}"), &payload_with(counts));
  }
}

#[test]
fn refuses_a_payload_too_long_to_record() {
  let packed = fedit_compress::repack(&[], &vec![0; 1 << 24]);
  assert!(
    matches!(
      packed,
      Err(fedit_compress::Error::PayloadTooLong { len: 0x0100_0000 })
    ),
    "one byte more than the length field holds"
  );
}
