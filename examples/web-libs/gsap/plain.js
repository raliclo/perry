// The same tweens as main.ts in a plain script: the parity reference.
let updates = 0;
let dotsDone = 0;
const el = document.getElementById("box");
gsap.to("#box", {
  x: 200,
  rotation: 90,
  opacity: 0.5,
  duration: 0.6,
  ease: "power1.inOut",
  onUpdate: () => { updates++; },
  onComplete: () => {
    document.getElementById("status").textContent = "done";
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
