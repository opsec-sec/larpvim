"""Run after cargo build --release. Requires Python 3.11+ on Linux."""
import hashlib
import os
from pathlib import Path
import pty
import select
import subprocess
import tempfile
import termios

binary = Path("target/release/larpvim").resolve()
master, slave = pty.openpty()
termios.tcsetwinsize(slave, (12, 56))
original = termios.tcgetattr(slave)


def frame(keys=b""):
    if keys:
        os.write(master, keys)
    data = b""
    while select.select([master], [], [], 0.08 if data else 2)[0]:
        data += os.read(master, 65536)
    assert data and b"\x1b[?25l" in data, data
    return data


def start():
    return subprocess.Popen([binary, path], stdin=slave, stdout=slave,
                            env={"PATH": "", "XDG_STATE_HOME": root})


def finish():
    os.write(master, b"\x1b")
    assert proc.wait(timeout=2) == 0
    assert b"\x1b[?1049l" in os.read(master, 4096)
    assert original == termios.tcgetattr(slave)


with tempfile.TemporaryDirectory() as root:
    path = Path(root).resolve() / "demo.rs"
    text = "Я字\n\n" + "let value = 123;\n" * 25 + "end"
    source = b"\xef\xbb\xbf" + text.replace("\n", "\r\n").encode()
    path.write_bytes(source)
    state = path.parent / "larpvim" / hashlib.sha256(bytes(path)).hexdigest()
    state.parent.mkdir()
    version = hashlib.sha256(text.encode()).hexdigest()
    state.write_text(f"{version}\n3\n")
    proc = start()
    assert "Я".encode() in frame()
    assert "Я字".encode() in frame("ю".encode())
    assert state.read_text() == f"{version}\n6\n"
    finish()
    proc = start()
    assert "Я字".encode() in frame()
    f6 = b"\x1b[17~"
    assert b" 3:1 " in frame(f6 * 2)
    assert b" 23:1 " in frame(f6 * 20)
    before = state.read_bytes()
    assert b" Bot " not in frame(b"\x1b[<64;5;5M")
    assert b" Top " in frame(b"\x1b[H")
    assert state.read_bytes() == before
    assert b" 23:2 " in frame(b"x")
    assert b" 28:4 " in frame(f6 * 6)
    assert b" 1:1 " in frame(b"\x1b[15~")
    assert state.read_text() == f"{version}\n1\n"
    finish()
    assert path.read_bytes() == source
    print("Terminal and progress checks passed")

import time

for args in [[], ["--cpp"]]:
    proc = subprocess.Popen([binary, *args], stdin=slave, stdout=slave, env={"PATH": ""})
    initial = frame()
    if args:
        assert b".cpp" in initial
    assert b" 1:2 " in frame(b"x")
    assert b" 1:3 " in frame("я".encode())
    assert initial != frame(b"\x1b[18~")
    assert b"Building..." in frame(b"\x1b[19~")
    time.sleep(3)
    assert b"Build succeeded" in frame()
    assert b" 1:1 " in frame(b" ")
    for _ in range(50):
        data = frame(f6 * 100)
    assert b" 5001:1 " in data
    assert b" Top " in frame(b"\x1b[H")
    assert b" 5002:1 " in frame(f6)
    assert b" 1:1 " in frame(b"\x1b[15~")
    assert b" 2:1 " in frame(f6)
    assert b" 1:1 " in frame(b"\x1b[18~")
    finish()
print("Random sessions and build simulation passed")
