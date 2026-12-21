// GSAP tweens perry/ui widgets it finds by id and by class.
// Build and run: see README.md.
import {
  App, HStack, Text, VStack, textSetString, widgetElement, widgetSetBackgroundColor,
  widgetSetClass, widgetSetHeight, widgetSetId, widgetSetWidth,
} from "perry/ui";

// Loaded by `--web-script ../vendor/gsap.min.js` before this program starts.
declare const gsap: any;

function square(size: number, r: number, g: number, b: number) {
  const w = VStack(0, []);
  widgetSetWidth(w, size);
  widgetSetHeight(w, size);
  widgetSetBackgroundColor(w, r, g, b, 1);
  return w;
}

const status = Text("running");
widgetSetId(status, "status");
const box = square(60, 0.2, 0.5, 1);
widgetSetId(box, "box");
const dots = [square(20, 1, 0.4, 0.2), square(20, 1, 0.4, 0.2), square(20, 1, 0.4, 0.2)];
for (const dot of dots) widgetSetClass(dot, "dot");

App({
  title: "GSAP tween",
  width: 480,
  height: 240,
  body: VStack(16, [status, box, HStack(8, dots)]),
});

// The selectors resolve now: App has mounted the widgets in the page.
let updates = 0;
let dotsDone = 0;
const el: any = widgetElement(box);
gsap.to("#box", {
  x: 200,
  rotation: 90,
  opacity: 0.5,
  duration: 0.6,
  ease: "power1.inOut",
  onUpdate: () => { updates++; },
  onComplete: () => {
    textSetString(status, "done");
    console.log("GSAP box complete updates>0 " + (updates > 0)
      + " transform " + el.style.transform + " opacity " + el.style.opacity);
  },
});
gsap.from(".dot", {
  y: -30,
  opacity: 0,
  duration: 0.3,
  stagger: 0.1,
  onComplete: () => { dotsDone++; console.log("GSAP dots complete " + dotsDone); },
});
