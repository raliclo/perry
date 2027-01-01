#!/usr/bin/env bash
# apps.sh OUT [PERRY_DIR]: every program of the baseline in OUT, the folder it will run in: the compiled server keeps its path. The Node side always; compiled with PERRY_DIR/perry when it is given.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); mkdir -p "$1"; out=$(cd "$1" && pwd); perry=${2:+$2/perry}
cp -R "$here"/kit/. "$out"; cd "$out"; npm ci --ignore-scripts --no-audit --no-fund
src=$(mktemp -d); cp -R "$here"/next/. "$src"; cd "$src"
node -e 'const f="package.json",p=JSON.parse(fs.readFileSync(f));p.perry={nativeAddons:["@img/sharp-linux-"+process.arch]};fs.writeFileSync(f,JSON.stringify(p,null,1))'
npm ci --ignore-scripts --no-audit --no-fund
npx next build --webpack; cp -R .next/static .next/standalone/.next/static; cp -R public .next/standalone/public; cp -R .next/standalone "$out/next"
node "$here/lean-next.mjs" "$out/next"
[ -n "$perry" ] || exit 0
export PERRY_RUNTIME_DIR=$2 PERRY_NO_AUTO_OPTIMIZE=1 PERRY_NO_CACHE=1 PERRY_KEEP_SYMBOLS=1
cd "$out"
"$perry" compile --facts off rows.ts -o rows > rows.log 2>&1 || { tail -30 rows.log; exit 1; }
for p in server small react pg; do
  "$perry" compile --facts off $p.cjs -o $p --define 'process.env.NODE_ENV="production"' > $p.log 2>&1 || { tail -30 $p.log; exit 1; }
done
cd next; start=$SECONDS
PERRY_MODULE_JOBS=3 PERRY_CODEGEN_UNIT_JOBS=1 /usr/bin/time -v "$perry" compile --facts off --no-auto-optimize server.js -o server-perry \
  --define 'process.env.NODE_ENV="production"' --define process.env.NEXT_RUNTIME=undefined --define process.env.__NEXT_EXPERIMENTAL_REACT=undefined --define process.env.TURBOPACK=undefined > ../next.log 2>&1 || { tail -60 ../next.log; echo "::error::the Next sample did not compile"; exit 1; }
echo "the Next sample compiled in $(((SECONDS - start) / 60)) minutes"; grep 'Maximum resident' ../next.log
