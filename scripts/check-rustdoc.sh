#!/usr/bin/env bash
# Rustdoc broken-link gate: builds the docs of every workspace crate (no dependencies) and fails
# on a broken intra-doc link, e.g. [`missing`] pointing at no item.
# Usage: scripts/check-rustdoc.sh   (run from anywhere; cd's to the framework root)
# Exit: 0 every intra-doc link resolves, otherwise the exit code of cargo doc.
set -euo pipefail

FW_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$FW_ROOT"

export RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links"
cargo doc --workspace --no-deps
