//! Caret-aware text input shared by both UI backends.
//!
//! Indices are character positions (not bytes), so multi-byte symbols such as
//! `π`, `×` or `√` are edited correctly.

#[derive(Clone, Debug, Default)]
pub struct Editor {
    text: String,
    caret: usize,
}

impl Editor {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn caret(&self) -> usize {
        self.caret
    }

    pub fn len(&self) -> usize {
        self.text.chars().count()
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn trim(&self) -> &str {
        self.text.trim()
    }

    /// Replaces the whole content and moves the caret to the end.
    pub fn set_text(&mut self, text: impl Into<String>) {
        self.text = text.into();
        self.caret = self.text.chars().count();
    }

    pub fn clear(&mut self) {
        self.text.clear();
        self.caret = 0;
    }

    pub fn insert(&mut self, text: &str) {
        let at = self.byte(self.caret);
        self.text.insert_str(at, text);
        self.caret += text.chars().count();
    }

    pub fn backspace(&mut self) -> bool {
        if self.caret == 0 {
            return false;
        }
        let prev = self.caret - 1;
        let (a, b) = (self.byte(prev), self.byte(self.caret));
        self.text.replace_range(a..b, "");
        self.caret = prev;
        true
    }

    pub fn delete(&mut self) -> bool {
        if self.caret >= self.len() {
            return false;
        }
        let (a, b) = (self.byte(self.caret), self.byte(self.caret + 1));
        self.text.replace_range(a..b, "");
        true
    }

    pub fn move_left(&mut self) -> bool {
        if self.caret == 0 {
            return false;
        }
        self.caret -= 1;
        true
    }

    pub fn move_right(&mut self) -> bool {
        if self.caret >= self.len() {
            return false;
        }
        self.caret += 1;
        true
    }

    pub fn home(&mut self) -> bool {
        let moved = self.caret != 0;
        self.caret = 0;
        moved
    }

    pub fn end(&mut self) -> bool {
        let len = self.len();
        let moved = self.caret != len;
        self.caret = len;
        moved
    }

    pub fn set_caret(&mut self, index: usize) -> bool {
        let index = index.min(self.len());
        let moved = index != self.caret;
        self.caret = index;
        moved
    }

    fn byte(&self, char_index: usize) -> usize {
        self.text
            .char_indices()
            .nth(char_index)
            .map(|(b, _)| b)
            .unwrap_or(self.text.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inserts_at_the_caret() {
        let mut e = Editor::new();
        e.insert("12");
        e.set_caret(1);
        e.insert("0");
        assert_eq!(e.text(), "102");
        assert_eq!(e.caret(), 2);
    }

    #[test]
    fn backspace_and_delete() {
        let mut e = Editor::new();
        e.set_text("1/3");
        e.set_caret(1);
        assert!(e.backspace());
        assert_eq!(e.text(), "/3");
        assert!(!e.backspace());
        e.set_caret(0);
        assert!(e.delete());
        assert_eq!(e.text(), "3");
        assert!(e.delete());
        assert_eq!(e.text(), "");
        assert!(!e.delete());
    }

    #[test]
    fn handles_multibyte_symbols() {
        let mut e = Editor::new();
        e.insert("π×2");
        assert_eq!(e.len(), 3);
        e.set_caret(1);
        e.backspace();
        assert_eq!(e.text(), "×2");
        e.insert("√");
        assert_eq!(e.text(), "√×2");
        assert_eq!(e.caret(), 1);
        e.end();
        assert_eq!(e.caret(), 3);
    }

    #[test]
    fn caret_is_clamped() {
        let mut e = Editor::new();
        e.set_text("abc");
        e.set_caret(99);
        assert_eq!(e.caret(), 3);
        e.home();
        assert_eq!(e.caret(), 0);
        e.move_left();
        assert_eq!(e.caret(), 0);
    }
}
