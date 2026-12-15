use std::path::PathBuf;

use super::safe_path;

#[test]
fn refuses_absolute_paths_and_drive_letters() {
    assert!(safe_path("/etc/passwd").is_err());
    assert!(safe_path("\\windows\\evil").is_err());
    assert!(safe_path("C:/evil.dat").is_err());
    assert!(safe_path("").is_err());
    assert_eq!(
        safe_path("ldraw\\parts\\s\\3001s01.dat").unwrap(),
        PathBuf::from("ldraw/parts/s/3001s01.dat")
    );
}
