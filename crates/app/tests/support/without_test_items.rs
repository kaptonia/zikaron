pub fn without_test_items(text: &str) -> String {
    let deep = |l: &str| l.len() - l.trim_start().len();
    let mut out = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        if line.trim() != "#[cfg(test)]" {
            out.push(line);
            continue;
        }
        let at = deep(line);
        let head = lines.by_ref().find(|l| !l.trim_start().starts_with("#["));
        if head.is_some_and(|h| h.trim_end().ends_with('{')) {
            let _ = lines.by_ref().find(|l| deep(l) == at && l.trim_start().starts_with('}'));
        }
    }
    out.join("\n")
}
