// The page side of app-web.ts's `declare function`s, on __ffiImports (Perry) and globalThis (twin).
import { createElement, useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
const S = {
  h_el: (...args) => createElement(...args),
  h_list: () => [],
  h_push: (list, item) => { list.push(item); },
  h_state: (init) => useState(init),
  h_get: (state) => state[0],
  h_set: (state, value) => state[1](value),
  h_effect: (fn, dep) => useEffect(() => { fn(); }, [dep]),
  h_title: (text) => { document.title = text; },
  h_value: (event) => event.target.value,
  h_mount: (App) => {
    const host = document.createElement("div");
    host.id = "root";
    document.body.appendChild(host);
    createRoot(host).render(createElement(App, null));
  },
};
globalThis.__ffiImports = S;
Object.assign(globalThis, S);
