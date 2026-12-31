#!/usr/bin/env bash
# The programs of the experiment, from published packages; run from the repository root.
set -euo pipefail
root=$PWD; mkdir -p doe/src; cp tests/parity/language/array-buffer/resizable-arraybuffer.ts doe/src/issue.ts; echo 'console.log(1)' > doe/src/one.ts
d=$(mktemp -d); cd "$d"; echo '{"private":true,"type":"module"}' > package.json
npm i --no-audit --no-fund --ignore-scripts esbuild@0.25.12 zod@4.1.13 three@0.170.0 > /dev/null; node node_modules/esbuild/install.js
cat > zod-in.mjs <<'J'
import * as z from "zod";
const User = z.object({ id: z.number(), name: z.string().min(2), tags: z.array(z.string()) });
console.log(JSON.stringify(User.parse({ id: 1, name: "ann", tags: ["a"] })));
console.log(User.safeParse({ id: "1", name: "a", tags: [] }).success);
J
cat > three-in.mjs <<'J'
import * as T from "three";
const v = new T.Vector3(1, 2, 3).applyMatrix4(new T.Matrix4().makeRotationX(0.5));
console.log(v.x.toFixed(4), v.y.toFixed(4), v.z.toFixed(4));
const g = new T.BoxGeometry(1, 2, 3); g.computeBoundingSphere();
console.log(g.boundingSphere.radius.toFixed(4), Object.keys(T).length);
J
for n in zod three; do node_modules/.bin/esbuild $n-in.mjs --bundle --format=esm --outfile="$root/doe/src/$n.mjs" --log-level=warning; done
cd "$root"; wc -l doe/src/*
