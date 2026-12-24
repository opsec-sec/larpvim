# LarpVim

English · [Русский](README.ru.md)

Type `asdf` and watch `stat` appear — the first four letters of a Linux kernel function declaration. LarpVim looks like Neovim, but it’s a standalone terminal program. Each keystroke reveals one character of existing code. It never edits your source or runs a compiler.

## Try it

Run `larpvim` **without arguments**. A blank line numbered 1 means you’re ready. Tap **F6** a few times, then type anything. **Home** takes you back to the first lines, **End** jumps to the latest one, and **Esc** exits.

| Command | Code source |
| --- | --- |
| `larpvim` | A random spot in local Linux kernel sources (`.c`), or headers (`.h`) if sources are absent. Falls back to generated C++ if no suitable snippet is found. |
| `larpvim --cpp` | Generated C++ only. |
| `larpvim "my project/main.py"` | Your own UTF-8 text file. Reopen it to resume where you stopped. |

In the current source version, **line numbers keep going across snippets**. Each kernel excerpt contains up to 5,000 lines. When a short excerpt ends, the next one starts right below it. The filename changes in the status bar, but you can still scroll back. Random sessions keep their history in memory until you reset or quit.

## Install on Linux

Check `uname -m`. Pick a build by CPU architecture, not by desktop, shell or Neovim configuration.

### Prebuilt release for x86_64

Requires `curl`, `tar` and `gzip`. No root access needed. This installs or replaces `~/.local/bin/larpvim`. Releases can lag behind the source tree. If your release still clears the screen between snippets, build from source below.

```sh
mkdir -p "$HOME/.local/bin" &&
curl -fL https://github.com/opsec-sec/larpvim/releases/latest/download/larpvim-linux-x86_64.tar.gz |
tar -xz -C "$HOME/.local/bin" larpvim &&
"$HOME/.local/bin/larpvim"
```

No `curl`? [Download the archive](https://github.com/opsec-sec/larpvim/releases/latest/download/larpvim-linux-x86_64.tar.gz) in a browser, extract it and run `./larpvim` from the extracted directory.

### Build from source, including on ARM64

You’ll need Git, a C linker and recent Rust with Cargo (Cargo 1.78 or newer for lockfile version 4). Choose one row. If your distribution ships an older Rust toolchain, use [rustup](https://rustup.rs/).

| Distribution | Build dependencies |
| --- | --- |
| Arch, CachyOS, EndeavourOS, Manjaro | `sudo pacman -S --needed git base-devel rust` |
| Debian, Ubuntu, Mint, Pop!_OS | `sudo apt update && sudo apt install git build-essential rustc cargo` |
| Fedora | `sudo dnf install git gcc rust cargo` |
| openSUSE | `sudo zypper install git gcc rust cargo` |
| Alpine (as root) | `apk add git build-base rust cargo` |
| NixOS with flakes enabled | `nix shell nixpkgs#git nixpkgs#gcc nixpkgs#rustc nixpkgs#cargo` |

Then run as your regular user:

```sh
git clone https://github.com/opsec-sec/larpvim.git
cd larpvim
sh install.sh
~/.local/bin/larpvim
```

Already have a checkout? Run the last two commands from its root. Once installed, LarpVim works offline.

## Controls

| Key | Action |
| --- | --- |
| Letter, number or space | Reveal one character regardless of keyboard layout. |
| F5 | Clear the screen and restart the current snippet or file. |
| F6 | Finish the line. |
| F7 | In random mode, clear history and pick a fresh snippet. |
| F8 | Simulate a build. Press Space to return to typing. |
| Wheel, ↑ / ↓, Page Up / Page Down | Scroll through revealed code. Typing returns to the cursor. |
| Home / End | Jump to the first / last revealed line. |
| Esc, Ctrl+C | Quit. |

## Setup and troubleshooting

- **`command not found`** — run `~/.local/bin/larpvim`. For the short command in Fish, run `fish_add_path ~/.local/bin`. In Bash, add `export PATH="$HOME/.local/bin:$PATH"` to `~/.bashrc`; in Zsh, use `~/.zshrc`. Open a new terminal.
- **Seeing C++ instead of kernel code?** LarpVim looks for local trees at `/usr/src/linux`, `/usr/src/linux-*` and `/lib/modules/<kernel-release>/build`. Install kernel sources or headers through your package manager. System headers under `/usr/include` aren’t searched. To use a specific file, pass its path directly.
- **Function keys not working?** Check whether your terminal intercepts them. Use an interactive ANSI terminal, not an IDE output pane.
- **Where is progress saved?** Only file mode saves progress, under `$XDG_STATE_HOME/larpvim` (usually `~/.local/state/larpvim`). Changing the file contents resets progress. There’s no separate LarpVim config file.
