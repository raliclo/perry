# raliclo/perry-fork 待辦 / fork to-do

這份清單只屬於私有 fork `raliclo/perry-fork`,不送上游。記錄在實際使用 Perry 時遇到、
還沒解決的問題;已回報上游的附上 issue 編號。
This list belongs to the private fork `raliclo/perry-fork` only and is not sent upstream. It
tracks open problems found while using Perry for real; the ones reported upstream carry the
issue number.

## Web 目標:OpenFarm #helpme 原型遇到的缺口 / Web target: gaps hit by the OpenFarm #helpme prototype

背景:2026-11-15 用本 fork 整合版(main `219f3d0592` 起)以 `--target web` 把 OpenFarm 的
#helpme 頁重寫成 Perry 版(OpenFarm 沙箱 clone `side-project/openfarm-perry`,分支
`perry-helpme`,說明見該分支的 `perry/README.md`)。頁面已繞過下列缺口;每一項要嘛在上游修好,
要嘛確認繞法可以長期保留。
Context: on 2026-11-15 OpenFarm's #helpme page was rebuilt with this fork's integration build
(main `219f3d0592` onward), `--target web` (OpenFarm sandbox clone `side-project/openfarm-perry`,
branch `perry-helpme`; see that branch's `perry/README.md`). The page works around the gaps
below; each must either be fixed upstream or have its workaround confirmed as permanent.

- [ ] **web 上直接寫 `location`、`window`、`document` 讀到 undefined** —— **尚未驗證、尚未回報**。
      原型 agent 在 Chrome 中觀察到:`typeof location` 為 `undefined`,編譯器警告「unknown
      identifier … resolved by name on globalThis」,但 `globalThis.location` 正常。
      下一步:在真的瀏覽器親自重現(Node 測試工具沒有 `location`,無法用來驗證),屬實再開 issue 並修。
      繞法:`const host: any = globalThis`。
      **bare `location`, `window`, `document` read undefined on web** — **not yet verified, not
      yet filed**. The prototype agent saw it in Chrome: `typeof location` is `undefined` and the
      compiler warns "unknown identifier … resolved by name on globalThis", while
      `globalThis.location` works. Next: reproduce in a real browser (the Node harness has no
      `location`, so it cannot verify this); if it holds, file and fix it.
      Workaround: `const host: any = globalThis`.
- [ ] **同源 `Link` 只做 `pushState`,頁面不會換** —— typings 有記載,屬於設計。
      決定是否要提供「整頁導覽」的選項。繞法:`routerOnChange` 裡呼叫 `location.assign`。
      **a same-origin `Link` only calls `pushState`; the page does not change** — documented in
      the typings, by design. Decide whether a full-navigation option is wanted.
      Workaround: `location.assign` inside `routerOnChange`.
- [ ] **每個 VStack 預設 `flex:1 1 0%; overflow:auto`,巢狀時內容被裁掉** —— 屬於設計。
      決定是否改預設值或提供選項。繞法:CSS 覆寫,或 `widgetSetHugging(w, 1)`。
      **every VStack defaults to `flex:1 1 0%; overflow:auto`, so nested stacks clip their
      content** — by design. Decide whether to change the default or offer an option.
      Workaround: override in CSS, or `widgetSetHugging(w, 1)`.

## 修 #14739 / #14740 時發現、main 上本來就錯的 / Found while fixing #14739 / #14740, already wrong on main

修正 agent 在 upstream/main `64257c3159` 的 web 目標上實測到,尚未回報上游、尚未修。
Measured by the fix agent on upstream/main `64257c3159`, web target; not yet filed or fixed.

- [ ] 只有欄位初始值的 Error 子類別(`class E extends Error { code = 5 }`),`new E("m").message`
      讀到 `""`;`String(subclassInstance)` 得到 `[object Object]`。
      An Error subclass with only field initializers (`class E extends Error { code = 5 }`):
      `new E("m").message` reads `""`, and `String(subclassInstance)` gives `[object Object]`.
- [ ] 物件字面量裡的 getter(`{ get message() { … } }`)在 web 上,任何鍵都讀到 `undefined`。
      A getter in an object literal (`{ get message() { … } }`) reads `undefined` on web, for any key.
- [ ] `--target js` 也把 `textSetFontWeight` 送到兩個參數的 bridge(`perry-codegen-js`),
      和 #14740 同樣的錯置;#14746 只修了 web。
      `--target js` also routes `textSetFontWeight` to its two-argument bridge (`perry-codegen-js`),
      the same mix-up as #14740; #14746 fixes only the web target.

## L 尺寸 bug 審查時發現 / Found during the L-size bug review (2026-11-15)

審查 agent 在 upstream/main `64257c3159`(原生,macOS arm64)上觀察到,尚未回報上游、尚未修。
Seen by the review agent on upstream/main `64257c3159` (native, macOS arm64); not yet filed or fixed.
Review: `issues/REVIEW-L-bugs.md` (local, not committed); repros in the session scratchpad `lreview/`.

- [ ] `Object.prototype.toString.call(new MessageChannel())` 回傳 `[object Object]`,Node 為
      `[object MessageChannel]`。
      `Object.prototype.toString.call(new MessageChannel())` gives `[object Object]`; Node gives
      `[object MessageChannel]`.
- [ ] #11043 HostAddress 重現程式的一個 CJS 變體(`"use strict"` 加 `defineProperty(exports)`)以
      SIGTRAP 結束、沒有任何輸出;尚未在 PR #14744 的修正上重測。
      A CJS variant of the #11043 HostAddress repro (`"use strict"` plus `defineProperty(exports)`)
      exits with SIGTRAP and prints nothing; not re-tested with PR #14744's fix.
- [ ] #11043 mongodb:套上 PR #14744 之後,下一個錯誤是 `ConnectionPool.close` 裡的
      `value is not a function`,尚未調查。
      #11043 mongodb: with PR #14744 applied, the next failure is `value is not a function` in
      `ConnectionPool.close`; not investigated.
