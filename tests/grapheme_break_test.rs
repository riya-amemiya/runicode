use runicode::{GraphemeBreak, grapheme_break, grapheme_joins};

const UNICODE_TESTS: &str = include_str!("GraphemeBreakTest.txt");

struct Line {
    classes: Vec<GraphemeBreak>,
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

fn follows_a_pictograph(before_joiner: &[GraphemeBreak]) -> bool {
    before_joiner
        .iter()
        .rev()
        .find(|class| **class != GraphemeBreak::Extend)
        .is_some_and(|class| *class == GraphemeBreak::ExtendedPictographic)
}

fn ends_in_a_whole_flag(classes: &[GraphemeBreak]) -> bool {
    classes
        .iter()
        .rev()
        .take_while(|class| **class == GraphemeBreak::RegionalIndicator)
        .count()
        .is_multiple_of(2)
}

fn is_joined(before: &[GraphemeBreak], right: GraphemeBreak) -> bool {
    let (left, earlier) = before.split_last().unwrap();
    grapheme_joins(*left, right)
        && match (left, right) {
            (GraphemeBreak::Zwj, GraphemeBreak::ExtendedPictographic) => {
                follows_a_pictograph(earlier)
            }
            (GraphemeBreak::RegionalIndicator, GraphemeBreak::RegionalIndicator) => {
                !ends_in_a_whole_flag(before)
            }
            _ => true,
        }
}

#[test]
fn every_line_of_the_unicode_file_is_read() {
    let lines = lines();
    assert_eq!(lines.len(), 853);
    for line in lines {
        assert_eq!(line.joined.len(), line.classes.len() + 1);
        assert_eq!(line.rules.len(), line.classes.len() + 1);
    }
}

#[test]
fn boundaries_of_the_unicode_file_follow_grapheme_joins() {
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
fn grapheme_joins_leaves_out_the_indic_conjuncts_of_rule_gb9c() {
    for line in lines() {
        for at in 1..line.classes.len() {
            if line.rules[at] == "9.3" {
                assert!(line.joined[at]);
                assert!(!is_joined(&line.classes[..at], line.classes[at]));
            }
        }
    }
}
