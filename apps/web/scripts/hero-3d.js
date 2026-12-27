// Fixed full-viewport 3D stage for three Sculta-generated famous Chinese dishes
// (Xiaolongbao, Dongpo Pork, Yangzhou Lion's Head) with authentic ebony-brass chopsticks.
// Includes real Three.js OrbitControls (damped 360° + polar orbit) and camera view presets.

import * as THREE from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import { RoomEnvironment } from 'three/addons/environments/RoomEnvironment.js';

export const rig = {
  scrollYaw: 0,
  scrollPitch: 0,
  scale: 1,
  spin: 0,
  moodSpin: 0,
  entrySpin: 0,
  nudgeX: 0,
  mood: 'terracotta',
};

const DISH_FILES = {
  terracotta: './assets/models/mise-xiaolongbao.glb',
  sage: './assets/models/mise-dongpo.glb',
  charcoal: './assets/models/mise-lionhead.glb',
};

const LIGHT = {
  terracotta: { key: 0xfff5e6, ki: 2.1, rim: 0xdf7655, ri: 0.9, env: 0.75 },
  sage: { key: 0xf4fff6, ki: 2.0, rim: 0x9fc2ac, ri: 0.95, env: 0.8 },
  charcoal: { key: 0xffd0ad, ki: 2.35, rim: 0xdf7655, ri: 1.4, env: 0.55 },
};

const VIEW_PRESETS = {
  iso:   { polar: 1.04, azimuth: 0.35, zoom: 1.0 },
  top:   { polar: 0.22, azimuth: 0.15, zoom: 0.92 },
  front: { polar: 1.38, azimuth: 0.0,  zoom: 0.96 },
};

const stage = document.getElementById('stage3d');
const canvas = document.getElementById('hero-canvas');
const orbitHit = document.getElementById('orbit-hit');
const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

const dishGroups = {};
let activeDish = 'terracotta';
let baseDist = 0.56;
let zoomFactor = 1.0;
let controlsRef = null;
let cameraRef = null;
const target = new THREE.Vector3(0, 0.032, 0);

export function setDish(moodId) {
  if (!dishGroups[moodId]) return;
  activeDish = moodId;
  Object.entries(dishGroups).forEach(([k, grp]) => {
    grp.visible = k === moodId;
  });
}

function applyCameraSpherical(polar, azimuth, dist, animate = true) {
  if (!cameraRef || !controlsRef) return;
  const dest = new THREE.Vector3().setFromSpherical(
    new THREE.Spherical(dist, polar, azimuth)
  ).add(target);

  if (animate && window.gsap && !reduced) {
    window.gsap.to(cameraRef.position, {
      x: dest.x,
      y: dest.y,
      z: dest.z,
      duration: 0.75,
      ease: 'power3.out',
      overwrite: 'auto',
      onUpdate: () => controlsRef.update(),
    });
  } else {
    cameraRef.position.copy(dest);
    controlsRef.update();
  }
}

export function setViewPreset(name) {
  const p = VIEW_PRESETS[name];
  if (!p) return;
  zoomFactor = p.zoom;
  applyCameraSpherical(p.polar, p.azimuth, baseDist * zoomFactor, true);
}

export function stepZoom(delta) {
  if (!cameraRef || !controlsRef) return;
  zoomFactor = Math.max(0.68, Math.min(1.42, zoomFactor + delta));
  const offset = cameraRef.position.clone().sub(target);
  const sph = new THREE.Spherical().setFromVector3(offset);
  applyCameraSpherical(sph.phi, sph.theta, baseDist * zoomFactor, true);
}

async function init() {
  const renderer = new THREE.WebGLRenderer({
    canvas,
    antialias: true,
    alpha: true,
    powerPreference: 'high-performance',
  });
  renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2.5));
  renderer.toneMapping = THREE.ACESFilmicToneMapping;
  renderer.toneMappingExposure = 1.08;
  renderer.outputColorSpace = THREE.SRGBColorSpace;

  const scene = new THREE.Scene();
  const pmrem = new THREE.PMREMGenerator(renderer);
  const envTex = pmrem.fromScene(new RoomEnvironment(), 0.04).texture;
  scene.environment = envTex;
  scene.environmentIntensity = LIGHT.terracotta.env;
  pmrem.dispose();

  const camera = new THREE.PerspectiveCamera(33, 1, 0.02, 10);
  cameraRef = camera;

  scene.add(new THREE.HemisphereLight(0xfffaf2, 0x7b6a58, 0.9));
  const key = new THREE.DirectionalLight(0xfff5e6, 2.1);
  key.position.set(1.2, 1.9, 1.5);
  scene.add(key);
  const rim = new THREE.DirectionalLight(0xdf7655, 0.9);
  rim.position.set(-1.3, 0.9, -1.0);
  scene.add(rim);
  const fill = new THREE.DirectionalLight(0xdfe8e1, 0.5);
  fill.position.set(-0.9, 0.6, 1.2);
  scene.add(fill);

  const pivot = new THREE.Group();
  pivot.rotation.order = 'YXZ';
  scene.add(pivot);

  const loader = new GLTFLoader();
  const entries = Object.entries(DISH_FILES);
  const loaded = await Promise.all(
    entries.map(async ([moodId, url]) => {
      const gltf = await loader.loadAsync(url);
      const root = gltf.scene;
      root.traverse((obj) => {
        if (obj.isMesh && obj.material) {
          obj.material.flatShading = false;
          obj.material.needsUpdate = true;
        }
      });
      const box = new THREE.Box3().setFromObject(root);
      const center = box.getCenter(new THREE.Vector3());
      const wrapper = new THREE.Group();
      root.position.set(-center.x * 0.45, -box.min.y, -center.z * 0.45);
      wrapper.add(root);
      wrapper.visible = moodId === activeDish;
      return [moodId, wrapper];
    })
  );

  loaded.forEach(([moodId, wrapper]) => {
    dishGroups[moodId] = wrapper;
    pivot.add(wrapper);
  });

  // Real Three.js OrbitControls bound to the hero's interactive orbit hit layer.
  // enableZoom=false keeps mouse wheel dedicated to page scroll; zoom buttons handle distance.
  const controls = new OrbitControls(camera, orbitHit || canvas);
  controls.target.copy(target);
  controls.enableDamping = true;
  controls.dampingFactor = 0.065;
  controls.enableRotate = true;
  controls.rotateSpeed = 0.85;
  controls.enablePan = false;
  controls.enableZoom = false;
  controls.minPolarAngle = 0.14;
  controls.maxPolarAngle = Math.PI * 0.48;
  controls.autoRotate = !reduced;
  controls.autoRotateSpeed = 0.7;
  controlsRef = controls;

  // Pause autoRotate while user drags so they have full control of the angle
  controls.addEventListener('start', () => {
    controls.autoRotate = false;
    orbitHit?.classList.add('is-dragging');
  });
  controls.addEventListener('end', () => {
    orbitHit?.classList.remove('is-dragging');
  });

  function computeBaseDist() {
    const tanH = Math.tan(THREE.MathUtils.degToRad(camera.fov / 2));
    const distW = 0.44 / (2 * tanH * camera.aspect * 0.72);
    const distH = 0.30 / (2 * tanH * 0.48);
    return Math.max(distW, distH);
  }

  function fit(initial = false) {
    const w = window.innerWidth;
    const h = window.innerHeight;
    renderer.setSize(w, h, false);
    camera.aspect = w / h;
    camera.updateProjectionMatrix();
    baseDist = computeBaseDist();
    if (initial) {
      applyCameraSpherical(VIEW_PRESETS.iso.polar, VIEW_PRESETS.iso.azimuth, baseDist * zoomFactor, false);
    } else {
      const offset = camera.position.clone().sub(target);
      const sph = new THREE.Spherical().setFromVector3(offset);
      applyCameraSpherical(sph.phi, sph.theta, baseDist * zoomFactor, false);
    }
  }
  fit(true);
  window.addEventListener('resize', () => fit(false));
  stage.classList.add('has-webgl');

  const keyColor = new THREE.Color();
  const rimColor = new THREE.Color();

  function frame() {
    requestAnimationFrame(frame);
    if (stage.style.visibility === 'hidden') return;

    const L = LIGHT[rig.mood] || LIGHT.terracotta;
    key.color.lerp(keyColor.set(L.key), 0.08);
    key.intensity += (L.ki - key.intensity) * 0.08;
    rim.color.lerp(rimColor.set(L.rim), 0.08);
    rim.intensity += (L.ri - rim.intensity) * 0.08;
    scene.environmentIntensity += (L.env - scene.environmentIntensity) * 0.08;

    controls.update();

    pivot.rotation.y = rig.scrollYaw + rig.spin + rig.moodSpin + rig.entrySpin;
    pivot.rotation.x = rig.scrollPitch;
    pivot.scale.setScalar(rig.scale);
    pivot.position.x = rig.nudgeX;
    renderer.render(scene, camera);
  }
  requestAnimationFrame(frame);
}

export const ready =
  stage && canvas
    ? init().then(() => true).catch((err) => { console.warn('3D stage unavailable', err); return false; })
    : Promise.resolve(false);
