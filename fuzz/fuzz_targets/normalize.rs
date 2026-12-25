#![no_main]

use libfuzzer_sys::fuzz_target;
use runicode::{decompose, is_nfc, nfc};

fn decomposed(text: &str) -> String {
    text.chars()
        .flat_map(|c| {
            decompose(u32::from(c))
                .map_or_else(|| vec![u32::from(c)], |parts| parts.as_slice().to_vec())
        })
        .map(|c| char::from_u32(c).expect("a decomposition holds characters"))
        .collect()
}

fuzz_target!(|bytes: &[u8]| {
    let text = String::from_utf8_lossy(bytes);
    let composed = nfc(&text);
    assert_eq!(is_nfc(&text), composed == text);
    assert!(is_nfc(&composed));
    assert_eq!(nfc(&decomposed(&text)), composed);

    let half = text.chars().count() / 2;
    let head: String = text.chars().take(half).collect();
    let tail: String = text.chars().skip(half).collect();
    assert_eq!(nfc(&(nfc(&head) + &nfc(&tail))), composed);
});
