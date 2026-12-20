#!/usr/bin/env bash
# Full builds and core tests for every platform. Full QA runs it (BUILD_CMD and REGRESSION_CMD in
# .devflow/qa.conf); it runs on the developer's Mac, once per epic, not on pull requests.
#
#   scripts/full-build.sh build [macos|linux|windows ...]   release build of macOS (the interface, then the desktop shell) and of
#                                                          the core on Linux, type check of the core for Windows
#   scripts/full-build.sh tests [macos|linux ...]          core tests on macOS and on Linux
#
# Without a platform every one of the mode runs. Linux runs in a container (docker, colima or
# similar). Windows is only compiled: there is no Windows machine to run the tests on.
# Exit code: 0 when every step passed, 1 when one failed, 2 for a wrong call.
set -u
cd "$(dirname "$0")/.." || exit 2

IMAGE=${FULL_BUILD_IMAGE:-rust:1.97-slim}
VOLUME=${FULL_BUILD_VOLUME:-zero-trust-ai-sandbox-linux-target}
# The tools of the build are not core; their tests run in the quick layer, on `develop` after a merge.
CORE_TESTS="--workspace --exclude workspace-checks --exclude task-check"
# The desktop shell is a macOS application (E01-T07): Linux and Windows build and test the core only, which also
# needs none of the system libraries of the web view.
SHELL_CRATE="--exclude app-tauri"

mode=${1:-}
[ $# -gt 0 ] && shift
case "$mode" in
  build) all="macos linux windows" ;;
  tests) all="macos linux" ;;
  *) echo "usage: scripts/full-build.sh build|tests [platform ...]" >&2; exit 2 ;;
esac
platforms=${*:-$all}

# The repository is mounted read-only; the build output goes to a named volume that is kept
# between runs. Paths inside the container are always /work, so the cache stays valid.
in_linux() {
  docker run --rm -v "$PWD":/work:ro -v "$VOLUME":/target -e CARGO_TARGET_DIR=/target -w /work "$IMAGE" "$@"
}

failed=0
step() {
  local name=$1; shift
  echo "== $name: $*"
  if "$@"; then echo "PASS $name"; else echo "FAIL $name"; failed=1; return 1; fi
}

for platform in $platforms; do
  case "$mode:$platform" in
    # The shell embeds the built interface: without it the build would hold a placeholder page (E01-C42).
    build:macos)   step ui-build pnpm --dir ui build && step macos-build cargo build --workspace --release --locked ;;
    build:linux)   step linux-build in_linux cargo build --workspace $SHELL_CRATE --release --locked ;;
    build:windows) step windows-build cargo check --workspace $SHELL_CRATE --target x86_64-pc-windows-msvc --locked ;;
    tests:macos)   step macos-tests cargo test $CORE_TESTS --locked ;;
    tests:linux)   step linux-tests in_linux cargo test $CORE_TESTS $SHELL_CRATE --locked ;;
    *) echo "unknown platform for $mode: $platform" >&2; exit 2 ;;
  esac
done
exit "$failed"
