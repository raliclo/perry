// The deprecated `crypto.Hmac` and `crypto.Hash` called without `new`, on a
// block-local CommonJS binding: the same digests as `createHmac`/`createHash`.
process.removeAllListeners("warning");
function run(): void {
  const c: any = require("crypto");
  const say = (label: string, digest: () => any): void => {
    try {
      console.log(label, digest());
    } catch (e: any) {
      console.log(label, e.name, e.code);
    }
  };
  say("Hmac", () => c.Hmac("sha256", "k").update("x").digest("hex"));
  say("Hmac encoding", () => c.Hmac("sha256", "6b", { encoding: "hex" }).update("x").digest("hex"));
  say("Hmac steps", () => {
    const h = c.Hmac("sha256", "6b", { encoding: "hex" });
    h.update("x");
    return h.digest("hex");
  });
  say("createHmac encoding", () => c.createHmac("sha256", "6b", { encoding: "hex" }).update("x").digest("hex"));
  say("Hash", () => c.Hash("sha256").update("x").digest("hex"));
}
run();
