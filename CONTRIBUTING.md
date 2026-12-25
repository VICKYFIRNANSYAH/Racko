# Contributing to Racko

Bug reports and pull requests are welcome. By taking part you agree to the
[code of conduct](CODE_OF_CONDUCT.md).

## Where to write

| You have | Go to |
|---|---|
| A question, or an idea to talk over | [Discussions](https://github.com/VICKYFIRNANSYAH/Racko/discussions) |
| Something that does not work | [New bug report](https://github.com/VICKYFIRNANSYAH/Racko/issues/new?template=bug_report.yml) |
| A clear wish for a feature | [New feature request](https://github.com/VICKYFIRNANSYAH/Racko/issues/new?template=feature_request.yml) |
| A security problem | [SECURITY.md](SECURITY.md), never a public issue |

## Sending a change

1. For anything larger than a small fix, talk it over in a discussion or issue first.
2. Fork the repository and make a branch from `main`.
3. Run `cargo test` and `cargo clippy --all-targets`.
4. Open a pull request and fill in its form.

- A change that touches files (copy, move, delete, archives) comes with a test.
- Keep the copyright lines at the top of the source files.
- Do not add built programs, archives or other binary files.

The tests must pass on Windows, Linux and macOS, and the maintainer reviews every pull request
before it is merged.

What you contribute is licensed like the rest of Racko: GPL-3.0-only with the additional terms
and the UnRAR permission in [NOTICE](NOTICE).
