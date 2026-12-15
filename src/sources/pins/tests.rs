use super::{check_release_tag, model_license_ok, parse_update_name, update_of};

#[test]
fn reads_the_update_an_ldraw_header_names() {
    assert_eq!(
        update_of("0 Brick\n0 !LDRAW_ORG Part UPDATE 2026-03\n"),
        Some((2026, 3))
    );
    assert_eq!(update_of("0 Brick\n0 !LDRAW_ORG Part\n"), None);
    assert_eq!(parse_update_name("2026-3"), None);
    assert!(parse_update_name("2025-12") < parse_update_name("2026-01"));
}

#[test]
fn accepts_only_cc_by_model_licenses() {
    assert!(model_license_ok(
        "0 !LICENSE Licensed under CC BY 4.0 : see CAreadme.txt\n"
    ));
    assert!(model_license_ok(
        "0 !LICENSE Redistributable under CCAL version 2.0 : see CAreadme.txt\n"
    ));
    assert!(model_license_ok(
        "0 !LICENSE Licensed under CC BY-SA 4.0 : see CAreadme.txt\n"
    ));
    assert!(!model_license_ok("0 !LICENSE Licensed under CC BY-NC 4.0\n"));
    assert!(!model_license_ok("0 !LICENSE Licensed under CC BY-ND 4.0\n"));
    assert!(!model_license_ok("0 !LICENSE Licensed under CC BY-NC-SA 4.0\n"));
    assert!(!model_license_ok("0 !LICENSE Licensed under CC BY-NC-ND 4.0\n"));
    assert!(!model_license_ok("0 !LICENSE Not redistributable\n"));
    assert!(!model_license_ok("0 Name: model.ldr\n"));
}

#[test]
fn checks_the_shape_of_release_tags() {
    assert!(check_release_tag("sources-2026-12-15-12").is_ok());
    assert!(check_release_tag("sources-2026-12-15").is_err());
    assert!(check_release_tag("sources-2026-12-15-").is_err());
    assert!(check_release_tag("sources-2026-12-15-1x").is_err());
    assert!(check_release_tag("sources-2026-12-1é-1").is_err());
    assert!(check_release_tag("sources-é").is_err());
}
