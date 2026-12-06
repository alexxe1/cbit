# Flatpak

Files for the Flathub package (`io.github.alexxe1.cbit`).

- `io.github.alexxe1.cbit.yml`: the manifest. It builds this checkout, for testing.
- `io.github.alexxe1.cbit.metainfo.xml`: the store page (description, screenshots, release notes).
- `io.github.alexxe1.cbit.desktop`: the menu entry.
- `cargo-sources.json`, `node-sources.json`: every Rust crate and npm package, so the build works
  without internet, as Flathub requires.

Inside Flatpak, cbit doesn't update itself (Flatpak does) and programs always run in the Terminal
tab, since the sandbox has no terminal emulator to open. gcc, g++, make and gdb come from the
GNOME SDK runtime; clangd from the LLVM SDK extension.

## Build and run locally

Needs `flatpak install flathub org.flatpak.Builder org.gnome.Sdk//51 org.freedesktop.Sdk.Extension.rust-stable//26.08 org.freedesktop.Sdk.Extension.node22//26.08 org.freedesktop.Sdk.Extension.llvm22//26.08`.

```bash
cd flatpak
flatpak run org.flatpak.Builder --user --install --force-clean build-dir io.github.alexxe1.cbit.yml
flatpak run io.github.alexxe1.cbit
```

## When dependencies change

Regenerate the source lists with
[flatpak-builder-tools](https://github.com/flatpak/flatpak-builder-tools):

```bash
python3 flatpak-cargo-generator.py src-tauri/Cargo.lock -o flatpak/cargo-sources.json
flatpak-node-generator npm package-lock.json -o flatpak/node-sources.json
```

## Each release

1. Add a `<release>` to the metainfo.
2. In the Flathub repository, the manifest's `dir` source becomes the release tag:

   ```yaml
   - type: git
     url: https://github.com/alexxe1/cbit.git
     tag: vX.Y.Z
     commit: <the tag's commit>
   ```

   and `cargo-sources.json` / `node-sources.json` are copied from this folder.
