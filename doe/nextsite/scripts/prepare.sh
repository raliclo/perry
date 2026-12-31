#!/usr/bin/env bash
# Fetch one demo, move it to the latest Next and React, and build it as a standalone server.
# 取得一個示範站、升級到最新的 Next 與 React,並建置成 standalone 伺服器。
#   scripts/prepare.sh <name> <work-dir>
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd); name=$1; mkdir -p "$2"; work=$(cd "$2" && pwd)
get() { jq -r --arg n "$name" ".[]|select(.name==\$n)|$1 // empty" "$here/sites.json" | tr -d '\r'; } # jq on Windows ends lines with CR / Windows 的 jq 會多出 CR
repo=$(get .repo); ref=$(get .ref); src=$work/src
git init -q "$src"; git -C "$src" fetch -q --depth 1 "https://github.com/$repo.git" "$ref"; git -C "$src" checkout -q FETCH_HEAD; cd "$src"; git log -1 --format="$name $repo %H"
# One flat npm tree for every site: symlinked stores and patched lockfiles differ between package managers.
# --force still installs peer packages; --legacy-peer-deps leaves them out. / --force 仍會安裝 peer 套件。
# 全部用 npm 安裝成扁平的 node_modules,避免各套件管理程式的差異。
rm -f pnpm-lock.yaml yarn.lock package-lock.json bun.lock .npmrc .yarnrc.yml; npm pkg delete packageManager scripts.preinstall scripts.prepare engines 2>/dev/null || true
npm install --force --no-audit --no-fund --loglevel=error
[[ $(get .latest) == true ]] && npm install --force --no-audit --no-fund --loglevel=error next@latest react@latest react-dom@latest
npm ls next react react-dom --depth=0 || true
# An ES module named .js in a CommonJS package: webpack reads it as empty. / CommonJS 專案裡用 ES 寫法的 .js 設定,webpack 會讀成空的。
if [[ -f postcss.config.js && $(jq -r .type package.json | tr -d "\r") != module ]] && grep -q "^export default" postcss.config.js; then mv postcss.config.js postcss.config.mjs; fi
case $name in
  material-kit) # server pages that hand a link component to a button must be client pages in React 19 / React 19 不能從伺服器頁傳函式給按鈕
    for p in $(grep -rlE "component=\{RouterLink\}" src --include='*.tsx'); do head -3 "$p" | grep -q "use client" || { sed -i '/export const metadata/d' "$p"; sed -i "1i 'use client';" "$p"; echo "client page: $p"; }; done ;;
  saas-starter) # payments go to the local stripe-mock, never to Stripe / 付款只連本機的 stripe-mock
    sed -i "s|apiVersion: '[^']*'|host: '127.0.0.1', port: 12111, protocol: 'http'|" lib/payments/stripe.ts; grep -n "12111" lib/payments/stripe.ts
    printf 'POSTGRES_URL=postgresql://postgres:postgres@127.0.0.1:5432/postgres\nSTRIPE_SECRET_KEY=sk_test_123\nSTRIPE_WEBHOOK_SECRET=whsec_test\nBASE_URL=http://localhost:4100\nAUTH_SECRET=ci-only-not-a-secret-0123456789abcdef\n' > .env ;;
esac
# Keep the site's own config and only force what the test needs. / 保留原設定,只強制測試需要的項目。
base=$(ls next.config.* 2>/dev/null | head -1 || true)
cfg=next.config.mjs; [[ $base == *.ts ]] && cfg=next.config.ts # Next compiles a .ts config, so JSON imports and __dirname keep working / .ts 設定由 Next 編譯
if [[ $cfg == *.ts ]]; then mv "$base" base.next.config.ts; imp="import own from './base.next.config';"; elif [[ -n $base ]]; then own="base.next.config.${base##*.}"; mv "$base" "$own"; imp="import own from './$own';"; else imp='const own = {};'; fi
cat > $cfg <<JS
$imp
const real = (own as any)?.default ?? own;
export default async (phase: any, ctx: any) => { const c = typeof real === 'function' ? await real(phase, ctx) : real; const { eslint, ...rest } = c ?? {};
  if (rest.experimental) { const { ppr, clientSegmentCache, ...exp } = rest.experimental; rest.experimental = exp; } // removed in Next 16 / Next 16 已移除
  return { ...rest, output: 'standalone', distDir: '.next', outputFileTracingRoot: process.cwd(), typescript: { ...rest.typescript, ignoreBuildErrors: true } }; };
JS
[[ $cfg == *.ts ]] || sed -i 's/(own as any)/own/; s/phase: any, ctx: any/phase, ctx/' $cfg
pre=$(get .pre); [[ -z $pre ]] || bash -c "$pre"
# For the experiment: this page is rendered for each request.
for p in ${DYNAMIC:-}; do echo 'export const dynamic = "force-dynamic";' >> "$p"; done
NEXT_TELEMETRY_DISABLED=1 npx next build --webpack
cp -R .next/static .next/standalone/.next/static; [[ -d public ]] && cp -R public .next/standalone/ || true; [[ -f .env ]] && cp .env .next/standalone/ || true
for l in LICENSE LICENSE.md license.md LICENCE COPYING; do [[ -f $l ]] && cp "$l" .next/standalone/; done # the packed server is a public copy / 打包的伺服器是公開副本,附上授權
ls .next/standalone | grep -iE '^(licen[sc]e|copying)' || { echo "no licence file in $repo"; exit 1; }
echo "server modules: $(find .next/standalone/.next/server -name '*.js' | wc -l) chunks, $(find .next/standalone/node_modules -name '*.js' | wc -l) node_modules files"
