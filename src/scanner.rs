use unicode_segmentation::{Graphemes, UnicodeSegmentation};

struct Scanner<'a> {
    source: Graphemes<'a>,
    position: usize,
    start: usize,
}

impl<'a> Scanner<'a> {
    pub fn new(source: &'a str) -> Scanner<'a> {
        Scanner {
            source: source.graphemes(true),
            position: 0,
            start: 0
        }
    }
}
