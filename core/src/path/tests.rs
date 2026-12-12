use super::*;

#[test]
fn spaces_and_hyphens_become_underscores() {
    assert_eq!(sanitize_filename("my cv-file"), "my_cv_file");
}

#[test]
fn invalid_and_control_characters_are_stripped_out() {
    assert_eq!(
        sanitize_filename("../somepath<injection>.pdf.exe?"),
        "..somepathinjection.pdf.exe"
    );
}

#[test]
fn empty_string_remains_empty() {
    assert_eq!(sanitize_filename(""), "")
}
