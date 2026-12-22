//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The entry of a SHAME file that a lint finds by the name it explains.
//!
//! Every lint that lets an explanation in `SHAME.md.tmpl` silence a finding reads the entry here, so
//! they agree on what an entry is.

/// The explanation under the heading `## <key>` in a SHAME file, trimmed, or `None` where there is
/// no such heading or nothing under it.
///
/// Expected format:
/// ```markdown
/// ## TypeName
///
/// Explanation paragraph (50+ words)...
/// ```
///
/// The heading is the whole of a line: `## <key>` and nothing after it. A longer name that begins
/// with the key, and a deeper heading (`### <key>`) that holds `## <key>` inside it, are not the
/// entry. It runs to the next heading of the entry's level or above, or to the end of file.
pub(crate) fn find_shame_entry<'a>(shame_content: &'a str, key: &str) -> Option<&'a str> {
    let header = format!("## {key}");
    let mut offset = 0;
    let mut from = None;
    for line in shame_content.split_inclusive('\n') {
        let at = offset;
        offset += line.len();
        let line = line.trim_end();
        match from {
            None if line == header => from = Some(offset),
            Some(start) if line.starts_with("## ") || line.starts_with("# ") => {
                return non_empty(&shame_content[start .. at]);
            },
            _ => {},
        }
    }
    from.and_then(|start| non_empty(&shame_content[start ..]))
}

/// Whether any of the SHAME files holds an entry for `key` of at least `min_words` words.
pub(crate) fn has_entry_with_min_words(shame_blobs: &[&str], key: &str, min_words: usize) -> bool {
    shame_blobs.iter().any(|blob| {
        find_shame_entry(blob, key)
            .is_some_and(|entry| entry.split_whitespace().count() >= min_words)
    })
}

fn non_empty(entry: &str) -> Option<&str> {
    let entry = entry.trim();
    if entry.is_empty() { None } else { Some(entry) }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG: &str = "one two three four five six";

    /// The entry is the text under a heading that is the whole of a line, and under no other.
    #[test]
    fn an_entry_is_found_under_the_whole_heading_and_under_no_other() {
        let file = |body: &str| format!("# shame\n\n{body}\n");
        assert_eq!(
            find_shame_entry(&file(&format!("## Old\n\n{LONG}")), "Old"),
            Some(LONG)
        );
        // A longer name that starts with the key, a deeper heading, a heading that only holds the
        // key, and the key in a body are none of them the entry.
        for other in [
            format!("## OldThing\n\n{LONG}"),
            format!("## Other\n\n### Old\n\n{LONG}"),
            format!("## Old thing\n\n{LONG}"),
            format!("## Other\n\nsee ## Old for it\n\n{LONG}"),
            format!("## Older\n\n{LONG}"),
        ] {
            assert_eq!(find_shame_entry(&file(&other), "Old"), None, "{other}");
        }
    }

    #[test]
    fn an_entry_ends_at_the_next_heading_of_its_level_or_above_and_keeps_a_deeper_one() {
        let shame =
            format!("# shame\n\n## Old\n\nfirst\n\n### Why\n\n{LONG}\n\n## Next\n\nother\n");
        let entry = find_shame_entry(&shame, "Old").unwrap();
        assert!(entry.contains("first") && entry.contains(LONG), "{entry}");
        assert!(!entry.contains("other"), "{entry}");
        let under_h1 = "## Old\n\nfirst\n\n# Another file\n\nsecond\n";
        assert_eq!(find_shame_entry(under_h1, "Old"), Some("first"));
        assert_eq!(find_shame_entry("## Old\n\n", "Old"), None);
        assert_eq!(find_shame_entry("## Old", "Old"), None);
    }

    /// The word count that waives a finding is the entry's alone, in whichever file holds it.
    #[test]
    fn an_entry_waives_by_its_own_words_in_any_file() {
        let long = format!("## Key\n\n{}\n", "word ".repeat(50));
        let short = "## Key\n\nonly a few words\n";
        assert!(has_entry_with_min_words(&[short, &long], "Key", 50));
        assert!(!has_entry_with_min_words(&[short], "Key", 50));
        // The entry of another name, even one that begins with the key, adds no words to it.
        let longer_name = format!("## KeyAndMore\n\n{}\n", "word ".repeat(50));
        assert!(!has_entry_with_min_words(&[short, &longer_name], "Key", 50));
        assert!(!has_entry_with_min_words(&[], "Key", 50));
    }
}
