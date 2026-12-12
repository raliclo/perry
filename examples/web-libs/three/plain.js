// The same scene as main.ts, as a plain ES module: the parity reference.
import * as THREE from "./vendor/three.module.js";

const WIDTH = 320;
const HEIGHT = 240;

const status = document.getElementById("status");
const renderer = new THREE.WebGLRenderer({ canvas: document.getElementById("scene"), antialias: true });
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
  if (frames % 30 === 0) status.textContent = "frames " + frames;
  if (frames === 60) {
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
