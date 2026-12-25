use crate::Result;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

pub const CODE_POINTS: usize = 0x11_0000;

pub struct Source {
    version: String,
    dir: PathBuf,
}

impl Source {
    pub fn new(version: &str, dir: PathBuf) -> Source {
        Source {
            version: version.to_owned(),
            dir,
        }
    }

    pub fn read(&self, name: &str) -> Result<String> {
        let path = self.dir.join(name);
        if !path.exists() {
            self.download(name)?;
        }
        fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
    }

    fn download(&self, name: &str) -> Result<()> {
        let path = self.dir.join(name);
        let part = self.dir.join(format!("{name}.part"));
        let url = format!("https://www.unicode.org/Public/{}/{name}", self.version);
        let status = Command::new("curl")
            .args(["--fail", "--silent", "--show-error", "--location"])
            .args(["--retry", "3", "--create-dirs", "--output"])
            .arg(&part)
            .arg(&url)
            .status()
            .map_err(|e| format!("curl: {e}"))?;
        if !status.success() {
            return Err(format!("{url}: curl: {status}"));
        }
        fs::rename(&part, &path).map_err(|e| format!("{}: {e}", path.display()))
    }
}

pub struct Row<'a> {
    pub first: u32,
    pub last: u32,
    pub fields: Vec<&'a str>,
}

impl Row<'_> {
    pub fn field(&self, i: usize) -> Result<&str> {
        self.fields
            .get(i)
            .copied()
            .ok_or_else(|| format!("{:04X}: no field {i}", self.first))
    }

    pub fn fill<T: Copy>(&self, values: &mut [T], value: T) {
        values[self.first as usize..=self.last as usize].fill(value);
    }
}

pub fn rows(text: &str) -> Result<Vec<Row<'_>>> {
    text.lines()
        .map(|line| line.split('#').next().unwrap_or_default().trim())
        .filter(|line| !line.is_empty())
        .map(row)
        .collect()
}

pub fn missing(text: &str) -> Result<Vec<Row<'_>>> {
    text.lines()
        .filter_map(|line| line.strip_prefix("# @missing:"))
        .map(row)
        .collect()
}

fn row(line: &str) -> Result<Row<'_>> {
    let mut fields = line.split(';').map(str::trim);
    let range = fields.next().unwrap_or_default();
    let (first, last) = range.split_once("..").unwrap_or((range, range));
    let (first, last) = (code_point(first)?, code_point(last)?);
    if first > last {
        return Err(format!("{range}: not a range"));
    }
    Ok(Row {
        first,
        last,
        fields: fields.collect(),
    })
}

pub fn code_point(text: &str) -> Result<u32> {
    match u32::from_str_radix(text, 16) {
        Ok(c) if (c as usize) < CODE_POINTS => Ok(c),
        _ => Err(format!("{text:?}: not a code point")),
    }
}

pub fn code_points(text: &str) -> Result<Vec<u32>> {
    text.split_whitespace().map(code_point).collect()
}

pub fn aliases(text: &str) -> Vec<Vec<&str>> {
    text.lines()
        .map(|line| line.split('#').next().unwrap_or_default())
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split(';').map(str::trim).collect())
        .collect()
}

pub fn loose(name: &str) -> String {
    name.chars()
        .filter(|c| !matches!(c, ' ' | '_' | '-'))
        .map(|c| c.to_ascii_lowercase())
        .collect()
}
