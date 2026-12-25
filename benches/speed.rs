use std::hint::black_box;
use std::time::{Duration, Instant};

use runicode::charset::{CaseMode, CharSet};
use runicode::{
    MAX_UNICODE, PropKind, bidi_class, decompose, general_category, grapheme_break, idna, is_nfc,
    joining_type, lookup_property_name, nfc, property_ranges, script, script_extensions,
};

const RUNS: usize = 30;

const RUN: Duration = Duration::from_millis(5);

const ASCII: &str = "The quick brown fox jumps over the lazy dog. ";
const LATIN: &str = "Vi\u{1ec7}t Nam, gar\u{e7}on, \u{fc}ber, \u{17c}\u{f3}\u{142}w. ";
const JAPANESE: &str =
    "\u{6771}\u{4eac}\u{306f}\u{65e5}\u{672c}\u{306e}\u{9996}\u{90fd}\u{3067}\u{3059}\u{3002}";
const KOREAN: &str = "\u{d55c}\u{ad6d}\u{c5b4} \u{ad50}\u{c721}\u{bd80}. ";

fn time(call: &dyn Fn()) -> f64 {
    let once = {
        let start = Instant::now();
        call();
        start.elapsed().max(Duration::from_nanos(20))
    };
    let repeats = (RUN.as_nanos() / once.as_nanos()).clamp(1, 1 << 20) as u32;
    (0..RUNS)
        .map(|_| {
            let start = Instant::now();
            for _ in 0..repeats {
                call();
            }
            start.elapsed()
        })
        .min()
        .map_or(0.0, |least| least.as_secs_f64() * 1e9 / f64::from(repeats))
}

fn row(name: &str, items: usize, call: &dyn Fn()) {
    println!("| {name} | {:.2} |", time(call) / f64::from(items as u32));
}

fn lookup<T>(name: &str, points: &[u32], find: impl Fn(u32) -> T) {
    row(&format!("`{name}`, a code point"), points.len(), &|| {
        for &c in black_box(points) {
            black_box(find(c));
        }
    });
}

fn decomposed(text: &str) -> String {
    text.chars()
        .flat_map(|c| {
            decompose(u32::from(c))
                .map_or_else(|| vec![u32::from(c)], |parts| parts.as_slice().to_vec())
        })
        .filter_map(char::from_u32)
        .collect()
}

fn main() {
    println!("| Row | ns |");
    println!("| --- | ---: |");

    let mixed = [ASCII, LATIN, JAPANESE, KOREAN].concat().repeat(8);
    let points: Vec<u32> = mixed.chars().map(u32::from).collect();
    lookup("general_category", &points, general_category);
    lookup("script", &points, script);
    lookup("script_extensions", &points, script_extensions);
    lookup("grapheme_break", &points, grapheme_break);
    lookup("bidi_class", &points, bidi_class);
    lookup("joining_type", &points, joining_type);
    lookup("idna", &points, idna);
    lookup("decompose", &points, decompose);

    for (name, text) in [
        ("ASCII", ASCII),
        ("Latin", LATIN),
        ("Japanese", JAPANESE),
        ("Korean", KOREAN),
    ] {
        let text = text.repeat(64);
        let parts = decomposed(&text);
        row(&format!("`is_nfc`, a byte of {name}"), text.len(), &|| {
            black_box(is_nfc(black_box(&text)));
        });
        row(&format!("`nfc`, a byte of {name}"), text.len(), &|| {
            black_box(nfc(black_box(&text)));
        });
        if parts != text {
            row(
                &format!("`nfc`, a byte of decomposed {name}"),
                parts.len(),
                &|| {
                    black_box(nfc(black_box(&parts)));
                },
            );
        }
    }

    row("`lookup_property_name`", 1, &|| {
        black_box(lookup_property_name(black_box(b"greek")));
    });
    row("`property_ranges` of `Word`", 1, &|| {
        black_box(property_ranges(black_box(PropKind::Word), 0));
    });
    let word = CharSet::from_ranges(property_ranges(PropKind::Word, 0));
    let space = CharSet::from_ranges(property_ranges(PropKind::Space, 0));
    let mode = CaseMode {
        unicode: true,
        restrict: false,
        turkish: false,
        max: MAX_UNICODE,
    };
    row("`CharSet::union`", 1, &|| {
        black_box(black_box(&word).union(black_box(&space)));
    });
    row("`CharSet::negate`", 1, &|| {
        black_box(black_box(&word).negate(MAX_UNICODE));
    });
    row("`CharSet::case_closure`", 1, &|| {
        black_box(black_box(&word).case_closure(mode));
    });
}
