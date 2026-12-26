# Actions - Template Rust

Shared GitHub Actions for repositories made from [template-rust](https://github.com/javidahmed64592/template-rust) and [rust-base-server](https://github.com/javidahmed64592/rust-base-server), and the rulesets that protect them. [actions-template-python](https://github.com/javidahmed64592/actions-template-python) does the same for the Python repositories.
They use these actions at `@main`, so **a merge here changes CI in all of them straight away.**

## Layout

Each action is a composite action in `actions/<group>/<name>/action.yml`:

- `setup/` - Install Rust, Node.js and the frontend's dependencies, and check whether there is a frontend
- `ci/` - Checks, tests and security scans for Rust and npm
- `build/` - Build the frontend and the release
- `docker/` - Start, check and stop the containers
- `docs/` - Build and publish the documentation

`rulesets/` has a file for each ruleset, to import on GitHub. The README says which repository needs which.

`src/lib.rs` is a small package that the actions run on in this repository's own CI. Its documentation is the README, and its tests check that the rulesets only require jobs that exist. **The npm and `docker` actions aren't tested here,** so try changes to them in another repository by pointing its workflow at your branch.

## What the Actions Expect

- One Rust package, in the root of the repository, with `Cargo.lock` committed and a `deny.toml`.
- The frontend is in `frontend/`. If it has a `package.json`, its jobs run. It needs the `type-check`, `lint`, `format` and `build` scripts, and its tests run if it has a `test` script.
- `lint` and `format` only check. The fixing versions are `lint:fix` and `format:fix`.
- `npm-code-check` also runs `npm audit`, and fails on high or critical vulnerabilities. Set its `audit-level` input to change that.
- The version matches in `Cargo.toml`, `Cargo.lock` and the frontend's `package.json` and `package-lock.json`.
- `setup-rust` turns compiler warnings into errors for the whole job.
- The Docker image serves `/api/health` and the frontend. Projects that need extra Docker Compose files set `COMPOSE_FILE` for the whole job.

## Conventions

- **Job names are the interface between the workflows and the rulesets.** Every repository uses the same ones. Renaming one blocks every pull request until the rulesets change too.
- A job that doesn't apply to a repository skips its steps and passes, so that every repository can have the same workflows and rulesets.
- Rulesets on GitHub don't update from the files here. Change both.
- Keep inputs optional with a default, so that existing workflows carry on working.
- Use `shell: bash` on every `run` step, and end each with a short `✅` message.
- Name actions after what they do, and fill in `name` and `description`.
