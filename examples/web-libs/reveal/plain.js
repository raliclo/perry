// The same deck as main.ts in a plain script: the parity reference.
const seen = [];
Reveal.on("slidechanged", (event) => {
  seen.push(event.indexh);
  document.getElementById("status").textContent =
    "slide " + (event.indexh + 1) + " of " + Reveal.getTotalSlides();
  console.log("REVEAL slidechanged " + event.indexh + " seen " + seen.join(","));
});
Reveal.initialize({ embedded: true, hash: false, controls: false }).then(() => {
  console.log("REVEAL ready total " + Reveal.getTotalSlides() + " index " + Reveal.getIndices().h);
  Reveal.next();
  Reveal.next();
  console.log("REVEAL after next x2 index " + Reveal.getIndices().h + " isLast " + Reveal.isLastSlide());
});
