// The remaining point: a replaced RegExp.prototype.exec is seen by test().
const log = [];
const old = RegExp.prototype.exec; RegExp.prototype.exec = function (s) { log.push("patched"); return old.call(this, s); };
log.push(/z/.test("z")); RegExp.prototype.exec = old; log.push(/z/.test("z"));
console.log(log.join("\n"));
