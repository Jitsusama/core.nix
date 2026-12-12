# shellcheck shell=bash
# Builds the kit every live site shares (site.nix says where it's mounted):
# typechecks it at its strictest, runs its tests, compiles it to the
# browser's modules, and writes each of its sheets without its comments.
# usage: kit.sh <tsc> <node> <esbuild> <bare-sheet.sh> <kept-comments.sh> <kit> <out>
set -euo pipefail

tsc=$1 node=$2 esbuild=$3 bare_sheet=$4 kept_comments=$5 kit=$6 out=$7

cp -r "${kit}" kit
chmod -R u+w kit
cd kit
"${tsc}" -p tsconfig.json
"${node}" --test --test-reporter=spec tests/*.test.ts
"${tsc}" -p tsconfig.json --noEmit false --outDir "${out}/kit"

# A page links the sheet of the one head it wears, and each ends with what
# every page's list of keys and empty places draw (panel.css).
cat head.css panel.css >first-head.css
cat quiet-head.css panel.css >redrawn-head.css
bash "${bare_sheet}" "${esbuild}" switch.css "${out}/kit/switch.css"
bash "${bare_sheet}" "${esbuild}" first-head.css "${out}/kit/head.css"
bash "${bare_sheet}" "${esbuild}" redrawn-head.css "${out}/kit/quiet-head.css"
bash "${bare_sheet}" "${esbuild}" ask.css "${out}/kit/ask.css"
# The redrawn head's sprig is a drawing its sheet masks with, served beside it.
cp sprig.svg "${out}/kit/sprig.svg"

bash "${kept_comments}" "${out}"/kit/*.js
