use std::fmt::Write;
use unicode_width::UnicodeWidthChar;

fn safe(c: char) -> char {
    if c.is_control() {
        '�'
    } else {
        c
    }
}
fn width(c: char, x: usize) -> usize {
    if c == '\t' {
        4 - x % 4
    } else {
        safe(c).width().unwrap_or(1)
    }
}

fn color(word: &str, rest: &str) -> u8 {
    match word {
        "fn" | "def" | "function" | "class" | "struct" | "impl" | "let" | "mut" | "var"
        | "const" | "static" | "local" | "pub" | "enum" | "type" | "import" | "from" | "use"
        | "mod" | "export" | "namespace" | "async" | "await" | "in" | "out" | "uniform"
        | "unsafe" | "extern" | "public" | "private" | "interface" | "new" | "self" | "this" => 176,
        "if" | "else" | "elif" | "then" | "end" | "do" | "for" | "while" | "loop" | "match"
        | "case" | "switch" | "return" | "break" | "continue" | "try" | "catch" | "except"
        | "as" | "and" | "or" | "not" | "true" | "false" | "null" | "nil" | "None" | "True"
        | "False" => 210,
        "int" | "float" | "double" | "char" | "bool" | "void" | "vec2" | "vec3" | "vec4"
        | "usize" | "u8" | "u32" | "str" | "string" | "auto" | "long" => 116,
        _ if word.as_bytes()[0].is_ascii_digit() => 215,
        _ if rest.starts_with(['(', '!']) => 110,
        _ if word.as_bytes()[0].is_ascii_uppercase() => 150,
        _ => 252,
    }
}
fn paint(out: &mut String, mut line: &str, comment: &str) -> usize {
    let mut x = 0;
    let mut prev = 0;
    while let Some(c) = line.chars().next() {
        let (n, fg) = if line.starts_with(comment) {
            (line.len(), 245)
        } else if matches!(c, '\'' | '"' | '`') {
            let mut escaped = false;
            let mut end = line.len();
            for (i, v) in line.char_indices().skip(1) {
                if !escaped && v == c {
                    end = i + 1;
                    break;
                }
                escaped = !escaped && v == '\\';
            }
            (end, 150)
        } else if c.is_alphanumeric() || c == '_' {
            let n = line
                .find(|v: char| !v.is_alphanumeric() && v != '_')
                .unwrap_or(line.len());
            (n, color(&line[..n], &line[n..]))
        } else {
            (c.len_utf8(), 252)
        };
        if prev != fg {
            write!(out, "\x1b[38;5;{fg}m").unwrap();
            prev = fg;
        }
        for v in line[..n].chars() {
            let w = width(v, x);
            if v == '\t' {
                out.push_str(&" ".repeat(w))
            } else {
                out.push(safe(v))
            }
            x += w;
        }
        line = &line[n..];
    }
    x
}

#[derive(Default)]
pub struct View {
    // Byte offset and logical line number of each wrapped screen row.
    rows: Vec<(usize, usize)>,
    top: usize,
    cols: usize,
    gutter: usize,
    scanned: usize,
    x: usize,
}
impl View {
    fn layout(&mut self, text: &str, cols: usize) {
        if self.cols != cols || text.len() < self.scanned || self.rows.is_empty() {
            *self = Self {
                cols,
                gutter: 5,
                rows: vec![(0, 1)],
                ..Self::default()
            };
        }
        let mut line = self.rows.last().unwrap().1;
        for (i, c) in text[self.scanned..].char_indices() {
            let at = self.scanned + i;
            if c == '\n' {
                line += 1;
                self.rows.push((at + 1, line));
                self.x = 0;
            } else {
                if self.x + width(c, self.x) > cols - self.gutter - 1 {
                    self.rows.push((at, line));
                    self.x = 0;
                }
                self.x += width(c, self.x);
            }
        }
        self.scanned = text.len();
        if line >= 10000 && self.gutter == 5 {
            self.gutter = 8;
            self.rows.truncate(1);
            self.scanned = 0;
            self.x = 0;
            self.layout(text, cols);
        }
    }
    fn bottom(&self, height: usize) -> usize {
        self.rows
            .len()
            .saturating_sub(height.saturating_sub(4).max(height * 2 / 3).max(1))
    }
    pub fn scroll(&mut self, delta: isize, height: usize) {
        self.top = self
            .top
            .saturating_add_signed(delta)
            .min(self.bottom(height));
    }
    pub fn draw(
        &mut self,
        text: &str,
        name: &str,
        comment: &str,
        (cols, h): (usize, usize),
        follow: bool,
    ) -> String {
        let mut out = String::from("\x1b[?25l\x1b[0m\x1b[H");
        if cols < 16 || h < 3 {
            return out + "\x1b[2J";
        }
        self.layout(text, cols);
        let height = h - 2;
        let last = self.rows.len() - 1;
        if follow {
            self.top = self.bottom(height);
        }
        let current = self.rows[last].1;
        for y in 0..height {
            let i = self.top + y;
            write!(out, "\x1b[{};1H\x1b[0m", y + 1).unwrap();
            if let Some(&(start, num)) = self.rows.get(i) {
                let active = num == current;
                if active {
                    out.push_str("\x1b[48;5;236m")
                }
                let label = if i == 0 || self.rows[i - 1].1 != num {
                    num.to_string()
                } else {
                    String::new()
                };
                write!(
                    out,
                    "\x1b[K\x1b[38;5;{}m{:>w$} ",
                    if active { 221 } else { 244 },
                    label,
                    w = self.gutter - 1
                )
                .unwrap();
                let end = self.rows.get(i + 1).map_or(text.len(), |v| v.0);
                paint(&mut out, text[start..end].trim_end_matches('\n'), comment);
            } else {
                out.push_str("\x1b[K\x1b[38;5;110m~")
            }
        }
        let pct = if self.bottom(height) == 0 {
            "All".into()
        } else if self.top == self.bottom(height) {
            "Bot".into()
        } else if self.top == 0 {
            "Top".into()
        } else {
            format!("{}%", self.top * 100 / self.bottom(height))
        };
        let col = text.rsplit_once('\n').map_or(text.len(), |(_, s)| s.len()) + 1;
        let status = format!(" {current}:{col}  {pct} ");
        write!(
            out,
            "\x1b[{};1H\x1b[0;38;5;235;48;5;250m\x1b[K ",
            height + 1
        )
        .unwrap();
        let mut room = cols.saturating_sub(status.len() + 2);
        for c in name.chars().map(safe) {
            let w = width(c, 0);
            if w > room {
                break;
            }
            room -= w;
            out.push(c)
        }
        write!(
            out,
            "\x1b[{};{}H{}\x1b[0m\x1b[{};1H\x1b[K",
            height + 1,
            cols.saturating_sub(status.len()) + 1,
            status,
            h
        )
        .unwrap();
        if last >= self.top && last < self.top + height {
            write!(
                out,
                "\x1b[{};{}H\x1b[?25h",
                last - self.top + 1,
                self.gutter + self.x + 1
            )
            .unwrap();
        }
        out
    }
}
