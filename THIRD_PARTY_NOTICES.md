# Third-party software in the Windows installer

cbit itself is MIT-licensed. Its Windows installer also ships the programs below, unmodified,
as separate tools that cbit runs. Their licenses are included next to them, inside the
`toolchain` folder of the installation.

## w64devkit 2.11.0

The C compiler and its tools: GCC 16.2.0, GNU Binutils 2.47, GDB 18.1, Mingw-w64 14.0.0,
GNU Make 4.4.1, BusyBox-w32 and others.

- Project: https://github.com/skeeto/w64devkit
- Complete source code: https://github.com/skeeto/w64devkit/releases/download/v2.11.0/source.tar
- Licenses: GCC, Binutils, GDB and Make are under the GNU GPL version 3 (GCC's runtime
  libraries add the GCC Runtime Library Exception, so programs compiled with it can use any
  license). BusyBox is under the GNU GPL version 2. The Mingw-w64 runtime is under several
  permissive licenses, collected in `toolchain/w64devkit/COPYING.MinGW-w64-runtime.txt`.

## clangd 23.1.0 (64-bit installer only)

Code completion, documentation and errors as you type.

- Project: https://clangd.llvm.org
- Source code: https://github.com/llvm/llvm-project/tree/llvmorg-23.1.0
- License: Apache License 2.0 with LLVM Exceptions, in `toolchain/clangd/LICENSE.TXT`.

## BIP-39 word lists (inside cbit)

The English and Spanish word lists used for exam passphrases
(`src-tauri/src/exam/words/`), from Bitcoin Improvement Proposal 39 by Marek Palatinus,
Pavol Rusnak, Aaron Voisine and Sean Bowe.

- Source: https://github.com/bitcoin/bips/tree/master/bip-0039
- License: MIT License.

## PDF.js (inside cbit)

Shows PDF files in a tab. Copyright Mozilla Foundation and contributors. The text layer styles in
`src/lib/viewer/viewer.css` come from its `pdf_viewer.css`.

- Source: https://github.com/mozilla/pdf.js
- License: Apache License 2.0 (https://www.apache.org/licenses/LICENSE-2.0).
