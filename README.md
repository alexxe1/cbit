<p align="center"><img src="app-icon.svg" width="112" alt="cbit logo"></p>

<h1 align="center">cbit</h1>

<p align="center"><a href="README.es.md">Leer en español</a> · <a href="https://cbit-ide.vercel.app/">Website</a></p>

A lightweight desktop IDE for learning C and C++. For programming students and teachers. Free and
open source.

![cbit with a C project open, in the dark Chalkboard theme](docs/screenshot.png)

- **Projects without setup:** a project is a plain folder. Every `.c` and `.cpp` file in it is
  built (C with gcc, C++ with g++, both can be mixed), with incremental builds. Compiler options,
  standards, libraries and include folders are set in a dialog.
- **Clear errors:** gcc's errors and warnings appear next to the line that caused them, in a
  Problems list, or in a popup.
- **Your program, your way:** it runs in its own console window or in a Terminal tab below the
  code, where a `printf` without a newline shows up before `scanf`, as in a real console.
- **Help while you type** (with clangd): completion, function documentation, live errors and
  go to definition (F12).
- **Debugger** (gdb): breakpoints, step by step, and the local variables and call stack in a
  panel.
- **Made for classrooms:** fonts that tell `l`, `1` and `I` apart and stay readable on a
  projector, a presentation mode (F10) that makes everything bigger, a dark "Chalkboard" and a
  light "Notebook" theme, and English and Spanish.
- **Assignments in and out:** export a project as a `.zip` to hand it in, open `.zip` files and
  Code::Blocks projects (kept up to date, so they still build in Code::Blocks), and link precompiled `.o`/`.a` files a teacher hands out.
- **Updates itself:** cbit tells you when there's a new version and installs it if you agree.
- **Windows includes everything:** the installer comes with GCC (C and C++) and clangd.
- **Your compiler, if you prefer:** cbit uses the recommended one on its own, and lists any other
  gcc or clang on the computer (MinGW, MSYS2…) in Preferences, to pick another.

## Screenshots

![The light Notebook theme](docs/screenshots/notebook.png)

![An error next to the line that caused it, and the Problems list](docs/screenshots/errors.png)

![A program running in the Terminal tab inside cbit](docs/screenshots/terminal.png)

![Project settings: warnings, language standard, libraries and include folders](docs/screenshots/project-settings.png)

## Download

Get the latest version from [Releases](../../releases).

| System | File | Notes |
| --- | --- | --- |
| Windows 10/11, 64-bit (recommended) | `cbit_*_x64-setup.exe` | Includes GCC and clangd. |
| Windows 10/11, 32-bit | `cbit_*_x86-setup.exe` | Includes GCC; no clangd (there's no official 32-bit build). |
| Linux | `.deb`, `.rpm` or `.AppImage` | Uses the system's `gcc` (and `g++` for C++); install `clangd` for completion. |
| macOS 11 or later | `.dmg` | Uses Apple's compiler: run `xcode-select --install` once. Not tested on a Mac yet. |

The installers aren't signed yet, so the first time:

- **Windows** may show "Windows protected your PC": choose *More info*, then *Run anyway*.
- **macOS** may say cbit can't be opened: open *System Settings → Privacy & Security* and
  choose *Open Anyway*.

## Building from source

You need [Node.js](https://nodejs.org) 22, [Rust](https://rustup.rs) and the
[Tauri prerequisites](https://tauri.app/start/prerequisites/) for your system.

```sh
npm ci
npm run tauri dev      # run in development
npm run tauri build    # build an installer for this system
```

For a Windows installer with the bundled compiler, first run `npm run toolchain x64` (or `x86`),
which downloads [w64devkit](https://github.com/skeeto/w64devkit) and
[clangd](https://clangd.llvm.org) and needs [7-Zip](https://www.7-zip.org). Pushing a `v*` tag
builds every platform with GitHub Actions (`.github/workflows/release.yml`); the release text comes
from that version's section in [CHANGELOG.md](CHANGELOG.md), which is also what cbit shows when it
offers the update.

## License

cbit is under the [MIT License](LICENSE). The Windows installer also ships GCC and other tools
under their own licenses; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
