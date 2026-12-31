# CI

- `ci.yml` runs on pull requests and pushes to `main`, with stable Rust. The
  jobs `test (macos-latest)` and `test (ubuntu-latest)` run the tests of the
  workspace and `cargo package`. `lint` runs rustfmt and clippy on the
  workspace and on the fuzz workspace, and builds the documentation without
  warnings. `tables` runs the generator with a fresh download and fails when
  `src/tables.rs` differs from its output.
- `semver.yml` runs on a pull request that changes `src/`, `Cargo.toml`, or the
  workflow itself, and again when the title or the body is edited. Its job
  `semver` compares the public API of the crate with that of the base commit
  through cargo-semver-checks, and fails on a breaking change. A pull request
  that breaks the API on purpose has `!` before the colon of its title, such as
  `feat!: ...`, and the job then passes and lists the break in its log. The tool
  does not compare the types of parameters and of return values. `.mergify.yml`
  holds a pull request back while the job runs and when it fails, and not when
  the job does not run. The job is skipped on the pull requests that Mergify
  opens for the queue. Dependabot does not update the versions in the workflow.
  Update the version and the checksum of cargo-semver-checks together with the
  version of Rust, because a release of the tool reads the rustdoc output of
  certain versions of Rust only.
- `codeql.yml` runs CodeQL on the Rust sources and the workflow files, for pull
  requests to `main` and pushes to `main`. Its jobs are `Analyze (actions)` and
  `Analyze (rust)`.
- `cflite_pr.yml`, `cflite_batch.yml`, and `cflite_cron.yml` build the fuzz
  targets `normalize` and `charset` with ClusterFuzzLite from
  `.clusterfuzzlite/` and run them with AddressSanitizer. `cflite_pr.yml` runs
  for 600 seconds on a pull request that changes `src/`, `fuzz/`,
  `.clusterfuzzlite/`, `Cargo.toml`, `Cargo.lock`, or one of the three
  workflows. `cflite_batch.yml` fuzzes for 600 seconds once a day, and
  `cflite_cron.yml` prunes the corpus and measures the coverage once a day.
- `bench.yml` runs when the `benchmark` label is put on a pull request, and
  again on every push while the label stays, on macOS arm64 and Linux x86-64.
  It copies `benches/speed.rs` of the head into the base, builds both, and runs
  them in turn with `.github/bench/compare.py`, which writes the least time of
  each side to the job summary. It does not gate merging.
- `pr-body.yml` runs when a pull request is opened, edited, reopened, or pushed
  to. It removes the lines that match `.github/pr-body/attribution.jq` from the
  body. It does not gate merging.
- `release.yml` runs when a tag shaped like `1.2.3` is pushed, in the `release`
  environment. It checks that the tag is `version` of `Cargo.toml` and
  publishes the crate to crates.io through Trusted Publishing. A run started by
  hand passes `--dry-run` unless its `dry_run` input is turned off.
- `.github/dependabot.yml` opens weekly grouped updates for the workspace, the
  fuzz workspace, and the GitHub Actions. An action is pinned to a commit hash
  with its release in a trailing comment.

`.mergify.yml` protects `main` and queues squash merges. Both wait for the
`test`, `lint`, `tables`, and `Analyze` jobs, and the queue also waits for
`PR (address)` of `cflite_pr.yml` when a pull request changes a path that starts
it. A new job that should gate merging needs its name in `ci_checks`. A pull
request that someone other than `riya-amemiya` opened waits for an approving
review from `riya-amemiya`, except one by Dependabot whose commits are all
verified, authored by Dependabot or Mergify, and committed by
`noreply@github.com`. `conflict_resolvers` lets Mergify merge `main` into a pull
request that conflicts with it when it can settle every file, so fetch the
branch before pushing to it again.
