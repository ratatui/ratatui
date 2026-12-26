#!/bin/bash

# This script is used to generate the images for the examples README
# It requires the following tools:
# - cargo: https://doc.rust-lang.org/cargo/getting-started/installation.html
# - gh: https://github.com/cli/cli
# - git: https://git-scm.com/
# - betamax: https://github.com/joshka/betamax

# Exit on error. Append "|| true" if you expect an error.
set -o errexit
# Exit on error inside any functions or subshells.
set -o errtrace
# Do not allow use of undefined vars. Use ${VAR:-} to use an undefined VAR
set -o nounset
# Catch the error in case mysqldump fails (but gzip succeeds) in `mysqldump |gzip`
set -o pipefail
# Turn on traces, useful while debugging but commented out by default
# set -o xtrace

# ensure that running each example doesn't have to wait for the build
for app in *; do
    cargo build -p "$app"
done

for tape_path in examples/vhs/*.tape; do
    betamax run "$tape_path" --quiet
    # most tapes write a gif, but some write a webp. release-header only writes a screenshot
    image_path=$(sed -n 's/^Output "\(.*\)"/\1/p' "$tape_path")
    [[ -n "$image_path" ]] || continue
    image_file=$(basename "$image_path")
    # this can be pasted into the examples README.md
    echo "[${image_file}]: https://github.com/ratatui/ratatui/blob/images/examples/${image_file}?raw=true"
done

git switch images
git pull --rebase upstream images
cp target/*.gif target/*.webp examples/
git add examples/*.gif examples/*.webp
git commit -m 'docs(examples): update images'
gh pr create
git sw -
