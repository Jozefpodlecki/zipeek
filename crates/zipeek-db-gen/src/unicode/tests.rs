use super::*;
use super::{archive::read_unihan_member, parse::{parse_radicals, parse_unihan, radical_number}};

    #[test]
    fn supports_radical_variants_and_multiple_assignments() {
        let forms = parse_radicals(b"1; 2F00; 4E00\n90; 2F59; 723F\n90'; 2EA8; 4E2C\n")
            .err()
            .expect("incomplete radical inventory must fail");
        assert!(forms.to_string().contains("missing canonical"));
        assert_eq!(radical_number("90'"), Some(90));
        assert_eq!(radical_number("90''"), Some(90));
        assert_eq!(radical_number("0"), None);
    }

    #[test]
    fn unicode_radical_file_has_all_canonical_forms() {
        let forms = parse_radicals(include_bytes!("../../data/unicode/17.0.0/CJKRadicals.txt")).unwrap();
        assert_eq!(forms.iter().filter(|form| form.key == form.number.to_string()).count(), 214);
        assert_eq!(forms.len(), 246);
    }

    #[test]
    fn extracts_verified_unihan_member_directly_from_zip() {
        let archive = include_bytes!("../../data/unicode/17.0.0/Unihan.zip");
        let text = read_unihan_member(archive).unwrap();
        let forms = parse_radicals(include_bytes!("../../data/unicode/17.0.0/CJKRadicals.txt")).unwrap();
        let (radicals, strokes) = parse_unihan(&text, &forms).unwrap();
        assert!(!radicals.is_empty());
        assert!(!strokes.is_empty());
    }

    #[test]
    fn invalid_zip_fails_explicitly() {
        assert!(matches!(read_unihan_member(b"invalid zip"), Err(UnicodeImportError::Archive(_))));
    }

    #[test]
    fn unihan_source_preserves_multiple_radicals() {
        let forms = parse_radicals(include_bytes!("../../data/unicode/17.0.0/CJKRadicals.txt")).unwrap();
        let (assigned, strokes) = parse_unihan(b"U+4E00\tkRSUnicode\t1.0 2.-2\nU+4E00\tkTotalStrokes\t1\n", &forms).unwrap();
        assert_eq!(assigned.len(), 2);
        assert_eq!(assigned[0].kind, "dictionary_radical");
        assert_eq!(assigned[1].kind, "other_radical");
        assert_eq!(assigned[1].residual, -2);
        assert_eq!(strokes[0].strokes, 1);
    }
