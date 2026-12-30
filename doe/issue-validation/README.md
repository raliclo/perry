# Programs of the open performance issues against Node / 用未結案效能 issue 的程式與 Node 比較

This branch measures; it changes no compiler or runtime code and is not meant to be merged. For each issue it runs the
issue's own program and checks every claim or target written in the issue and its comments, so that a maintainer can
close what is solved and see what is left.
這個分支只做測量，沒有改動編譯器或執行期，也不打算合併。每個 issue 都執行它自己的程式，並逐一檢查 issue 與留言中的主張和目標，
讓維護者可以關閉已解決的項目，並看到還剩下什麼。

- `programs/<issue>/`: the programs. `cases.py` says for each one whether it is verbatim, from a comment, reconstructed, or our own untyped copy. / 程式；`cases.py` 註明每個程式是原文、出自留言、重建，或我們另做的未定型版本。
- `extract.py`: copied the verbatim programs out of the issue texts. / 從 issue 原文取出程式。
- `claims.py`: every claim with its limit. / 每項主張與門檻。
- `run.py`, `report.py`, `hw-info.sh`: runner, tables, machine data. / 執行、表格、機器資料。

## Builds compared / 比較的建置

| name | what |
|---|---|
| `main` | release build of upstream `main` ef21811780, default options / 預設選項 |
| `nofacts` | the same compiler with `--facts off` / 同一個編譯器，關閉全程式分析 |
| `old` | the official release v0.5.1665, compiled with LLVM 22 / 官方發行版 |
| `before` | `main` at 3e5c4b35ee, just before the fixes of 2026-12-29; only for #17617, #17663 and #18821 / 只用於這三個 issue |
| `node` | Node 26.12.1 |

All programs are compiled with `PERRY_NO_AUTO_OPTIMIZE=1`, as in the issues. / 編譯設定與 issue 相同。

## Rules, set before the first CI result / 在看到 CI 結果之前訂下的規則

- A claim is met when its limit holds in the default build, on x64 (Linux) **and** on arm64 (macOS). Where an issue has a row for "facts off", that row is a claim too. / 預設建置在 x64 與 arm64 都符合門檻才算達成；issue 若列出 facts off，也算一項主張。
- The limit is the target written in the issue or its comments. Where there is none, it is at most 1.25 times Node's time. / 門檻採用 issue 或留言寫的目標；沒有目標時，為 Node 時間的 1.25 倍以內。
- SOLVED: every claim is met. PARTLY: some are. NOT: none is. A claim these programs cannot decide (a package suite, a database) counts as open, so the issue is not SOLVED. / 全部達成為 SOLVED，部分為 PARTLY，全無為 NOT；無法用這些程式判定的主張算未完成。
- Untyped copies (`untyped.ts`) are extra information. They are reported but decide nothing, because the issues do not contain them. / 未定型版本只供參考，不影響判定。
- Time: the median of 10 rounds on one runner, Perry divided by Node on the same runner; then the median over 3 runners per architecture. Every round runs every case with every build in a new random order. The minimum is printed beside the median. / 同一台機器 10 輪的中位數相除，再取每個架構 3 台的中位數；每輪隨機交錯。
- Instructions: the difference of two sizes, so that start-up cancels. x64: callgrind. arm64: the processor's counter on an Apple M6 with the same binaries, because the macOS runners have no counter. / 以兩種大小相減，去除啟動成本。
- A run counts only when its output equals Node's, times left out. The loops use and print their result, and the row `#growth` shows the time for twice and four times the work, which would stay flat if a loop had been removed. / 輸出必須與 Node 相同；`#growth` 列顯示兩倍與四倍工作量的時間，用來確認迴圈沒有被刪除。
- N is larger than in the issue where Node's loop took only a few milliseconds there. This favours Node, whose compiled code then has more of the time. / 原本 Node 只跑幾毫秒的迴圈加大 N，這對 Node 有利。

## Repeat it / 重做

```sh
cargo build-perry --locked --release && scripts/gc_call_effects/sidecars.sh target/release
python3 doe/issue-validation/run.py compile main=$PWD/target/release/perry nofacts=$PWD/target/release/perry --bin /tmp/bin --only 14978
python3 doe/issue-validation/run.py measure --bin /tmp/bin --out /tmp/result.json --only 14978
```

## The run, and what differs from the rules / 執行結果與偏差

`RESULTS.md` is the output of `report.py` for https://github.com/raliclo/perry/actions/runs/52677054732 (commit 7dc0b54290b).
`RESULTS.md` 是該次執行的 `report.py` 輸出。

- One of the three macOS jobs was cancelled after about an hour without a log, so arm64 has 2 runners, not 3. The run is red for that reason. / 三個 macOS job 有一個被取消且沒有 log，因此 arm64 只有 2 台，整次執行也因此顯示失敗。
- v0.5.1665 has numbers on arm64 only. On x64 the workflow unpacked the release into one flat folder, where the wasm32 `libperry_runtime.a` replaced the native one, so nothing compiled. That is a mistake of this workflow, not of the release. / v0.5.1665 只有 arm64 的數字：workflow 把 x64 發行版解到同一個資料夾，wasm32 的 `libperry_runtime.a` 蓋掉原生版本。這是本 workflow 的錯，不是發行版的問題。
- Two open claims, the package checks of #10511 and #10871, were missing in `claims.py` and were added after the run. This changed #10871 from SOLVED to PARTLY. No limit was changed. / 執行後補上 #10511 與 #10871 漏列的套件檢查，#10871 因此由 SOLVED 改為 PARTLY；門檻沒有更動。
