pub struct Output {
    text: String,
}

impl Output {
    pub fn new(head: &str) -> Output {
        Output {
            text: format!("{head}\n"),
        }
    }

    pub fn table(&mut self, name: &str, kind: &str, rows: impl IntoIterator<Item = String>) {
        self.line("");
        self.line(&format!("pub static {name}: &[{kind}] = &["));
        self.list(rows);
        self.line("];");
    }

    pub fn enumeration(&mut self, name: &str, about: &str, variants: &[(String, String)]) {
        self.line("");
        self.about(about);
        self.line("#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]");
        self.line("#[non_exhaustive]");
        self.line(&format!("pub enum {name} {{"));
        for (variant, about) in variants {
            self.about(about);
            self.line(&format!("{variant},"));
        }
        self.line("}");
        self.line("");
        self.line(&format!("impl {name} {{"));
        self.about("The number of variants, which grows with new versions of Unicode. A variant cast to\n`usize` is below it.");
        self.line(&format!("pub const COUNT: usize = {};", variants.len()));
        self.line("}");
    }

    pub fn finish(self) -> String {
        self.text
    }

    fn about(&mut self, text: &str) {
        for line in text.lines() {
            self.line(format!("/// {line}").trim_end());
        }
    }

    fn list(&mut self, items: impl IntoIterator<Item = String>) {
        for item in items {
            self.line(&format!("{item},"));
        }
    }

    fn line(&mut self, line: &str) {
        self.text.push_str(line);
        self.text.push('\n');
    }
}

pub fn hex(c: u32) -> String {
    if c < 0x10_0000 {
        format!("{c:#x}")
    } else {
        format!("0x{:04x}_{:04x}", c >> 16, c & 0xffff)
    }
}

pub fn variant(name: &str) -> String {
    name.split('_')
        .map(|word| {
            let (first, rest) = word.split_at(word.len().min(1));
            if rest.chars().any(|c| c.is_ascii_lowercase()) {
                first.to_ascii_uppercase() + rest
            } else {
                first.to_ascii_uppercase() + &rest.to_ascii_lowercase()
            }
        })
        .collect()
}

pub fn array(items: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", items.into_iter().collect::<Vec<_>>().join(", "))
}

pub fn slice(items: impl IntoIterator<Item = String>) -> String {
    format!("&{}", array(items))
}
