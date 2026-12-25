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
        for row in rows {
            self.line(&format!("{row},"));
        }
        self.line("];");
    }

    pub fn constant(&mut self, name: &str, kind: &str, value: usize) {
        self.line(&format!("pub const {name}: {kind} = {value};"));
    }

    pub fn gap(&mut self) {
        self.line("");
    }

    pub fn finish(self) -> String {
        self.text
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

pub fn array(items: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", items.into_iter().collect::<Vec<_>>().join(", "))
}

pub fn slice(items: impl IntoIterator<Item = String>) -> String {
    format!("&{}", array(items))
}
