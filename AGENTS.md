<!--
SPDX-FileCopyrightText: Copyright 2026 Heinz Wiesinger, Amsterdam, The Netherlands
SPDX-License-Identifier: MIT
-->

# php-json5, for coding agents

PHP extension in Rust (ext-php-rs) that provides `json5_decode()`, a JSON5
counterpart to PHP's `json_decode()`.

- One piece of work at a time, on a branch of its own, with a draft pull
  request opened with the first push. When it's done, summarise the result
  (including open issues), mark the pull request ready for review and stop
  for review.
- Keep semantically different changes in separate commits.
- Tests are mandatory. Before committing, run the checks (`ec` is
  editorconfig-checker), build and run the tests. The extension has to be
  loaded explicitly, otherwise every test fails with "undefined function
  json5_decode()":

  ```sh
  cargo fmt --check
  cargo clippy -- -D warnings
  ec
  typos
  reuse lint
  cargo build
  ./run-tests.php -n -d extension=$PWD/target/debug/libphp_json5.so -q --show-diff tests
  ```

- After changing a workflow, `zizmor --offline .github` must pass. Pin
  actions to a commit, with the version in a comment.
- Licence: MIT. New files get SPDX headers (`reuse annotate`), or an entry in
  `REUSE.toml` if they can't carry one, like the tests. Tests adapted from
  php-src are under PHP-3.01.
- Don't change `run-tests.php`, it's copied from php-src.
- Commit messages and pull request descriptions must not link to agent
  sessions: the repository is public and the links are useless to anyone
  else.
