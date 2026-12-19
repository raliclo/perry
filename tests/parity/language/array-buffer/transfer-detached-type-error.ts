// ArrayBuffer.prototype.transfer / transferToFixedLength throw real TypeErrors.
function show(label: string, fn: () => unknown) {
  try {
    fn();
    console.log(label, "ok");
  } catch (e: any) {
    console.log(label, e instanceof TypeError, e instanceof Error, Object.getPrototypeOf(e) === TypeError.prototype, e.constructor === TypeError, e.name, e.message, Object.prototype.toString.call(e));
  }
}
const ab = new ArrayBuffer(4);
ab.transfer();
show("transfer detached:", () => ab.transfer());
show("transfer(2) detached:", () => ab.transfer(2));
show("transferToFixedLength detached:", () => ab.transferToFixedLength());
const viaCall = new ArrayBuffer(2);
viaCall.transferToFixedLength();
show("call detached:", () => ArrayBuffer.prototype.transfer.call(viaCall));
show("catch type:", () => { try { viaCall.transfer(); } catch (e) { if (e instanceof TypeError) throw new RangeError("caught as TypeError"); throw e; } });
