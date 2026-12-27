//! Scan cancellable slabs without splitting the document given to the editor.
//! Coordinates are global, including folds spanning several slabs.
use crate::window::Cancel;

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub(super) struct Start {
    pub byte: usize,
    pub line: u32,
    pub column: u32,
}

#[derive(Default, PartialEq)]
pub(super) struct Index {
    pub folds: Vec<(usize, usize)>,
    #[cfg(test)]
    pub pages: Vec<Start>,
    pub lines: usize,
}

pub(super) fn page_end(s: &str, from: usize) -> usize {
    let end = s.floor_char_boundary((from + 4096).min(s.len()));
    let slice = &s[from..end];
    if let Some((i, _)) = slice.match_indices('\n').nth(23) {
        return from + i + 1;
    }
    if end < s.len()
        && let Some(i) = slice.rfind('\n')
    {
        return from + i + 1;
    }
    end
}

pub(super) fn index(s: &str, cancel: Option<&Cancel>) -> Index {
    let mut result = Index::default();
    let mut start = Start::default();
    while start.byte < s.len() {
        if cancel.is_some_and(Cancel::stopped) {
            return Index::default();
        }
        #[cfg(test)]
        result.pages.push(start);
        let end = page_end(s, start.byte);
        let chunk = &s[start.byte..end];
        if let Some((_, rest)) = chunk.rsplit_once('\n') {
            start.line += chunk.matches('\n').count() as u32;
            start.column = rest.encode_utf16().count() as u32;
        } else {
            start.column += chunk.encode_utf16().count() as u32;
        }
        start.byte = end;
    }
    result.lines = start.line as usize + usize::from(!s.ends_with('\n'));
    if !cancel.is_some_and(Cancel::stopped) {
        let lines = s
            .strip_suffix('\n')
            .unwrap_or(s)
            .split('\n')
            .collect::<Vec<_>>();
        result.folds = super::code_viewer::fold_ranges(&lines);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_offsets_round_trip_across_long_unicode_lines() {
        let src = format!(
            "{}🌱{}\n{}",
            "a".repeat(8191),
            "中".repeat(9000),
            "b\n".repeat(301)
        );
        let result = index(&src, None);
        let mut out = String::new();
        for page in result.pages {
            assert_eq!(page.byte, out.len());
            assert_eq!(page.line as usize, out.matches('\n').count());
            assert_eq!(
                page.column as usize,
                out.rsplit('\n').next().unwrap().encode_utf16().count()
            );
            out.push_str(&src[page.byte..page_end(&src, page.byte)]);
        }
        assert_eq!(src, out);
        assert_eq!(result.lines, 302);
    }
}
