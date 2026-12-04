#!/bin/sh
# Puts everything an installation needs at run time into one folder: the program and the files
# it reads. Run `npm run build` and `cargo build --release` first.
#
#   scripts/package.sh <program> <folder>
set -eu

program=${1:?"the built program, such as target/release/crust-cms"}
folder=${2:?"the folder to fill"}
root=$(cd "$(dirname "$0")/.." && pwd)

if [ ! -f "$root/public/build/manifest.json" ]; then
    echo "The admin's interface isn't built. Run: npm run build" >&2
    exit 1
fi

rm -rf "$folder"
mkdir -p "$folder/resources" "$folder/storage/app/public" "$folder/storage/app/private" "$folder/storage/logs"

cp "$program" "$folder/crust-cms"
chmod 755 "$folder/crust-cms"

cp -R "$root/public" "$root/docs" "$root/content" "$folder/"
cp -R "$root/resources/views" "$folder/resources/"
cp "$root/.env.example" "$root/LICENSE.md" "$root/THIRD-PARTY-LICENSES.md" "$folder/"

# Left behind by a running `npm run dev`; with it, pages would look for the dev server.
rm -f "$folder/public/hot"
