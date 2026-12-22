# Changelog

## 1.5.0

- Exam mode (experimental).
- PDF, Markdown and image files open in a tab inside cbit. Markdown can still be edited as text.
- The debugger has watch expressions, above the variables: type one, or right-click in the code and choose Watch. They're kept with the project.
- On Windows, a portable .zip: cbit and its compiler in one folder, with nothing to install.
- cbit opens faster.
- On Windows, the debugger no longer gets stuck now and then when it starts with the program in the Terminal tab.
- Each tab keeps its scroll position when you switch between tabs.
- Double-clicking a .cbit file opens it in cbit (Windows), and files dropped on the window open.
- The integrated terminal takes the keyboard when the debugged program starts, so you can type its input right away.

## 1.4.0

- The project tree, the bottom panel and the debugger's variables panel can be resized by dragging their edge; double-click it to go back to the original size. cbit remembers the sizes.
- The debugger's variables and call stack grow and shrink with the code zoom (Ctrl+= and Ctrl+-).
- New installs run programs in the Terminal tab inside cbit by default; the separate window is still in Preferences > Run.
- On Windows, the icon in the taskbar is no longer smaller than other programs' icons.

## 1.3.0

- On Windows, the debugger can run the program in the Terminal tab, as on Linux, instead of a separate window (Preferences > Run > Inside cbit).
- Format code with Ctrl+Shift+F or right-click > Format code. The style is chosen in Preferences > Editor: Allman by default, also K&R, LLVM, Google, Mozilla and GNU. A project with its own .clang-format file uses that one.
- The project tree shows an icon for each kind of file: C, C++, headers, Code::Blocks projects, Markdown, text, PDF, binary data files, object files, images and archives.
- Right-clicking in the code opens cbit's own menu, with cut, copy, paste, select all and format code.

## 1.2.2

- New C projects and files outside a project use the C standard chosen in Preferences > Compiler, C99 by default (the compiler's own default is C23, where code like typedef enum {false, true} bool; no longer builds). Each project keeps its own in Project settings.
- Debugging with no breakpoints asks first, and can start paused at the first line of main instead of running the program to the end.

## 1.2.1

- A project's program runs from the project folder, as in Code::Blocks: fopen("datos.txt") finds the files you see in the tree, and the files it creates show up there (before, it ran inside bin/). Also when debugging.
- Next to a Code::Blocks project, files created, renamed or deleted in cbit are added to or removed from the .cbp, so the project still builds in Code::Blocks.

## 1.2.0

- Opens Code::Blocks projects (.cbp): cbit creates its own project next to it with the same compiler options, libraries and include folders. Code::Blocks' files stay, hidden from the tree.
- Export as .zip (project menu) packs the project without its build output, ready to hand in.
- Open (Ctrl+O) also takes .zip files: cbit unpacks them into a folder you choose and opens the project, creating one if the archive had none.
- Precompiled .o and .a files in the project folder are linked in, so a teacher can hand out a solution without its source.
- Presentation mode (F10 or the toolbar button): everything gets bigger and the project tree hides, for a projector.

## 1.1.1

- On Windows, closing the program's console while debugging ends the session instead of leaving it stuck.
- On Windows, a note under "Inside cbit" explains that the debugger always runs the program in a separate window.

## 1.1.0

- Debugger (gdb): breakpoints (F5 or click the margin), next line (F7), step into (Shift+F7), step out (Ctrl+F7), run to cursor (F4) and continue (F8), with Code::Blocks' shortcuts.
- While debugging, a panel on the right shows the local variables (structs, arrays and pointers unfold; what changed is highlighted) and the call stack; hovering a name shows its value.
- The program being debugged runs where you chose: a separate window or the Terminal tab.
- Build, Run and Debug are off when there's nothing to build, and the toolbar groups are separated by thin lines.
- macOS has no gdb, so debugging isn't available there yet.

## 1.0.1

- cbit is coming to Flathub: in that version Flatpak brings the updates and programs run in the Terminal tab.
- On Linux, the open, save and folder dialogs show in front of the window instead of behind it.

## 1.0.0

First stable version.

- Build and run C and C++ with gcc and g++, in a separate console window or in a Terminal tab inside cbit.
- Projects are plain folders with a .cbit file; every .c and .cpp is built, and only what changed.
- Errors show next to the line that caused them; completion, documentation and live errors come from clangd.
- You can choose the compiler, and the recommended one is already selected.
- The Windows installers include GCC and clangd; cbit tells you about new versions and installs them if you agree.
- Chalkboard and Notebook themes, in English and Spanish.
- macOS builds haven't been tested on a Mac yet.

## 0.9.7

- You can choose the compiler: Preferences → Compiler lists the ones found on the computer (gcc, clang, MinGW, MSYS2…); "Automatic" stays the recommended one and says which it is. The first-run wizard asks when there's more than one.
- An update notice shows in a corner of the window, with a soft sound, when cbit finds a new version at startup.
- The update dialog lists the changes under "Changes:".
- Project settings show which standard the compiler uses by default, for example "gcc's default: C17 (recommended)".
- New C projects don't link the math library by default (only Linux needs it for math.h: add "m" in Project settings → Libraries).

## 0.9.6

- The integrated terminal on Windows runs the program and shows its output (in 0.9.5 it stayed empty).

## 0.9.5

- Options in the project's flags reach the linker too, so -fsanitize=address and similar options work.
- Other gcc options are read like a terminal does: quotes keep spaces, and "-fsanitize=address, undefined" stays one option.
- New C++ projects don't link the math library (it isn't needed in C++), and opening one opens its main.cpp.
- If cbit crashes, a window shows the error with buttons to copy it, reopen cbit or close.
- The integrated terminal no longer freezes cbit on Windows when a program ends while you type.
- The file tree follows files created, deleted or renamed outside cbit, right away.
- Save as suggests the open project's folder.
- A Copy button copies Problems or the Build log.
- Show in file manager, from the project menu or the tree's right-click menu.
- Errors from clangd show only their first line next to the code.
- Preferences has an About section with the version and credits.
- Fixes in New project: the selected language is the one highlighted, and long paths scroll without covering the text.

## 0.9.4

Release candidate for 1.0.

- Programs can run inside cbit, in a Terminal tab below the code. Choose it in the first-run wizard or in Preferences → Run; the separate console window stays the default.
- Short programs show their output in the Terminal tab (it used to stay empty).
- New project from the sidebar also lets you choose C or C++.
- The window icon is sharp in the Linux task switcher.
- Line and column numbers in the status bar no longer shift as they change.

## 0.9.3

- C++: build and run .cpp files with g++, mix C and C++ in a project, and choose C or C++ in New.
- Project settings have a C++ standard when the project has C++ files.

## 0.9.2

- cbit checks for new versions when it starts and installs them if you agree.
- Files you haven't saved yet get completion and live errors.
- Stop turns red while a program is running.
- The code font can be any monospaced font installed on the computer.

## 0.9.1

- No more clangd console window on Windows; clangd restarts by itself if it stops.
- Any key closes a finished program's window.
- F11 toggles full screen.

## 0.9.0

First public version: projects, C with gcc, errors next to the code, completion and documentation with clangd, Chalkboard and Notebook themes, English and Spanish, and Windows installers with the compiler included.
