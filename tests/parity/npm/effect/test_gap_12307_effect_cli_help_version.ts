// #12307: an Effect v4 CLI must render help and print its version.
//
// Filed against effect 4.0.2 + @effect/platform-node 4.0.2: `hello` worked,
// but `-h`, `hello --help` and `--version` died with
// "TypeError: getParser is not a function" (Schema parser compile), and no
// arguments died with "Constructor adapter can only throw schema issues"
// wrapping the same cause. Same source, same invocations as the issue, driven
// through Command.runWith so the runner needs no argv.
import * as NodeServices from "@effect/platform-node/NodeServices";
import * as Console from "effect/Console";
import * as Effect from "effect/Effect";
import * as Command from "effect/cli/Command";

const hello = Command.make("hello", {}, () => Console.log("world"));
const cli = Command.make("cli").pipe(Command.withSubcommands([hello]));
const run = Command.runWith(cli, { version: "1.0.0" });

const cases: ReadonlyArray<ReadonlyArray<string>> = [
  ["hello"], ["-h"], ["hello", "--help"], ["--version"], [],
];

const program = Effect.gen(function* () {
  for (const args of cases) {
    yield* Console.log(`### [${args.join(" ")}]`);
    const exit = yield* Effect.exit(run(args));
    yield* Console.log(`exit=${exit._tag}`);
  }
});

Effect.runPromise(program.pipe(Effect.provide(NodeServices.layer))).then(
  () => console.log("done"),
  (e) => console.log("FAILED", String(e)),
);
