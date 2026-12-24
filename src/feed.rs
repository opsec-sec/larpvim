use std::{
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
};

pub struct Feed {
    files: Vec<PathBuf>,
    random: fs::File,
    previous: String,
}

fn collect(dir: &Path, ext: &str, files: &mut Vec<PathBuf>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().is_some_and(|s| s == ext)
                && entry.file_type().is_ok_and(|t| t.is_file())
            {
                files.push(p);
            }
        }
    }
}

impl Feed {
    pub fn new(cpp: bool) -> io::Result<Self> {
        let mut files = Vec::new();
        if !cpp {
            let mut roots = vec![PathBuf::from("/usr/src/linux")];
            if let Ok(release) = fs::read_to_string("/proc/sys/kernel/osrelease") {
                roots.push(
                    PathBuf::from("/lib/modules")
                        .join(release.trim())
                        .join("build"),
                );
            }
            if let Ok(entries) = fs::read_dir("/usr/src") {
                roots.extend(
                    entries
                        .flatten()
                        .filter(|e| e.file_name().to_string_lossy().starts_with("linux-"))
                        .map(|e| e.path()),
                );
            }
            for root in &roots {
                for dir in ["kernel", "kernel/sched", "mm", "fs", "net/core", "lib"] {
                    collect(&root.join(dir), "c", &mut files);
                }
                if !files.is_empty() {
                    break;
                }
            }
            if files.is_empty() {
                for root in roots {
                    collect(&root.join("include/linux"), "h", &mut files);
                    if !files.is_empty() {
                        break;
                    }
                }
            }
        }
        Ok(Self {
            files,
            random: fs::File::open("/dev/urandom")?,
            previous: String::new(),
        })
    }

    fn pick(&mut self, n: usize) -> io::Result<usize> {
        let mut buf = [0; std::mem::size_of::<usize>()];
        self.random.read_exact(&mut buf)?;
        Ok(usize::from_ne_bytes(buf) % n)
    }

    pub fn next(&mut self) -> io::Result<(String, String)> {
        if !self.files.is_empty() {
            for _ in 0..64 {
                let i = self.pick(self.files.len())?;
                let path = &self.files[i];
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                if name == self.previous && self.files.len() > 1 {
                    continue;
                }
                let Ok(data) = fs::read_to_string(path) else {
                    continue;
                };
                let lines: Vec<_> = data.lines().collect();
                let starts: Vec<_> = lines
                    .iter()
                    .enumerate()
                    .filter_map(|(i, line)| {
                        (line.starts_with("static ")
                            && line.contains('(')
                            && !line.contains(';')
                            && i + 10 < lines.len())
                        .then_some(i)
                    })
                    .collect();
                if starts.is_empty() {
                    continue;
                }
                const LIMIT: usize = 5_000;
                // Prefer a full run when the file is long enough.
                let full = starts.partition_point(|&i| i + LIMIT <= lines.len());
                let start = starts[self.pick(if full == 0 { starts.len() } else { full })?];
                let end = (start + LIMIT).min(lines.len());
                let end = lines[start..end]
                    .iter()
                    .rposition(|l| *l == "}")
                    .map_or(end, |n| start + n + 1);
                self.previous = name.clone();
                return Ok((name, lines[start..end].join("\n") + "\n"));
            }
        }
        let names = [
            "Frame", "Vertex", "Sample", "Pixel", "Signal", "Vector", "Point", "Particle",
        ];
        let kinds = ["double", "float", "long double"];
        let name = loop {
            let candidate = names[self.pick(names.len())?];
            if format!("{candidate}.cpp") != self.previous {
                break candidate;
            }
        };
        let kind = kinds[self.pick(kinds.len())?];
        let n = 1 << (6 + self.pick(7)?);
        let scale = 2 + self.pick(97)?;
        let op = ["sin", "cos", "tanh"][self.pick(3)?];
        self.previous = format!("{name}.cpp");
        let code = format!(
            r#"#include <array>
#include <cmath>
#include <iostream>

using Scalar = {kind};

struct {name} {{
    Scalar x, y;
    Scalar length() const {{
        return std::hypot(x, y);
    }}
}};

int main() {{
    std::array<{name}, {n}> buffer{{}};
    Scalar sum = 0;
    for (std::size_t i = 0; i < buffer.size(); ++i) {{
        const Scalar t = Scalar(i) / {scale};
        buffer[i] = {{std::{op}(t), std::sin(t * 2)}};
        sum += buffer[i].length();
    }}
    std::cout << sum / buffer.size() << '\n';
    return 0;
}}
"#
        );
        Ok((self.previous.clone(), code))
    }
}
