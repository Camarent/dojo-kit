# Release

The release archive is built by `.github/workflows/release.yml`. It runs on every push of a tag that matches `v*`.

Version bump, CHANGELOG, tag and release page are the generic release step. The rules are in claude-safe's `docs/release.md`; this repo does not copy them. Commits of type `docs` or `chore` do not release: only a `v*` tag does.

## What the workflow builds

1. `build` job: `scripts/package-release.sh <tag> dist` builds the musl `dojo` CLI and the WASM bundle, then packs them into `dist/dojo-<tag>-linux-x86_64.tar.gz` with a `.sha256` file next to it.
2. Smoke test (still in `build`): the archive is unpacked into an empty directory and `./dojo build` runs on `examples/showcase`. The job fails unless `out/showcase/index.html` exists.
3. `publish` job: downloads the `dist/` artifact and attaches its files to the GitHub release for the tag.

## Publish

The tag push creates the release page through the pipeline, so the page may not exist yet when `publish` starts. `publish` waits up to 5 minutes for the release page (polls `gh release view` every 10 seconds). Then it runs `gh release upload <tag> dist/* --clobber`, which replaces any file of the same name already on the release.
