pub(super) fn trim_identifier_token(value: &str) -> &str {
    let trimmed = value.trim_matches(|c: char| {
        !c.is_alphanumeric() && !matches!(c, '_' | '/' | '{' | '}' | ':' | '.' | '-')
    });
    if crate::fold::SOURCE_SUFFIXES.iter().any(|suffix| {
        trimmed.len() >= suffix.len()
            && trimmed.as_bytes()[trimmed.len() - suffix.len()..]
                .eq_ignore_ascii_case(suffix.as_bytes())
    }) {
        return trimmed;
    }
    trimmed.trim_end_matches('.')
}

pub(super) fn is_explicit_identifier(value: &str) -> bool {
    let prose_acronym = !value.contains(['_', '/'])
        && value
            .chars()
            .any(|character| character.is_ascii_alphabetic())
        && value
            .chars()
            .filter(char::is_ascii_alphabetic)
            .all(|character| character.is_ascii_uppercase());
    !prose_acronym
        && (3..=96).contains(&value.len())
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric()
                || matches!(character, '_' | '.' | '/' | ':' | '{' | '}' | '-')
        })
}

// When the task names a SQL file, treat unquoted dialect names as prose.
pub(super) fn schema_dialect(candidate: &str) -> bool {
    matches!(
        trim_identifier_token(candidate),
        "SQLite" | "PostgreSQL" | "MySQL"
    )
}

#[cfg(test)]
mod tests {
    use super::super::extract_identifiers;
    #[test]
    fn unicode_questions_preserve_paths_and_symbols() {
        let found =
            extract_identifiers("Что вернёт invoiceTotal(100) из src/invoice.js? Ответь числом.");
        assert!(found.iter().any(|id| id == "invoiceTotal"));
        assert!(found.iter().any(|id| id == "src/invoice.js"));
        assert!(extract_identifiers("日本語 中文 👀").is_empty());
    }

    #[test]
    fn a_schema_dialect_is_not_a_symbol_unless_explicit() {
        assert_eq!(
            extract_identifiers("SQLite. Используй src/schema.sql для отчёта"),
            ["src/schema.sql"]
        );
        assert!(
            extract_identifiers("Inspect `SQLite` using src/schema.sql")
                .iter()
                .any(|id| id == "SQLite")
        );
    }
}
