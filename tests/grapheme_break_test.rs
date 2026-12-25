use runicode::{GB_EXT_PICT, GB_EXTEND, GB_RI, GB_TABLE, GB_ZWJ, grapheme_break};

const UNICODE_TESTS: &str = include_str!("GraphemeBreakTest.txt");

struct Line {
    classes: Vec<u8>,
    joined: Vec<bool>,
    rules: Vec<String>,
}

fn lines() -> Vec<Line> {
    UNICODE_TESTS
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let (body, comment) = line.split_once('#').unwrap();
            let marks: Vec<&str> = body.split_whitespace().collect();
            Line {
                classes: marks
                    .iter()
                    .filter_map(|mark| u32::from_str_radix(mark, 16).ok())
                    .map(grapheme_break)
                    .collect(),
                joined: marks
                    .iter()
                    .filter(|mark| matches!(**mark, "\u{f7}" | "\u{d7}"))
                    .map(|mark| *mark == "\u{d7}")
                    .collect(),
                rules: comment
                    .split_whitespace()
                    .filter_map(|word| word.strip_prefix('[')?.strip_suffix(']'))
                    .map(String::from)
                    .collect(),
            }
        })
        .collect()
}

fn follows_a_pictograph(before_joiner: &[u8]) -> bool {
    before_joiner
        .iter()
        .rev()
        .find(|class| **class != GB_EXTEND)
        .is_some_and(|class| *class == GB_EXT_PICT)
}

fn ends_in_a_whole_flag(classes: &[u8]) -> bool {
    classes
        .iter()
        .rev()
        .take_while(|class| **class == GB_RI)
        .count()
        .is_multiple_of(2)
}

fn is_joined(before: &[u8], right: u8) -> bool {
    let (left, earlier) = before.split_last().unwrap();
    GB_TABLE[usize::from(*left)] & (1 << right) != 0
        && !(*left == GB_ZWJ && right == GB_EXT_PICT && !follows_a_pictograph(earlier))
        && !(*left == GB_RI && right == GB_RI && ends_in_a_whole_flag(before))
}

#[test]
fn every_line_of_the_unicode_file_is_read() {
    let lines = lines();
    assert_eq!(lines.len(), 766);
    for line in lines {
        assert_eq!(line.joined.len(), line.classes.len() + 1);
        assert_eq!(line.rules.len(), line.classes.len() + 1);
    }
}

#[test]
fn boundaries_of_the_unicode_file_follow_the_table() {
    for (number, line) in lines().iter().enumerate() {
        for at in 1..line.classes.len() {
            if line.rules[at] != "9.3" {
                assert_eq!(
                    is_joined(&line.classes[..at], line.classes[at]),
                    line.joined[at],
                    "test {number}, boundary {at}, rule {}",
                    line.rules[at]
                );
            }
        }
    }
}

#[test]
fn table_leaves_out_the_indic_conjuncts_of_rule_gb9c() {
    for line in lines() {
        for at in 1..line.classes.len() {
            if line.rules[at] == "9.3" {
                assert!(line.joined[at]);
                assert!(!is_joined(&line.classes[..at], line.classes[at]));
            }
        }
    }
}
