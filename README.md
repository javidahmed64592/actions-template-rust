[![Rust](https://img.shields.io/badge/Rust-stable-blue?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![CI](https://img.shields.io/github/actions/workflow/status/javidahmed64592/actions-template-rust/ci.yml?branch=main&style=flat-square&label=CI&logo=github)](https://github.com/javidahmed64592/actions-template-rust/actions/workflows/ci.yml)
[![Build](https://img.shields.io/github/actions/workflow/status/javidahmed64592/actions-template-rust/build.yml?branch=main&style=flat-square&label=Build&logo=github)](https://github.com/javidahmed64592/actions-template-rust/actions/workflows/build.yml)
[![Docs](https://img.shields.io/github/actions/workflow/status/javidahmed64592/actions-template-rust/docs.yml?branch=main&style=flat-square&label=Docs&logo=github)](https://github.com/javidahmed64592/actions-template-rust/actions/workflows/docs.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

# Actions - Template Rust

This repository provides reusable GitHub Actions for use by repositories deriving from:

- `template-rust`: <https://github.com/javidahmed64592/template-rust>
- `rust-base-server`: <https://github.com/javidahmed64592/rust-base-server>

It also has the [rulesets](#rulesets) that protect their `main` branches.

## Workflows

Every repository has the same workflows with the same job names, so that the same rulesets fit all of them. A job that doesn't apply, such as `npm-tests` without a frontend, skips its steps and passes.

| Workflow | Jobs | Used by |
| --- | --- | --- |
| `ci.yml` | `rust-validate`, `rust-code-check`, `rust-tests`, `rust-security-check`, `npm-code-check`, `npm-tests` | Every repository |
| `build.yml` | `build-frontend`, `build-release` | Every repository |
| `docs.yml` | `build-docs`, `publish-docs` | Every repository |
| `docker.yml` | `build-docker` | Servers with a Docker image |
| `release.yml` | `plan` | Every application. [dist](https://axodotdev.github.io/cargo-dist) generates it, so it doesn't use these actions |

Copy `ci.yml`, `build.yml` and `docs.yml` from [template-rust](https://github.com/javidahmed64592/template-rust/tree/main/.github/workflows), and `docker.yml` from [rust-base-server](https://github.com/javidahmed64592/rust-base-server/tree/main/.github/workflows).

## Rulesets

There is one ruleset for each workflow in [rulesets/](https://github.com/javidahmed64592/actions-template-rust/tree/main/rulesets), except for `ci.yml`, which has one for Rust and one for npm. They only allow squashed pull requests with passing checks and resolved conversations.

| Ruleset | Workflow | Add it to |
| --- | --- | --- |
| `CI - Rust` | `ci.yml` | Every repository |
| `CI - NPM` | `ci.yml` | Every repository |
| `Build - Rust` | `build.yml` | Every repository |
| `Docs` | `docs.yml` | Every repository |
| `Docker - Rust` | `docker.yml` | Repositories with that workflow |
| `Release - Rust` | `release.yml` | Repositories with that workflow |

`CI - NPM` and `Docs` are the same as in the Python repositories.

Add them in **Settings > Rules > Rulesets > New ruleset > Import a ruleset**, or with the [GitHub CLI](https://cli.github.com/):

```sh
gh api repos/<owner>/<repository>/rulesets --input "rulesets/CI - Rust.json"
```

**Only add a ruleset to a repository that has its workflow.** GitHub waits forever for a check that no job reports, which blocks every pull request.

## License

This project is licensed under the MIT License - see the [LICENSE](https://github.com/javidahmed64592/actions-template-rust/blob/main/LICENSE) file for details.
