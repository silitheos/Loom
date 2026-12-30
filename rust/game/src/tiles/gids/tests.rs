#![forbid(unsafe_code)]

use super::{MAX_CELLS, base64, decode_gids, decode_gids_into, encode_gids};

fn check(text: &str, count: usize, expected: Option<&[u32]>) {
    assert_eq!(decode_gids(text, count).as_deref(), expected);
    if count <= MAX_CELLS {
        let mut output = vec![u32::MAX; count];
        assert_eq!(decode_gids_into(text.as_bytes(), &mut output), expected.is_some());
        if let Some(gids) = expected {
            assert_eq!(output, gids);
        }
    }
}

#[test]
fn only_the_exact_map_and_count_match() {
    check("", 0, Some(&[]));
    check("AgEBAgMD", 6, Some(&[1, 1, 2, 3, 3, 3]));
    for count in [isize::MIN as usize, usize::MAX, 0, 5, 7, MAX_CELLS, MAX_CELLS + 1, isize::MAX as usize] {
        check("AgEBAgMD", count, None);
    }
    check(&"A".repeat(1 << 22), 1, None);
}

#[test]
fn loose_base64_is_not_canonical() {
    check("AQc=", 1, Some(&[7]));
    for loose in ["AQd=", "AQc=="] {
        check(loose, 1, None);
    }
    check("AQd=", 2, None);
}

#[test]
fn the_largest_map_round_trips() {
    let gids: Vec<_> = (0..MAX_CELLS as u32).map(|i| i.wrapping_mul(2_654_435_761)).collect();
    check(&encode_gids(&gids), gids.len(), Some(&gids));
}

#[test]
fn maps_round_trip_concurrently() {
    std::thread::scope(|scope| {
        for start in 0..4 {
            scope.spawn(move || {
                for index in (start..200).step_by(4) {
                    let gids: Vec<_> = (0..500).map(|i| i / (index % 9 + 1) + index).collect();
                    check(&encode_gids(&gids), gids.len(), Some(&gids));
                }
            });
        }
    });
}

#[test]
fn runs_must_fit_the_map_and_the_gid_range() {
    check(&base64(&[2, 255, 255, 255, 255, 15]), 2, Some(&[u32::MAX; 2]));
    check(&base64(&[1, 0, 2, 12]), 3, Some(&[0, 12, 12]));
    check(&base64(&[1, 255, 255, 255, 255, 15, 2, 0, 1, 128, 1]), 4, Some(&[u32::MAX, 0, 0, 128]));
    check(&base64(&[1, 7, 1, 128]), 2, None);
    for bytes in [&[][..], &[0, 1], &[2, 1], &[1, 128], &[1, 128, 128, 128, 128, 16], &[1, 3, 1, 4], &[1, 0, 0]] {
        check(&base64(bytes), 1, None);
    }
    check("AAA=", isize::MAX as usize, None);
}

#[test]
fn short_payloads_keep_their_runs() {
    for runs in 1..=10 {
        let bytes: Vec<_> = (1..=runs).flat_map(|gid| [2, gid]).collect();
        let gids: Vec<_> = (1..=runs).flat_map(|gid| [u32::from(gid); 2]).collect();
        check(&base64(&bytes), gids.len(), Some(&gids));
    }
}
