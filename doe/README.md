# Servers on the new collector

A designed experiment on public CI runners, started by a push to `doe/newgc-servers-0101` (`.github/workflows/doe-newgc-servers.yml`).
It compares commit edc011326f5 (the last one with the old, moving collector) with d43aaf0f40b (#18725, the page heap), one commit later,
with Node beside them, on x64 and arm64. Both builds run in the same job, in random order. All data is invented.

The programs are those of `doe/baseline-1231`, plus `kit/small.cjs` (a small service with one timer) and `kit/rows.ts`.
`measure.py` explains its phases and the variants of the arms.
