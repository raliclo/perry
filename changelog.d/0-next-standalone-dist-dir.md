- **Next.js standalone builds with a custom `distDir`.** `perry compile` found a
  standalone `server.js`'s page, route and chunk modules only under
  `.next/server`, so a Next app whose next.config sets `distDir` compiled
  without them and every route failed at run time. The compile now reads
  `config.distDir` from the `required-server-files.json` the build writes into
  its output directory (falling back to `.next` when there is none), seeds
  `<distDir>/server/**`, and treats those modules as Next.js server modules for
  the path-module table and the `AsyncLocalStorage` seed. A
  `required-server-files.json` without a string `config.distDir` is a compile
  error naming the file.
