// Mise Web — motion orchestration (GSAP + ScrollTrigger + Lenis).
// Vocabulary follows the study of en.manayerbamate.com: elastic letter pops with a palette cycle,
// a pinned scroll-scrubbed hero, a pinned orbit wheel, curved section edges that grow on scroll,
// circle-mask hover swaps, and button presses that sink onto their shadow.

import { rig, ready, setDish, setViewPreset, stepZoom } from './hero-3d.js?v=3';

const $ = (sel, root = document) => root.querySelector(sel);
const $$ = (sel, root = document) => [...root.querySelectorAll(sel)];

const motionOn = document.documentElement.classList.contains('has-motion');
const finePointer = window.matchMedia('(hover: hover) and (pointer: fine)').matches;
const MOODS = [
  { id: 'terracotta', label: '蟹粉小笼包 · 竹笼点心' },
  { id: 'sage', label: '东坡红烧肉 · 青瓷名菜' },
  { id: 'charcoal', label: '清炖狮子头 · 深夜暖汤' },
];
const RAINBOW = ['#C25938', '#4F6D5A', '#E0A93B', '#3E5C86', '#C9788A', '#E0775A'];
const DOT_COLORS = ['#C25938', '#4F6D5A', '#E0A93B', '#C9788A', '#3E5C86', '#E0775A'];

let lenis = null;
let moodIdx = 0;
let moodBusy = false;

/* ---------- helpers ---------- */
function splitLetters(el) {
  const text = el.textContent;
  el.setAttribute('aria-label', text);
  el.textContent = '';
  const out = [];
  for (const ch of text) {
    const s = document.createElement('span');
    s.className = 'lettre';
    s.setAttribute('aria-hidden', 'true');
    s.textContent = ch;
    el.append(s);
    out.push(s);
  }
  return out;
}

// Palette cycle at 85ms per colour, then settle back to the inherited colour.
function rainbow(el) {
  RAINBOW.forEach((c, i) => window.gsap.delayedCall(i * 0.085, () => { el.style.color = c; }));
  window.gsap.delayedCall(RAINBOW.length * 0.085, () => { el.style.color = ''; });
}

function popLetters(letters, at = 0, from = { scale: 0.8, autoAlpha: 0 }) {
  const { gsap } = window;
  letters.forEach((l, i) => {
    gsap.fromTo(l, from, {
      scale: 1, autoAlpha: 1, duration: 0.6, delay: at + i * 0.07,
      ease: 'elastic.out(2, 0.5)', onStart: () => rainbow(l),
    });
  });
}

function sparkIn(targets, delay = 0) {
  const { gsap } = window;
  gsap.fromTo(targets, {
    y: 200, scale: 0.5, autoAlpha: 0, rotation: () => gsap.utils.random(-360, 360),
  }, {
    y: 0, scale: () => gsap.utils.random(0.6, 1), autoAlpha: 1, rotation: 0,
    duration: 1.5, delay, stagger: 0.1, ease: 'elastic.out(0.8, 0.35)',
  });
}

/* ---------- smooth scroll ---------- */
function setupScroll() {
  const { gsap, ScrollTrigger, Lenis } = window;
  gsap.registerPlugin(ScrollTrigger);
  if (!finePointer || !Lenis) return;
  lenis = new Lenis({ duration: 1.4, easing: (t) => Math.min(1, 1.001 - 2 ** (-10 * t)) });
  lenis.on('scroll', ScrollTrigger.update);
  gsap.ticker.add((t) => lenis.raf(t * 1000));
  gsap.ticker.lagSmoothing(0);
  lenis.stop();
  document.documentElement.classList.add('lenis', 'lenis-smooth');
}

function setupAnchors() {
  $$('a[href^="#"]').forEach((a) => {
    a.addEventListener('click', (e) => {
      const id = a.getAttribute('href');
      const target = id === '#top' ? 0 : $(id);
      if (target === null || target === undefined) return;
      e.preventDefault();
      if (lenis) lenis.scrollTo(target, { duration: 1.8, offset: target === 0 ? 0 : -60 });
      else if (target === 0) window.scrollTo({ top: 0, behavior: 'smooth' });
      else target.scrollIntoView({ behavior: 'smooth' });
    });
  });
}

/* ---------- header: solid after scroll, hides when scrolling down ---------- */
function setupHeader() {
  const { gsap } = window;
  const header = $('#site-header');
  const logo = $('#brand-logo');
  let lastY = window.scrollY;
  let hidden = false;
  const refreshLogo = () => {
    const dark = MOODS[moodIdx].id === 'charcoal' && !header.classList.contains('is-solid');
    logo.src = dark ? './assets/logo/lockup-horizontal-color-dark.svg' : './assets/logo/lockup-horizontal-color.svg';
  };
  header.refreshLogo = refreshLogo;
  window.addEventListener('scroll', () => {
    const y = window.scrollY;
    header.classList.toggle('is-solid', y > 40);
    refreshLogo();
    if (!motionOn) return;
    const open = $('#mobile-drawer')?.classList.contains('is-open');
    const down = y > lastY + 2;
    const up = y < lastY - 2;
    if (down && y > 240 && !hidden && !open) {
      hidden = true;
      gsap.to(header, { y: -110, duration: 0.3, ease: 'power3.in', overwrite: 'auto' });
    } else if ((up || y < 120) && hidden) {
      hidden = false;
      gsap.to(header, { y: 0, duration: 0.3, ease: 'power3.out', overwrite: 'auto' });
    }
    lastY = y;
  }, { passive: true });
}

/* ---------- flavour (mood) switcher ---------- */
function setupMood() {
  const { gsap } = window;
  const hero = $('#hero');
  const pill = $('#mood-pill');
  const header = $('#site-header');

  function apply(next) {
    moodIdx = next;
    const id = MOODS[next].id;
    hero.dataset.mood = id;
    rig.mood = id;
    setDish(id);
    header.refreshLogo?.();
  }

  function switchMood(dir) {
    if (moodBusy) return;
    const next = (moodIdx + dir + MOODS.length) % MOODS.length;
    if (!motionOn) { apply(next); pill.textContent = MOODS[next].label; return; }
    moodBusy = true;
    const w0 = pill.offsetWidth;
    const tl = gsap.timeline({ onComplete: () => { moodBusy = false; } });
    // Pot winds back, then springs through a full turn.
    tl.to(rig, { moodSpin: 0.3 * dir * Math.PI * 2, duration: 0.3, ease: 'power2.in' }, 0)
      .to(rig, { moodSpin: dir * Math.PI * 2, duration: 1.3, ease: 'elastic.out(0.34, 0.26)' }, 0.3)
      .set(rig, { moodSpin: 0 })
      .to(rig, { nudgeX: -0.05 * dir, duration: 0.5, yoyo: true, repeat: 1, ease: 'power1.inOut' }, 0);
    // Illustrations lean away, swap colours underneath, then spring back.
    tl.to('.illu--left', { rotation: -30 * dir, duration: 0.4, ease: 'power2.in' }, 0)
      .to('.illu--right', { rotation: 30 * dir, duration: 0.4, ease: 'power2.in' }, 0)
      .add(() => apply(next), 0.3)
      .to('.illu', { rotation: 0, duration: 1.2, ease: 'elastic.out(0.34, 0.26)' }, 0.4);
    // The pill morphs to the new label's width.
    tl.add(() => {
      pill.textContent = MOODS[next].label;
      pill.style.width = 'auto';
      const w1 = pill.offsetWidth;
      gsap.fromTo(pill, { width: w0 }, { width: w1, duration: 0.5, ease: 'power4.inOut', clearProps: 'width' });
    }, 0.3);
  }

  $('#mood-prev')?.addEventListener('click', () => switchMood(-1));
  $('#mood-next')?.addEventListener('click', () => switchMood(1));
  pill?.addEventListener('click', () => switchMood(1));

  // Camera view presets & zoom controls for OrbitControls
  const camBtns = $$('[data-cam]');
  camBtns.forEach((btn) => {
    btn.addEventListener('click', () => {
      setViewPreset(btn.dataset.cam);
      camBtns.forEach((b) => b.classList.toggle('is-active', b === btn));
    });
  });
  $('#cam-zoom-in')?.addEventListener('click', () => stepZoom(-0.14));
  $('#cam-zoom-out')?.addEventListener('click', () => stepZoom(0.14));
}

/* ---------- preloader ---------- */
function playIntro(onReveal) {
  const { gsap } = window;
  const intro = $('#intro');
  const wipe = $('#intro-wipe');
  const letters = splitLetters($('#intro-word'));
  const dots = [];
  for (let gy = 0; gy < 3; gy += 1) {
    for (let gx = 0; gx < 3; gx += 1) {
      const d = document.createElement('div');
      d.className = 'wipe-dot';
      d.style.left = `${17 + gx * 33}%`;
      d.style.top = `${17 + gy * 33}%`;
      d.style.background = DOT_COLORS[(gx + gy * 3) % DOT_COLORS.length];
      wipe.append(d);
      dots.push(d);
    }
  }
  gsap.set(letters, { scale: 0.8, autoAlpha: 0 });
  gsap.set('.intro-sub .mask > span', { yPercent: 100, autoAlpha: 0 });
  gsap.set('.intro-core .etoile', { autoAlpha: 0 });

  const tl = gsap.timeline({ delay: 0.15 });
  letters.forEach((l, i) => {
    tl.to(l, {
      scale: 1, autoAlpha: 1, duration: 0.6, ease: 'elastic.out(2, 0.5)', onComplete: () => rainbow(l),
    }, 0.4 + i * 0.07);
  });
  tl.to('.intro-sub .mask > span', {
    yPercent: 0, autoAlpha: 1, duration: 1, stagger: 0.1, ease: 'elastic.out(0.8, 0.35)',
  }, 1.1);
  tl.fromTo('.intro-core .etoile', {
    y: 200, scale: 0.5, rotation: () => gsap.utils.random(-360, 360),
  }, {
    y: 0, scale: () => gsap.utils.random(0.6, 1), rotation: 0, autoAlpha: 1,
    duration: 1.5, stagger: 0.1, ease: 'elastic.out(0.8, 0.35)',
  }, 1.3);
  // Circles cover the screen, content swaps underneath, circles shrink away.
  tl.to(dots, { scale: 1, duration: 0.7, stagger: { each: 0.05, from: 'center' }, ease: 'power3.in' }, 2.55);
  tl.add(() => {
    gsap.set('.intro-core', { autoAlpha: 0 });
    intro.style.background = 'transparent';
    onReveal();
  });
  tl.to(dots, { scale: 0, duration: 0.8, stagger: { each: 0.05, from: 'edges' }, ease: 'power3.out' });
  tl.add(() => intro.remove());
  return tl;
}

function heroEntrance() {
  const { gsap, ScrollTrigger } = window;
  const hero = $('#hero');
  const letters = $$('.hero-title [data-split]', hero).flatMap(splitLettersOnce);
  gsap.set(letters, { scale: 0.6, autoAlpha: 0 });
  const tl = gsap.timeline();
  tl.fromTo(rig, { entrySpin: Math.PI * 2 }, { entrySpin: 0, duration: 1.1, ease: 'power2.out' }, 0.1)
    .fromTo('#stage3d', { yPercent: -70 }, { yPercent: 0, duration: 1.1, ease: 'elastic.out(1, 0.75)' }, 0.1)
    .fromTo('.illu--left', { xPercent: -100, rotation: -40 }, { xPercent: 0, rotation: 0, duration: 1.2, ease: 'elastic.out(0.8, 0.75)' }, 0.7)
    .fromTo('.illu--right', { xPercent: 100, rotation: 40 }, { xPercent: 0, rotation: 0, duration: 1.2, ease: 'elastic.out(0.8, 0.75)' }, 0.8)
    .fromTo('#site-header', { yPercent: -120 }, { yPercent: 0, duration: 0.6, ease: 'elastic.out(1.1, 0.75)' }, 1.0)
    .fromTo('.hero-lead, .hero-cta, .mood-switcher, .cam-controls', { yPercent: 160, autoAlpha: 0 }, { yPercent: 0, autoAlpha: 1, duration: 0.7, stagger: 0.08, ease: 'power3.out' }, 1.0)
    .add(() => {
      lenis?.start();
      ScrollTrigger.refresh();
    }, 2.0);
  popLetters(letters, 0.5, { scale: 0.6, autoAlpha: 0 });
  return tl;
}

function splitLettersOnce(el) {
  return el.dataset.done ? $$('.lettre', el) : (el.dataset.done = '1', splitLetters(el));
}

/* ---------- scroll scenes ---------- */
function buildHeroScene() {
  const { gsap } = window;
  const compact = window.matchMedia('(max-width: 820px)').matches;
  const base = { immediateRender: false };
  gsap.timeline({
    defaults: { ease: 'none' },
    scrollTrigger: { trigger: '#hero', start: 'top top', end: compact ? '+=140%' : '+=220%', pin: true, scrub: true, invalidateOnRefresh: true },
  })
    .fromTo('.stage3d-in', { y: () => window.innerHeight * 0.07 }, { y: () => window.innerHeight * 0.27, ease: 'power1.inOut', duration: 1 }, 0)
    .to(rig, { scrollYaw: -Math.PI, scrollPitch: 0.42, scale: 0.86, ease: 'power1.inOut', duration: 1 }, 0)
    .to('.illu--left .illu-in', { xPercent: -50, yPercent: -80, rotation: -20, duration: 1 }, 0)
    .to('.illu--right .illu-in', { xPercent: 50, yPercent: -80, rotation: 20, duration: 1 }, 0)
    .to('.hero-title', { yPercent: -26, autoAlpha: 0, ease: 'power1.in', duration: 0.5 }, 0)
    // Explicit start values: the entrance tween owns the 0 -> 1 fade, scrubbing must return to 1.
    .fromTo('.hero-lead, .hero-cta', { yPercent: 0, autoAlpha: 1 }, { yPercent: 120, autoAlpha: 0, duration: 0.2, ...base }, 0)
    .fromTo('.mood-switcher, .cam-controls', { yPercent: 0, autoAlpha: 1 }, { yPercent: 240, autoAlpha: 0, ease: 'power4.in', duration: 0.2, ...base }, 0);
}

function buildOrbitScene() {
  const { gsap } = window;
  const span = () => `+=${Math.max(window.innerWidth * 3, window.innerHeight * 3.4)}`;
  gsap.timeline({
    defaults: { ease: 'none' },
    scrollTrigger: {
      trigger: '#orbit', start: 'top top', end: span, pin: true, scrub: true, invalidateOnRefresh: true,
      onLeave: () => gsap.set('#stage3d', { autoAlpha: 0 }),
      onEnterBack: () => gsap.set('#stage3d', { autoAlpha: 1 }),
    },
  })
    .to('#wheel', { rotation: -176, ease: 'power1.inOut', duration: 1 }, 0)
    .to(rig, { spin: Math.PI * 2, ease: 'power1.inOut', duration: 1 }, 0)
    .fromTo('.stage3d-in', { y: () => window.innerHeight * 0.27 }, {
      y: () => window.innerHeight * 1.15, ease: 'power2.in', duration: 0.22, immediateRender: false,
    }, 1);
  // Cards fade in while the cream section is still rising, so the pot never sits on top of loose text.
  gsap.fromTo('.wheel', { autoAlpha: 0 }, {
    autoAlpha: 1, ease: 'none', immediateRender: true,
    scrollTrigger: { trigger: '#orbit', start: 'top 45%', end: 'top top', scrub: true },
  });
}

function buildArcs() {
  const { gsap } = window;
  $$('section[data-arc]').forEach((sec) => {
    const ns = 'http://www.w3.org/2000/svg';
    const svg = document.createElementNS(ns, 'svg');
    svg.setAttribute('viewBox', '0 0 1517 93');
    svg.setAttribute('preserveAspectRatio', 'none');
    svg.setAttribute('class', 'arc');
    svg.setAttribute('aria-hidden', 'true');
    const path = document.createElementNS(ns, 'path');
    path.setAttribute('d', 'M0 93V72C380 -14 1137 -14 1517 72V93Z');
    path.style.fill = getComputedStyle(sec).backgroundColor;
    svg.append(path);
    sec.prepend(svg);
    gsap.fromTo(svg, { scaleY: 0 }, {
      scaleY: 1, ease: 'none',
      scrollTrigger: { trigger: sec, start: 'top bottom', end: 'top 55%', scrub: true },
    });
  });
}

function buildReveals() {
  const { gsap, ScrollTrigger } = window;

  // Big word: letters pop, sparkles rise.
  const bw = splitLetters($('#bigword'));
  gsap.set(bw, { scale: 0.6, autoAlpha: 0 });
  gsap.set('.bigword-section .etoile', { autoAlpha: 0 });
  ScrollTrigger.create({
    trigger: '#bigword', start: 'top 75%', once: true,
    onEnter: () => {
      popLetters(bw, 0, { scale: 0.6, autoAlpha: 0 });
      sparkIn('.bigword-section .etoile', 0.8);
    },
  });

  // Workbench and draft card drop in with a spring, once.
  ['#workbench', '#draft-card'].forEach((sel) => {
    const el = $(sel);
    if (!el) return;
    gsap.set(el, { y: 90, rotation: -1.5, autoAlpha: 0 });
    ScrollTrigger.create({
      trigger: el, start: 'top 88%', once: true,
      onEnter: () => gsap.to(el, { y: 0, rotation: 0, autoAlpha: 1, duration: 1.2, ease: 'elastic.out(0.8, 0.75)' }),
    });
  });

  // Closing: recipe cards drift and straighten as the section scrolls past.
  const drift = [
    ['.fc0', { xPercent: 25, yPercent: -63, rotation: 1.3 }, { xPercent: 30, yPercent: -80, rotation: 0 }],
    ['.fc1', { xPercent: -8, yPercent: 4, rotation: -10.6 }, { xPercent: -10, yPercent: 0, rotation: -10 }],
    ['.fc2', { xPercent: -48, yPercent: -62, rotation: -8.7 }, { xPercent: -60, yPercent: -80, rotation: -10 }],
    ['.fc3', { xPercent: -1, yPercent: -76, rotation: 6.3 }, { xPercent: 10, yPercent: -100, rotation: 5 }],
  ];
  drift.forEach(([sel, from, to]) => {
    gsap.fromTo(sel, from, {
      ...to, ease: 'none',
      scrollTrigger: { trigger: '.closing-section', start: 'top bottom', end: 'bottom top', scrub: true },
    });
  });
}

// Hover: three circles grow out of the thumbnail and swap its artwork.
function buildThumbHover() {
  if (!finePointer) return;
  const { gsap } = window;
  $$('.shelf-card').forEach((card) => {
    const thumb = $('[data-thumb]', card);
    const hover = $('.thumb-hover', thumb);
    if (!thumb || !hover) return;
    const vars = ['--r1', '--r2', '--r3'];
    gsap.set(hover, { '--r1': '0px', '--r2': '0px', '--r3': '0px' });
    const tl = gsap.timeline({ paused: true });
    vars.forEach((v, i) => {
      tl.to(hover, { [v]: '520px', duration: 1, ease: 'power3.inOut' }, i * 0.07);
    });
    card.addEventListener('mouseenter', () => tl.play());
    card.addEventListener('mouseleave', () => tl.reverse());
  });
}

/* ---------- boot ---------- */
async function boot() {
  setupHeader();
  setupMood();
  if (!motionOn) {
    $('#intro')?.remove();
    setupAnchors();
    return;
  }
  const { gsap } = window;
  setupScroll();
  setupAnchors();
  gsap.set('#site-header', { yPercent: -120 });
  gsap.set('#stage3d', { yPercent: -70 });
  gsap.set('.hero-lead, .hero-cta, .mood-switcher, .cam-controls', { autoAlpha: 0 });
  rig.entrySpin = Math.PI * 2;

  buildHeroScene();
  buildOrbitScene();
  buildArcs();
  buildReveals();
  buildThumbHover();

  await Promise.race([ready, new Promise((r) => setTimeout(r, 6000))]);
  playIntro(() => heroEntrance());
}

boot();
