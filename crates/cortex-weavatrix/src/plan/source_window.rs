//! A bounded source selection can be well beyond the normal first-file window.
//! The graph and evidence verifier still run, independently of this read plan.
pub(super) fn requested(task: &str) -> Option<(&str, u32, u32)> {
    let (path, range) = task.strip_prefix("Inspect ")?.split_once(" lines ")?;
    if path.len() > 260
        || !crate::fold::is_source_file_name(path)
        || path
            .split('/')
            .any(|part| part.is_empty() || part.starts_with('.') || part.ends_with('.'))
    {
        return None;
    }
    let (a, b) = range.split_whitespace().next()?.split_once('-')?;
    let start = a.parse::<u32>().ok()?;
    let end = b.parse::<u32>().ok()?;
    let after = end.checked_sub(start)?;
    (start > 0 && end <= 2_000_000 && after < 80).then_some((path, start, after))
}

#[cfg(test)]
mod tests {
    use super::requested;
    #[test]
    fn scope_is_relative_and_inclusive() {
        assert_eq!(
            requested("Inspect src/board.html lines 1201-1212 for a failing test."),
            Some(("src/board.html", 1201, 11))
        );
        assert_eq!(
            requested("Inspect web/app.ts lines 2-2"),
            Some(("web/app.ts", 2, 0))
        );
        for bad in [
            "../a.rs",
            "src/../x.rs",
            "/a.rs",
            "a.key",
            "src/.env",
            "src//a.rs",
        ] {
            assert!(requested(&format!("Inspect {bad} lines 1-3")).is_none());
        }
        for bad in ["4-2", "0-4", "1-81", "1-", "1-4294967295"] {
            assert!(requested(&format!("Inspect src/x.js lines {bad}")).is_none());
        }
    }
}
