mod feed;
mod state;
mod term;
mod view;
use std::{
    env, fs,
    io::{self, IsTerminal, Write},
    path::PathBuf,
};
use term::Key;

fn main() -> io::Result<()> {
    let mut args = env::args_os().skip(1);
    let arg = args.next();
    if args.next().is_some() || arg.as_ref().is_some_and(|a| a == "--help" || a == "-h") {
        println!(
            "larpvim [file | --cpp]    No file: random Linux snippets or C++
F5 reset   F6 line   F7 next snippet   F8 simulated build   Esc quit"
        );
        return Ok(());
    }
    let cpp = arg.is_some();
    let mut feed = None;
    let (mut name, mut text, comment, state) = if let Some(arg) = arg.filter(|a| a != "--cpp") {
        let path = PathBuf::from(arg);
        if !path.is_file() {
            return Err(io::Error::other("Expected a readable UTF-8 file"));
        }
        let raw = fs::read_to_string(&path)?;
        if raw.contains('\0') {
            return Err(io::Error::other("Binary file"));
        }
        let text = raw
            .strip_prefix('\u{feff}')
            .unwrap_or(&raw)
            .replace("\r\n", "\n");
        let name = path.file_name().unwrap().to_string_lossy();
        let comment = match path.extension().and_then(|s| s.to_str()).unwrap_or("") {
            "py" | "sh" | "bash" | "rb" | "toml" | "yaml" | "yml" | "zsh" => "#",
            "lua" | "sql" | "hs" => "--",
            _ => "//",
        };
        let state = state::State::new(&path, &text)?;
        (name.into_owned(), text, comment, Some(state))
    } else {
        let mut source = feed::Feed::new(cpp)?;
        let (name, text) = source.next()?;
        feed = Some(source);
        (name, text, "//", None)
    };
    if !io::stdout().is_terminal() {
        return Err(io::Error::other("Interactive terminal required"));
    }
    let mut pos = state.as_ref().map_or(0, |s| s.load(&text));
    let mut snippet_start = 0;
    let mut build: Option<std::time::Instant> = None;
    let mut last_step = None;
    let _terminal = term::Terminal::enter()?;
    let mut view = view::View::default();
    let mut size = term::size();
    let mut follow = true;
    let mut dirty = true;
    let mut out = io::stdout().lock();
    loop {
        let next = term::size();
        if next != size {
            dirty = true;
            follow = true;
            size = next
        }
        if let Some(start) = build {
            let step = (start.elapsed().as_millis() as usize / 350).min(8);
            if last_step != Some((step, size)) {
                let frame = build_frame(&name, size, step);
                out.write_all(frame.as_bytes())?;
                out.flush()?;
                last_step = Some((step, size));
            }
            match term::key(0)? {
                Key::Idle => continue,
                Key::Quit => break,
                _ => {
                    build = None;
                    last_step = None;
                    dirty = true;
                    continue;
                }
            }
        }
        if dirty {
            out.write_all(
                view.draw(&text[..pos], &name, comment, size, follow)
                    .as_bytes(),
            )?;
            out.flush()?;
            dirty = false;
        }
        let previous = pos;
        let key = term::key(size.1.saturating_sub(2))?;
        if let Some(source) = feed.as_mut() {
            if matches!(key, Key::Next) {
                (name, text) = source.next()?;
                snippet_start = 0;
                pos = 0;
                view = view::View::default();
                follow = true;
                dirty = true;
            } else if pos == text.len() && matches!(key, Key::Char | Key::Line) {
                let (next_name, snippet) = source.next()?;
                snippet_start = pos;
                name = next_name;
                text.push_str(&snippet);
            }
        }
        match key {
            Key::Next => continue,
            Key::Build => {
                build = Some(std::time::Instant::now());
                continue;
            }
            Key::Quit => break,
            Key::Idle => continue,
            Key::Scroll(delta) => {
                view.scroll(delta, size.1.saturating_sub(2));
                follow = false;
                dirty = true;
                continue;
            }
            Key::Reset => {
                text.drain(..snippet_start);
                snippet_start = 0;
                pos = 0;
            }
            Key::Line => pos += text[pos..].find('\n').map_or(text.len() - pos, |n| n + 1),
            Key::Char => {
                if let Some(c) = text[pos..].chars().next() {
                    pos += c.len_utf8();
                }
            }
        }
        if pos != previous {
            if let Some(state) = &state {
                state.save(pos)?
            }
        }
        follow = true;
        dirty = true;
    }
    Ok(())
}

fn build_frame(name: &str, (cols, height): (usize, usize), step: usize) -> String {
    use std::fmt::Write;
    let name: String = name.chars().filter(|c| c.is_ascii_graphic()).collect();
    let kernel = name.ends_with(".h") || name.ends_with(".c");
    let steps = if kernel {
        vec![
            "$ make -j8".into(),
            "  SYNC    include/config/auto.conf".into(),
            "  CC      kernel/sched/core.o".into(),
            format!(
                "  CC      kernel/{}.o",
                name.trim_end_matches(".h").trim_end_matches(".c")
            ),
            "  AR      kernel/built-in.a".into(),
            "  LD      vmlinux".into(),
            "  BTF     vmlinux".into(),
            "  SYSMAP  System.map".into(),
        ]
    } else {
        vec![
            "$ cmake --build build -j8".into(),
            "[ 12%] Checking dependencies".into(),
            "[ 25%] Building CXX object core.o".into(),
            format!("[ 50%] Building CXX object {name}.o"),
            "[ 75%] Linking CXX static library libcore.a".into(),
            "[ 90%] Linking executable app".into(),
            "[100%] Built target app".into(),
        ]
    };
    let mut out = String::from("\x1b[?25l\x1b[0m\x1b[H\x1b[2J");
    let visible = (step + 1).min(steps.len());
    let begin = visible.saturating_sub(height.saturating_sub(2));
    for (i, line) in steps[begin..visible].iter().enumerate() {
        write!(
            out,
            "\x1b[{};1H\x1b[38;5;{}m{:.cols$}",
            i + 1,
            if i == 0 { 116 } else { 252 },
            line
        )
        .unwrap();
    }
    let status = if step >= steps.len() {
        "Build succeeded   |   Press any key to return".to_string()
    } else {
        format!("Building... {}%", step * 100 / steps.len())
    };
    write!(
        out,
        "\x1b[{};1H\x1b[1;38;5;150m{status:.cols$}\x1b[0m",
        height.max(1)
    )
    .unwrap();
    out
}
