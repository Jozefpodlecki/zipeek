pub const DICTIONARY_WRITING_PROFILE: &str = r#"
SELECT
    language_code,
    language_tag,
    name,
    native_name,
    COALESCE(
        (
            SELECT to_json(
                list(
                    struct_pack(
                        code := o.code,
                        label := o.label
                    ) ORDER BY o.code
                )
            )::VARCHAR
            FROM orthographies o
        ),
        '[]'
    ) AS orthographies_json,
    COALESCE(
        (
            SELECT to_json(
                list(
                    struct_pack(
                        code := n.code,
                        label := n.label
                    ) ORDER BY n.code
                )
            )::VARCHAR
            FROM transcription_systems n
        ),
        '[]'
    ) AS notations_json,
    COALESCE(
        (
            SELECT to_json(
                list(
                    struct_pack(
                        code := v.code,
                        label := v.label
                    ) ORDER BY v.code
                )
            )::VARCHAR
            FROM language_varieties v
        ),
        '[]'
    ) AS varieties_json,
    COALESCE(
        (
            SELECT to_json(
                list(
                    struct_pack(
                        code := f.code,
                        label := f.label,
                        levels := COALESCE(
                            (
                                SELECT list(
                                    struct_pack(
                                        code := l.level_code,
                                        label := l.label
                                    ) ORDER BY l.ordinal
                                )
                                FROM proficiency_levels l
                                WHERE l.framework_code = f.code
                            ),
                            []
                        )
                    ) ORDER BY f.code
                )
            )::VARCHAR
            FROM proficiency_frameworks f
        ),
        '[]'
    ) AS proficiency_json
FROM dictionary_language
WHERE id = 1
"#;
