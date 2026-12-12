// A spinning cube: three.js renders into the <canvas> of a perry/ui Canvas.
// Build and run: see README.md.
import {
  App, Canvas, Text, VStack, textSetString, widgetElement, widgetSetHeight, widgetSetId, widgetSetWidth,
} from "perry/ui";

// Loaded by `--web-module THREE=../vendor/three.module.js` before this program starts.
declare const THREE: any;

const WIDTH = 320;
const HEIGHT = 240;

const status = Text("frames 0");
widgetSetId(status, "status");
const view = Canvas(WIDTH, HEIGHT);
widgetSetId(view, "scene");
// Without a fixed size the stack stretches the element; the drawing buffer stays 320x240.
widgetSetWidth(view, WIDTH);
widgetSetHeight(view, HEIGHT);

const renderer = new THREE.WebGLRenderer({ canvas: widgetElement(view), antialias: true });
const scene = new THREE.Scene();
scene.background = new THREE.Color(0x202028);
const camera = new THREE.PerspectiveCamera(75, WIDTH / HEIGHT, 0.1, 100);
camera.position.z = 2.5;
const cube = new THREE.Mesh(new THREE.BoxGeometry(1, 1, 1), new THREE.MeshNormalMaterial());
scene.add(cube);

let frames = 0;
renderer.setAnimationLoop(() => {
  cube.rotation.x += 0.01;
  cube.rotation.y += 0.02;
  renderer.render(scene, camera);
  frames++;
  if (frames % 30 === 0) textSetString(status, "frames " + frames);
  if (frames === 60) {
    // Read right after render, before the browser presents and clears the buffer.
    const gl = renderer.getContext();
    const px = new Uint8Array(4);
    gl.readPixels(WIDTH / 2, HEIGHT / 2, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px);
    const center = px.join(",");
    gl.readPixels(2, 2, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px);
    console.log("THREE frames " + frames + " calls " + renderer.info.render.calls
      + " triangles " + renderer.info.render.triangles
      + " center " + center + " corner " + px.join(","));
  }
});

App({ title: "three.js cube", width: WIDTH, height: HEIGHT + 40, body: VStack(8, [status, view]) });
