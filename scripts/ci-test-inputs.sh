#!/usr/bin/env bash
# The test inputs the Workspace gate and the nightly full run fetch before their tests: the
# PhotoWaraq test corpora (PSD, PSD tools, ATN, EXR, HEIF, PngSuite) at a pinned PhotoWaraq commit,
# and the licensed PDF test fonts. Exports WARAQ_PSD_CORPUS and WARAQ_PDF_TEST_FONT_DIR through
# $GITHUB_ENV. Run from the repository root.
#
# A corpus already in .test-inputs/photowaraq/corpus (restored from the CI cache, which is keyed on
# this file) is used as it is, without the PhotoWaraq checkout and its xtask build.
set -euo pipefail

# The PhotoWaraq commit whose `cargo xtask corpus` pins the corpora. Changing it changes this file,
# which starts a new corpus cache entry.
photowaraq=74330157cb601573ae4523a95bb9132822fc3918
fetcher=.test-inputs/photowaraq

if [[ -z "$(ls -A "$fetcher/corpus" 2>/dev/null)" ]]; then
  rm -rf "$fetcher"
  mkdir -p "$fetcher"
  git -C "$fetcher" init --quiet
  git -C "$fetcher" remote add origin https://github.com/waraq-apps/PhotoWaraq.git
  git -C "$fetcher" fetch --quiet --depth=1 origin "$photowaraq"
  git -C "$fetcher" checkout --quiet --detach FETCH_HEAD
  (cd "$fetcher" && cargo xtask corpus --psd --psd-tools --atn --exr --heif --pngsuite)
fi
mkdir -p corpus
cp -a "$fetcher/corpus/." corpus/

python scripts/test-fetch-pdf-test-fonts.py
python scripts/fetch-pdf-test-fonts.py "$RUNNER_TEMP/waraq-pdf-test-fonts"

printf 'WARAQ_PSD_CORPUS=%s\n' "$GITHUB_WORKSPACE/$fetcher/corpus" >> "$GITHUB_ENV"
printf 'WARAQ_PDF_TEST_FONT_DIR=%s\n' "$RUNNER_TEMP/waraq-pdf-test-fonts" >> "$GITHUB_ENV"
