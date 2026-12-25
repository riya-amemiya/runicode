use crate::source::{aliases, code_point, code_points, loose, missing, rows};
use crate::tables::{intern, ranges};
use crate::write::{Output, hex, slice};

#[test]
fn rows_split_a_range_from_its_fields_and_drop_comments() {
    let rows = rows("# head\n\n0041..005A ; Lu # letters\n00AA;Lo\n").unwrap();
    let found: Vec<_> = rows
        .iter()
        .map(|r| (r.first, r.last, r.fields.clone()))
        .collect();
    assert_eq!(
        found,
        vec![(0x41, 0x5a, vec!["Lu"]), (0xaa, 0xaa, vec!["Lo"])]
    );
}

#[test]
fn rows_refuse_a_reversed_range() {
    assert!(rows("005A..0041 ; Lu").is_err());
}

#[test]
fn rows_refuse_a_line_without_a_code_point() {
    assert!(rows("Lu ; 0041").is_err());
}

#[test]
fn a_row_tells_a_field_that_it_lacks() {
    let rows = rows("0041 ; Lu").unwrap();
    assert_eq!(rows[0].field(0), Ok("Lu"));
    assert!(rows[0].field(1).is_err());
}

#[test]
fn a_row_fills_every_value_of_its_range() {
    let mut values = [0; 6];
    rows("0002..0004 ; x").unwrap()[0].fill(&mut values, 7);
    assert_eq!(values, [0, 0, 7, 7, 7, 0]);
}

#[test]
fn missing_reads_only_the_default_lines() {
    let text = "# @missing: 0590..05FF; Right_To_Left\n# note\n0041 ; L\n";
    let rows = missing(text).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!((rows[0].first, rows[0].last), (0x590, 0x5ff));
    assert_eq!(rows[0].field(0), Ok("Right_To_Left"));
}

#[test]
fn code_point_takes_hexadecimal_up_to_the_last_code_point() {
    assert_eq!(code_point("10FFFF"), Ok(0x10_ffff));
    assert!(code_point("110000").is_err());
    assert!(code_point("").is_err());
}

#[test]
fn code_points_split_at_spaces() {
    assert_eq!(code_points("0031 2044 0032"), Ok(vec![0x31, 0x2044, 0x32]));
    assert_eq!(code_points(""), Ok(Vec::new()));
}

#[test]
fn aliases_keep_every_name_of_a_line() {
    assert_eq!(
        aliases("# head\nsc ; Copt ; Coptic ; Qaac\n"),
        vec![vec!["sc", "Copt", "Coptic", "Qaac"]]
    );
}

#[test]
fn loose_drops_case_spaces_hyphens_and_underscores() {
    assert_eq!(loose("White_Space"), "whitespace");
    assert_eq!(loose("Phags-Pa x"), "phagspax");
}

#[test]
fn ranges_join_equal_neighbors() {
    let found: Vec<_> = ranges(&[1, 1, 2, 1]).collect();
    assert_eq!(found, vec![(0, 1, 1), (2, 2, 2), (3, 3, 1)]);
}

#[test]
fn ranges_of_no_values_are_empty() {
    assert_eq!(ranges::<u8>(&[]).count(), 0);
}

#[test]
fn intern_returns_the_index_of_an_equal_item() {
    let mut items = vec!["a"];
    assert_eq!(intern(&mut items, "b"), 1);
    assert_eq!(intern(&mut items, "a"), 0);
    assert_eq!(items, vec!["a", "b"]);
}

#[test]
fn hex_groups_the_digits_of_the_last_plane() {
    assert_eq!(hex(0x41), "0x41");
    assert_eq!(hex(0xf_ffff), "0xfffff");
    assert_eq!(hex(0x10_ffff), "0x0010_ffff");
}

#[test]
fn output_writes_a_table_and_a_constant() {
    let mut out = Output::new("use super::Kind;");
    out.table("T", "&[u32]", [slice([hex(1), hex(2)]), slice([])]);
    out.gap();
    out.constant("COUNT", "usize", 2);
    assert_eq!(
        out.finish(),
        "use super::Kind;\n\npub static T: &[&[u32]] = &[\n&[0x1, 0x2],\n&[],\n];\n\npub const COUNT: usize = 2;\n"
    );
}
