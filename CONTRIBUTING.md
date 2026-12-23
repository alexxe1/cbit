# Contributing to cbit

Thanks for helping. Issues and pull requests are welcome in English or Spanish.

## Reporting a bug or suggesting an idea

Open an [issue](https://github.com/alexxe1/cbit/issues/new/choose) and pick a template. For a bug,
the version, the system and the steps to repeat it are what make it possible to fix.

A security problem, such as a way around exam mode or a way to fake an exam log, goes in a
[private report](https://github.com/alexxe1/cbit/security/advisories/new) instead. See
[SECURITY.md](SECURITY.md).

## Before a pull request

- **Small fixes** (a bug, a typo, a translation): send the pull request directly.
- **Anything bigger** (a new feature, a new dependency, a change to how something works): open an
  issue first, so we can agree on it before you spend time on it.
- **The interface** is designed by the maintainer. Changes to how cbit looks or behaves are
  discussed in an issue first, with a sketch or screenshot if possible.

## Building and testing

See [Building from source](README.md#building-from-source) in the README. Before sending a pull
request, check that these pass:

```sh
npm run check
cd src-tauri && cargo test && cargo clippy --all-targets
```

If your change touches Windows-only code, say in the pull request whether you could test it on
Windows.

## Code style

- Code, identifiers, file names and comments are in English.
- Keep it simple and readable: students read this code too.
- Few comments, and only for the "why" that the code can't show.
- Interface text goes in `src/lib/i18n/` (`en.ts` is the source, `es.ts` uses neutral Spanish),
  never written directly in a component.
- Colors come from the theme's CSS variables (`var(--...)`), never fixed values.

## License

By contributing, you agree that your contribution is licensed under the [MIT License](LICENSE),
like the rest of cbit.
