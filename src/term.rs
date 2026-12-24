use std::{
    io::{self, Write},
    sync::atomic::{AtomicBool, Ordering},
};
static STOP: AtomicBool = AtomicBool::new(false);
extern "C" fn stop(_: i32) {
    STOP.store(true, Ordering::Relaxed)
}
pub struct Terminal(libc::termios);
impl Terminal {
    pub fn enter() -> io::Result<Self> {
        // Only touch the controlling TTY. Drop restores the original settings on errors.
        let guard = unsafe {
            let mut old = std::mem::zeroed();
            if libc::tcgetattr(0, &mut old) != 0 {
                return Err(io::Error::last_os_error());
            }
            let mut raw = old;
            libc::cfmakeraw(&mut raw);
            for sig in [libc::SIGTERM, libc::SIGHUP, libc::SIGINT] {
                libc::signal(sig, stop as *const () as usize);
            }
            if libc::tcsetattr(0, libc::TCSAFLUSH, &raw) != 0 {
                return Err(io::Error::last_os_error());
            }
            Self(old)
        };
        io::stdout().write_all(b"\x1b[?1049h\x1b[?7l\x1b[?1000h\x1b[?1006h\x1b[2 q")?;
        Ok(guard)
    }
}
impl Drop for Terminal {
    fn drop(&mut self) {
        let mut out = io::stdout();
        let _ = out.write_all(b"\x1b[0m\x1b[0 q\x1b[?25h\x1b[?1006l\x1b[?1000l\x1b[?7h\x1b[?1049l");
        let _ = out.flush();
        unsafe {
            libc::tcsetattr(0, libc::TCSANOW, &self.0);
        }
    }
}
pub fn size() -> (usize, usize) {
    unsafe {
        let mut s: libc::winsize = std::mem::zeroed();
        libc::ioctl(1, libc::TIOCGWINSZ, &mut s);
        (s.ws_col as usize, s.ws_row as usize)
    }
}
fn byte(timeout: i32) -> io::Result<Option<u8>> {
    if STOP.load(Ordering::Relaxed) {
        return Ok(Some(3));
    }
    let mut p = libc::pollfd {
        fd: 0,
        events: libc::POLLIN,
        revents: 0,
    };
    let n = unsafe { libc::poll(&mut p, 1, timeout) };
    if n == 0 {
        return Ok(None);
    }
    if n < 0 {
        return Err(io::Error::last_os_error());
    }
    let mut b = [0];
    if unsafe { libc::read(0, b.as_mut_ptr().cast(), 1) } != 1 {
        return Ok(Some(3));
    }
    Ok(Some(b[0]))
}
pub enum Key {
    Quit,
    Next,
    Build,
    Reset,
    Line,
    Char,
    Scroll(isize),
    Idle,
}
use Key::*;
pub fn key(page: usize) -> io::Result<Key> {
    let Some(b) = byte(150)? else { return Ok(Idle) };
    if b == 3 {
        return Ok(Quit);
    }
    if b != 27 {
        if b >= 128 && b < 192 {
            return Ok(Idle);
        }
        return Ok(Char);
    }
    let Some(prefix) = byte(45)? else {
        return Ok(Quit);
    };
    if prefix != b'[' && prefix != b'O' {
        return Ok(Char);
    }
    let mut seq = Vec::new();
    while seq.len() < 64 {
        let Some(c) = byte(45)? else { return Ok(Idle) };
        seq.push(c);
        if (64..=126).contains(&c) {
            break;
        }
    }
    let s = std::str::from_utf8(&seq).unwrap_or("");
    let page = page as isize;
    Ok(match s {
        "15~" => Reset,
        "17~" => Line,
        "18~" => Next,
        "19~" => Build,
        "A" => Scroll(-1),
        "B" => Scroll(1),
        "5~" => Scroll(-page),
        "6~" => Scroll(page),
        "H" | "1~" | "7~" => Scroll(isize::MIN),
        "F" | "4~" | "8~" => Scroll(isize::MAX),
        "M" => {
            for _ in 0..3 {
                byte(45)?;
            }
            Idle
        }
        _ if s.starts_with('<') && s.ends_with('M') => {
            let button = s[1..]
                .split(';')
                .next()
                .and_then(|b| b.parse::<u16>().ok())
                .unwrap_or(0);
            match button & !28 {
                64 => Scroll(-3),
                65 => Scroll(3),
                _ => Idle,
            }
        }
        _ if s.ends_with('m') || s == "I" || s == "O" || s == "200~" || s == "201~" => Idle,
        _ => Char,
    })
}
