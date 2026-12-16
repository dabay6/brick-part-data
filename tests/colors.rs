//! OUT-6: the color table holds every color `LDConfig.ldr` defines, with its name, color, edge color,
//! alpha and finish, and a definition that does not read stops the build.

use brick_part_data::package::colors::{self, LdrawColor};

#[expect(dead_code, reason = "these tests write folders of files, never a zip archive")]
mod common;
use common::write_files;

const CONFIG: &str = "0 LDraw.org Configuration File
0 Name: LDConfig.ldr
0 Author: LDraw.org
0 !LDRAW_ORG Configuration UPDATE 2026-11-09
0 !COLOUR Red                  CODE   4   VALUE #b40000   EDGE #333333
0 !COLOUR Black                CODE   0   VALUE #1B2A34   EDGE #808080
0 !COLOUR Trans_Clear          CODE  47   VALUE #FCFCFC   EDGE #C3C3C3   ALPHA 128
0 !COLOUR Chrome_Gold          CODE 334   VALUE #DFC176   EDGE #C2982E   CHROME
0 !COLOUR Glow_In_Dark_Opaque  CODE  21   VALUE #E0FFB0   EDGE #A4C374   ALPHA 250   LUMINANCE 15
0 !COLOUR Glitter_Trans_Clear  CODE 117   VALUE #EEEEEE   EDGE #BABABA   ALPHA 128   MATERIAL GLITTER VALUE #FFFFFF FRACTION 0.08 VFRACTION 0.1 SIZE 1
";

fn color(code: u32, name: &str, value: &str, edge: &str, alpha: u8, luminance: Option<u8>, finish: &str) -> LdrawColor {
    LdrawColor {
        code,
        name: name.to_owned(),
        value: value.to_owned(),
        edge: edge.to_owned(),
        alpha,
        luminance,
        finish: finish.to_owned(),
    }
}

#[test]
fn reads_every_color_with_its_finish_sorted_by_number() {
    assert_eq!(
        colors::parse(CONFIG).unwrap(),
        [
            color(0, "Black", "#1B2A34", "#808080", 255, None, "solid"),
            color(4, "Red", "#B40000", "#333333", 255, None, "solid"),
            color(21, "Glow_In_Dark_Opaque", "#E0FFB0", "#A4C374", 250, Some(15), "solid"),
            color(47, "Trans_Clear", "#FCFCFC", "#C3C3C3", 128, None, "solid"),
            color(117, "Glitter_Trans_Clear", "#EEEEEE", "#BABABA", 128, None, "glitter"),
            color(334, "Chrome_Gold", "#DFC176", "#C2982E", 255, None, "chrome"),
        ]
    );
}

#[test]
fn refuses_a_definition_that_does_not_read() {
    for (line, problem) in [
        ("0 !COLOUR Red CODE 4 VALUE #B40000", "it has no EDGE"),
        (
            "0 !COLOUR Red CODE 4 VALUE #B40000 EDGE #333333 SPARKLE",
            "`SPARKLE` is not a word",
        ),
        (
            "0 !COLOUR Red CODE 4 VALUE B40000 EDGE #333333",
            "`B40000` is not a color",
        ),
        (
            "0 !COLOUR Red CODE 4 VALUE #B40000 EDGE #333333 ALPHA 300",
            "`300` is not a number",
        ),
        (
            "0 !COLOUR Red CODE four VALUE #B40000 EDGE #333333",
            "`four` is not a number",
        ),
    ] {
        let error = format!("{:#}", colors::parse(&format!("0 Colors\n{line}\n")).unwrap_err());
        assert!(error.contains("line 2 of LDConfig.ldr"), "{error}");
        assert!(error.contains(problem), "{error}");
    }
    let twice = "0 !COLOUR Red CODE 4 VALUE #B40000 EDGE #333333\n0 !COLOUR Rot CODE 4 VALUE #B40000 EDGE #333333\n";
    assert!(
        colors::parse(twice)
            .unwrap_err()
            .to_string()
            .contains("defines color 4 twice")
    );
}

#[test]
fn finds_the_file_whatever_its_case_and_writes_the_table() {
    let dir = tempfile::tempdir().unwrap();
    write_files(dir.path(), &[("ldraw/ldconfig.LDR", CONFIG)]);
    let colors = colors::read(&dir.path().join("ldraw")).unwrap();
    assert_eq!(colors.len(), 6);
    colors::write(&colors, dir.path()).unwrap();
    let written: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.path().join("colors.json")).unwrap()).unwrap();
    assert_eq!(
        written["colors"][2],
        serde_json::json!({ "code": 21, "name": "Glow_In_Dark_Opaque", "value": "#E0FFB0", "edge": "#A4C374",
                            "alpha": 250, "luminance": 15, "finish": "solid" })
    );
    assert!(colors::read(dir.path()).is_err());
}
