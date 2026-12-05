use super::meanings;

#[test]
fn glosses_preserve_parenthetical_content() {
    assert_eq!(
        meanings("one (a; b); two； three"),
        vec!["one (a; b)", "two", "three"]
    );
}
