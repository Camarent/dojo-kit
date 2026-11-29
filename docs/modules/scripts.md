---
paths: [scripts/]
summary: Repo build and check scripts (WASM build, whole check chain).
---
# scripts

## Purpose
Holds `scripts/build-wasm.sh`, the release build of `dojo-wasm`, plus the check chain, the example validator and the local CI mirror.

## Public surface
- `scripts/build-wasm.sh [cargo args]` - runs `cargo build --release -p dojo-wasm --target wasm32-unknown-unknown` with `--remap-path-prefix` flags so build-machine paths are not embedded; then overwrites remaining `/rustc/<hash>` strings in `dojo_wasm.wasm` in place (same length). Output: `$CARGO_TARGET_DIR` or `target/` + `wasm32-unknown-unknown/release/dojo_wasm.wasm`.

- `scripts/package-release.sh <tag> <out-dir>` - release build: runs `build-wasm.sh`, then `cargo build --release -p dojo-cli --target x86_64-unknown-linux-musl`, then `package-release-pack.sh` with the musl `dojo` and `dojo_wasm.wasm`. Exit 2 on wrong arg count.
- `scripts/package-release-pack.sh <tag> <out-dir> <dojo-bin> <wasm-file>` - no build; writes `<out-dir>/dojo-<tag>-linux-x86_64.tar.gz` and `.sha256` (one line `<sha>  <archive name>`). Archive root: `dojo`, `dojo.wasm`, `web/`, `THIRD_PARTY_NOTICES.md`. `web/` holds only git-tracked files that `web/bundle.json` lists (scripts, including `storage/http.js`, styles, licences, i18n packs) plus `web/index.template.html` and `web/bundle.json`. Reproducible: `tar --sort=name --owner=0 --group=0 --numeric-owner`, mtime from `SOURCE_DATE_EPOCH` (default: `git log -1 --format=%ct`), `gzip -n`. Exit 2 on wrong arg count. Layout for users: [README](../../README.md#using-a-release).

- `scripts/ci.sh` - local mirror of `.github/workflows/ci.yml`: runs `build-wasm.sh`, `npm ci`, `npm run lint`, `npm run audit:js`, `cargo clippy --workspace --all-targets -- -D warnings`, `validate-examples.sh`, `npm test`, `cargo audit`, `cargo deny check`, `cargo machete` in that order (step lines `scripts/ci.sh:17-26`); stops at the first failing step; prints `CI-LOCAL OK` on success.
- `scripts/ci-local.sh [ci.sh args]` - refuses unless `node` is on PATH and its major version is 24 or newer (`scripts/ci-local.sh:13`), then `exec`s `scripts/ci.sh` (`scripts/ci-local.sh:19`).
- `scripts/validate-examples.sh [course-dir...]` - runs `dojo validate <dir> --strict` on each dir; default `examples/demo examples/showcase examples/listening` (`scripts/validate-examples.sh:11`); exit 0 all clean, 1 a course has a warning or error, 2 a dir does not exist.
- `scripts/check-all.sh [--unit | --premerge | --smoke] [--with-course-gate] [--with-courses]` - modes `--unit` (build-wasm, cargo and node tests), `--premerge` (isolation proof of `--unit`), `--smoke` (wasm smoke, vectors drift, hooks-test, course tests); no flag runs the whole check chain (see [tests.md](tests.md#test-runs-scriptscheck-allsh-modes)): (build-wasm, `cargo test --workspace`, node tests (`modules/ja/tests/*.test.js`, `web/tests/*.test.js`, `tests/*.test.js`), wasm smoke, vectors no-op, hooks test), each step through `qrun.py` when `DOJO_QRUN` names it (agents export `DOJO_QRUN=<path to qrun.py>`; unset means plain run, untrimmed output); the cargo and node test steps run in parallel (each with its own `TMPDIR`) and both finish before the first failure is reported; later steps stop on red; prints `CHECK-ALL FAILED at <step>` or `CHECK-ALL OK`. `--with-course-gate` adds the course gate (off by default; gate path from `DOJO_COURSE_GATE`). `--with-courses` (off by default) then runs `scripts/course-test.sh` as its own step for each `workspace/*/` holding `course.json`; none found prints a line and stays green. Sets `GIT_CONFIG_*` safe.directory `*` if unset.
- `scripts/course-test.sh <course-dir> [node|python|all]` - generic course test runner: discovers all tests in the course (`*.test.js` for node, dirs with `test_*.py` for python; paths under `node_modules`, `.git`, `fixtures`, `dist`, `__pycache__`, `.venv`, `venv`, `site-packages` skipped) and runs them; each suite through `qrun.py` when `DOJO_QRUN` is set; `DOJO_KIT_ROOT` (node) and `DOJO_KIT_ROOT_PY` (python) choose the framework root; `DOJO_GIT_SAFE=1` sets safe.directory `*`. Before the node suites (modes `node` and `all`), when `course.json` exists, it runs `dojo validate <course-dir> --strict` (`scripts/course-test.sh:69`); any warning or error fails the run (exit 1). Exit 0 green, 1 a suite or the strict validate failed, 2 usage error or nothing found in an explicit mode.
>
## Invariants and gotchas
- Exits 1 if the repo root, `CARGO_HOME` or the rustc sysroot path contains a space (`tests/build-wasm-paths.test.js`).
- Run before `tests/wasm-smoke.js`, web tests and `dojo build`.
- `tests/ci-workflow.test.js` fails when a `scripts/ci.sh` step line does not appear verbatim in `ci.yml`: edit both together.

## Depends on / used by
- Depends on: `cargo`, `rustc`, `perl`; `ci.sh` also needs `node` 24+ and `npm`.
- Used by: the root `dojo` wrapper, `tests/`, `web/tests/loader.js`; `package.json` scripts (`test` runs `scripts/check-all.sh`); `.github/workflows/ci.yml` (`build-wasm.sh`, `validate-examples.sh`, `npm test`).
