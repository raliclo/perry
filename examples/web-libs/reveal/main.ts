// A three-slide reveal.js deck whose markup Perry builds and mounts with HostView.
// Build and run: see README.md.
import {
  App, HostView, Text, VStack, textSetString, widgetElement, widgetSetClass, widgetSetHeight,
  widgetSetId, widgetSetWidth,
} from "perry/ui";

// Loaded by `--web-script ../vendor/reveal.js` before this program starts.
declare const Reveal: any;
declare const document: any;

const status = Text("loading");
widgetSetId(status, "status");

// <div class="reveal"><div class="slides"><section>…</section>…</div></div>
const deck = HostView("div");
widgetSetClass(deck, "reveal");
widgetSetWidth(deck, 640);
widgetSetHeight(deck, 360);
const slides: any = document.createElement("div");
slides.className = "slides";
for (const title of ["One", "Two", "Three"]) {
  const section: any = document.createElement("section");
  section.textContent = title;
  slides.appendChild(section);
}
(widgetElement(deck) as any).appendChild(slides);

App({ title: "reveal.js deck", width: 640, height: 400, body: VStack(8, [status, deck]) });

// Reveal finds `.reveal` in the document, which App has just mounted.
const seen: number[] = [];
Reveal.on("slidechanged", (event: any) => {
  seen.push(event.indexh);
  textSetString(status, "slide " + (event.indexh + 1) + " of " + Reveal.getTotalSlides());
  console.log("REVEAL slidechanged " + event.indexh + " seen " + seen.join(","));
});
Reveal.initialize({ embedded: true, hash: false, controls: false }).then(() => {
  console.log("REVEAL ready total " + Reveal.getTotalSlides() + " index " + Reveal.getIndices().h);
  Reveal.next();
  Reveal.next();
  console.log("REVEAL after next x2 index " + Reveal.getIndices().h + " isLast " + Reveal.isLastSlide());
});
