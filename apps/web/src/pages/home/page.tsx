import { useGSAP } from "@gsap/react"
import { gsap } from "gsap"
import { ScrollTrigger } from "gsap/ScrollTrigger"
import Lenis from "lenis"
import { useCallback, useEffect, useRef, useState, useSyncExternalStore } from "react"
import { useTranslation } from "react-i18next"

import { SiteFooter } from "@/components/site/footer"
import { SiteHeader } from "@/components/site/header"
import { stageActions, stageRig, stageSelectors, useStageStore } from "@/stores/stage"

import { ApprovalSection } from "./approval"
import { ClosingSection } from "./closing"
import { CookingSection } from "./cooking"
import { DishStage } from "./dish-stage"
import { DuoBandSection } from "./duo"
import { HeroSection } from "./hero"
import { ManifestoSection } from "./manifesto"
import { OrbitSection } from "./orbit"
import { IntroPreloader } from "./preloader"
import { ShelfSection } from "./shelf"
import { SpecsSection } from "./specs"
import { WorkbenchSection } from "./workbench"

if (typeof window !== "undefined") {
  gsap.registerPlugin(useGSAP, ScrollTrigger)
}

const RAINBOW = ["#C25938", "#4F6D5A", "#E0A93B", "#3E5C86", "#C9788A", "#E0775A"]

const subscribeClient = () => () => {}

function subscribeReducedMotion(onStoreChange: () => void): () => void {
  const mq = window.matchMedia("(prefers-reduced-motion: reduce)")
  mq.addEventListener("change", onStoreChange)
  return () => mq.removeEventListener("change", onStoreChange)
}

function getReducedMotionSnapshot(): boolean {
  return window.matchMedia("(prefers-reduced-motion: reduce)").matches
}

export function HomePage() {
  const { t } = useTranslation("common")
  const webglReady = useStageStore(stageSelectors.webglReady)
  const introPlayed = useStageStore(stageSelectors.introPlayed)

  const pageRef = useRef<HTMLDivElement>(null)
  const lenisRef = useRef<Lenis | null>(null)

  const clientReady = useSyncExternalStore(
    subscribeClient,
    () => true,
    () => false,
  )
  const reducedMotion = useSyncExternalStore(subscribeReducedMotion, getReducedMotionSnapshot, () => false)
  const [introDismissed, setIntroDismissed] = useState(false)
  const [introTimedOut, setIntroTimedOut] = useState(false)
  const [heroRevealed, setHeroRevealed] = useState(false)

  const motionOn = clientReady && !reducedMotion
  const showIntro = !introPlayed && !introDismissed && !reducedMotion
  const introGateOpen = webglReady || introTimedOut

  useEffect(() => {
    document.title = t("meta.title")
  }, [t])

  useEffect(() => {
    if (!showIntro || !motionOn) return
    const timer = window.setTimeout(() => setIntroTimedOut(true), 1800)
    return () => window.clearTimeout(timer)
  }, [showIntro, motionOn])

  useEffect(() => {
    if (!motionOn) return
    const finePointer = window.matchMedia("(hover: hover) and (pointer: fine)").matches
    if (!finePointer) return

    const lenis = new Lenis({
      duration: 1.4,
      easing: (x) => Math.min(1, 1.001 - 2 ** (-10 * x)),
    })
    lenisRef.current = lenis

    const onLenisScroll = () => ScrollTrigger.update()
    const tick = (time: number) => lenis.raf(time * 1000)
    lenis.on("scroll", onLenisScroll)
    gsap.ticker.add(tick)
    gsap.ticker.lagSmoothing(0)

    if (!useStageStore.getState().introPlayed) {
      lenis.stop()
    }
    document.documentElement.classList.add("lenis", "lenis-smooth")

    return () => {
      gsap.ticker.remove(tick)
      lenis.destroy()
      lenisRef.current = null
      document.documentElement.classList.remove("lenis", "lenis-smooth", "lenis-stopped")
    }
  }, [motionOn])

  const scrollToHash = useCallback((hash: string) => {
    const lenis = lenisRef.current
    if (hash === "#top") {
      if (lenis) lenis.scrollTo(0, { duration: 1.5 })
      else window.scrollTo({ top: 0, behavior: "smooth" })
      return
    }
    const target = document.querySelector<HTMLElement>(hash)
    if (!target) return
    if (lenis) {
      lenis.scrollTo(target, { duration: 1.6, offset: -60 })
    } else {
      target.scrollIntoView({ behavior: "smooth" })
    }
  }, [])

  useGSAP(
    () => {
      if (!motionOn || !pageRef.current) return

      stageActions.resetRig()

      const rainbow = (el: HTMLElement) => {
        RAINBOW.forEach((c, i) => {
          gsap.delayedCall(i * 0.085, () => {
            el.style.color = c
          })
        })
        gsap.delayedCall(RAINBOW.length * 0.085, () => {
          el.style.color = ""
        })
      }

      const popLetters = (
        letters: NodeListOf<HTMLElement>,
        at = 0,
        from: gsap.TweenVars = { scale: 0.8, autoAlpha: 0 },
      ) => {
        letters.forEach((l, i) => {
          gsap.fromTo(l, from, {
            scale: 1,
            autoAlpha: 1,
            duration: 0.6,
            delay: at + i * 0.07,
            ease: "elastic.out(2, 0.5)",
            onStart: () => rainbow(l),
          })
        })
      }

      const sparkIn = (targets: string, delay = 0) => {
        gsap.fromTo(
          targets,
          {
            y: 200,
            scale: 0.5,
            autoAlpha: 0,
            rotation: () => gsap.utils.random(-360, 360),
          },
          {
            y: 0,
            scale: () => gsap.utils.random(0.6, 1),
            autoAlpha: 1,
            rotation: 0,
            duration: 1.5,
            delay,
            stagger: 0.1,
            ease: "elastic.out(0.8, 0.35)",
          },
        )
      }

      const needsIntro = !useStageStore.getState().introPlayed
      if (needsIntro) {
        gsap.set("#site-header", { yPercent: -120 })
        gsap.set("#stage3d", { yPercent: -70 })
        gsap.set("[data-hero-lead], [data-hero-cta], [data-hero-control]", { autoAlpha: 0 })
        stageRig.entrySpin = Math.PI * 2
      }

      const compact = window.matchMedia("(max-width: 820px)").matches
      const base = { immediateRender: false }
      gsap
        .timeline({
          defaults: { ease: "none" },
          scrollTrigger: {
            trigger: "#hero",
            start: "top top",
            end: compact ? "+=140%" : "+=220%",
            pin: true,
            scrub: true,
            invalidateOnRefresh: true,
          },
        })
        .fromTo(
          "[data-stage-in]",
          { y: () => window.innerHeight * 0.07 },
          { y: () => window.innerHeight * 0.27, ease: "power1.inOut", duration: 1 },
          0,
        )
        .to(stageRig, { scrollYaw: -Math.PI, scrollPitch: 0.42, scale: 0.86, ease: "power1.inOut", duration: 1 }, 0)
        .to('[data-illu-in="left"]', { xPercent: -50, yPercent: -80, rotation: -20, duration: 1 }, 0)
        .to('[data-illu-in="right"]', { xPercent: 50, yPercent: -80, rotation: 20, duration: 1 }, 0)
        .to("[data-hero-title]", { yPercent: -26, autoAlpha: 0, ease: "power1.in", duration: 0.5 }, 0)
        .fromTo(
          "[data-hero-lead], [data-hero-cta]",
          { yPercent: 0, autoAlpha: 1 },
          { yPercent: 120, autoAlpha: 0, duration: 0.2, ...base },
          0,
        )
        .fromTo(
          "[data-hero-control]",
          { yPercent: 0, autoAlpha: 1 },
          { yPercent: 240, autoAlpha: 0, ease: "power4.in", duration: 0.2, ...base },
          0,
        )

      const orbitSpan = () => `+=${Math.max(window.innerWidth * 3, window.innerHeight * 3.4)}`
      gsap
        .timeline({
          defaults: { ease: "none" },
          scrollTrigger: {
            trigger: "#orbit",
            start: "top top",
            end: orbitSpan,
            pin: true,
            scrub: true,
            invalidateOnRefresh: true,
            onLeave: () => {
              gsap.set("#stage3d", { autoAlpha: 0 })
            },
            onEnterBack: () => {
              gsap.set("#stage3d", { autoAlpha: 1 })
            },
          },
        })
        .to("[data-wheel]", { rotation: -176, ease: "power1.inOut", duration: 1 }, 0)
        .to(stageRig, { spin: Math.PI * 2, ease: "power1.inOut", duration: 1 }, 0)
        .fromTo(
          "[data-stage-in]",
          { y: () => window.innerHeight * 0.27 },
          {
            y: () => window.innerHeight * 1.15,
            ease: "power2.in",
            duration: 0.22,
            immediateRender: false,
          },
          1,
        )

      gsap.fromTo(
        "[data-wheel]",
        { autoAlpha: 0 },
        {
          autoAlpha: 1,
          ease: "none",
          immediateRender: true,
          scrollTrigger: { trigger: "#orbit", start: "top 45%", end: "top top", scrub: true },
        },
      )

      const arcSections = pageRef.current.querySelectorAll<HTMLElement>("section[data-arc]")
      arcSections.forEach((sec) => {
        const arc = sec.querySelector<SVGSVGElement>("[data-arc-svg]")
        if (!arc) return
        gsap.fromTo(
          arc,
          { scaleY: 0 },
          {
            scaleY: 1,
            ease: "none",
            scrollTrigger: { trigger: sec, start: "top bottom", end: "top 55%", scrub: true },
          },
        )
      })

      const bwLetters = pageRef.current.querySelectorAll<HTMLElement>("[data-bigword-letter]")
      gsap.set(bwLetters, { scale: 0.6, autoAlpha: 0 })
      gsap.set("[data-bigword-sparkle]", { autoAlpha: 0 })
      ScrollTrigger.create({
        trigger: "#bigword",
        start: "top 75%",
        once: true,
        onEnter: () => {
          popLetters(bwLetters, 0, { scale: 0.6, autoAlpha: 0 })
          sparkIn("[data-bigword-sparkle]", 0.8)
        },
      })

      ;["#workbench", "#draft-card"].forEach((sel) => {
        const el = pageRef.current?.querySelector<HTMLElement>(sel)
        if (!el) return
        gsap.set(el, { y: 90, rotation: -1.5, autoAlpha: 0 })
        ScrollTrigger.create({
          trigger: el,
          start: "top 88%",
          once: true,
          onEnter: () => {
            gsap.to(el, {
              y: 0,
              rotation: 0,
              autoAlpha: 1,
              duration: 1.2,
              ease: "elastic.out(0.8, 0.75)",
            })
          },
        })
      })

      const drift: Array<[string, gsap.TweenVars, gsap.TweenVars]> = [
        [
          '[data-float-card="fc-lionhead"]',
          { xPercent: 25, yPercent: -63, rotation: 1.3 },
          { xPercent: 30, yPercent: -80, rotation: 0 },
        ],
        [
          '[data-float-card="fc-vongole"]',
          { xPercent: -8, yPercent: 4, rotation: -10.6 },
          { xPercent: -10, yPercent: 0, rotation: -10 },
        ],
        [
          '[data-float-card="fc-pumpkin"]',
          { xPercent: -48, yPercent: -62, rotation: -8.7 },
          { xPercent: -60, yPercent: -80, rotation: -10 },
        ],
        [
          '[data-float-card="fc-slow"]',
          { xPercent: -1, yPercent: -76, rotation: 6.3 },
          { xPercent: 10, yPercent: -100, rotation: 5 },
        ],
      ]
      drift.forEach(([sel, from, to]) => {
        gsap.fromTo(sel, from, {
          ...to,
          ease: "none",
          scrollTrigger: {
            trigger: "[data-closing-section]",
            start: "top bottom",
            end: "bottom top",
            scrub: true,
          },
        })
      })

      if (!needsIntro) {
        ScrollTrigger.refresh()
      }
    },
    { scope: pageRef, dependencies: [motionOn] },
  )

  useGSAP(
    () => {
      if (!heroRevealed || !motionOn || !pageRef.current) return
      const letters = pageRef.current.querySelectorAll<HTMLElement>("[data-hero-letter]")
      gsap.set(letters, { scale: 0.6, autoAlpha: 0 })

      const tl = gsap.timeline()
      tl.fromTo(stageRig, { entrySpin: Math.PI * 2 }, { entrySpin: 0, duration: 1.1, ease: "power2.out" }, 0.1)
        .fromTo("#stage3d", { yPercent: -70 }, { yPercent: 0, duration: 1.1, ease: "elastic.out(1, 0.75)" }, 0.1)
        .fromTo(
          '[data-illu="left"]',
          { xPercent: -100, rotation: -40 },
          { xPercent: 0, rotation: 0, duration: 1.2, ease: "elastic.out(0.8, 0.75)" },
          0.7,
        )
        .fromTo(
          '[data-illu="right"]',
          { xPercent: 100, rotation: 40 },
          { xPercent: 0, rotation: 0, duration: 1.2, ease: "elastic.out(0.8, 0.75)" },
          0.8,
        )
        .fromTo("#site-header", { yPercent: -120 }, { yPercent: 0, duration: 0.6, ease: "elastic.out(1.1, 0.75)" }, 1.0)
        .fromTo(
          "[data-hero-lead], [data-hero-cta], [data-hero-control]",
          { yPercent: 160, autoAlpha: 0 },
          { yPercent: 0, autoAlpha: 1, duration: 0.7, stagger: 0.08, ease: "power3.out" },
          1.0,
        )
        .add(() => {
          lenisRef.current?.start()
          ScrollTrigger.refresh()
        }, 1.9)

      letters.forEach((l, i) => {
        gsap.fromTo(
          l,
          { scale: 0.6, autoAlpha: 0 },
          {
            scale: 1,
            autoAlpha: 1,
            duration: 0.6,
            delay: 0.45 + i * 0.07,
            ease: "elastic.out(2, 0.5)",
            onStart: () => {
              RAINBOW.forEach((c, cIdx) => {
                gsap.delayedCall(cIdx * 0.085, () => {
                  l.style.color = c
                })
              })
              gsap.delayedCall(RAINBOW.length * 0.085, () => {
                l.style.color = ""
              })
            },
          },
        )
      })
    },
    { scope: pageRef, dependencies: [heroRevealed, motionOn] },
  )

  return (
    <div ref={pageRef}>
      {showIntro && (
        <IntroPreloader
          ready={motionOn && introGateOpen}
          onReveal={() => setHeroRevealed(true)}
          onComplete={() => {
            stageActions.markIntroPlayed()
            setIntroDismissed(true)
          }}
        />
      )}

      <DishStage reducedMotion={reducedMotion} />
      <SiteHeader onAnchorClick={scrollToHash} />

      <main id="top">
        <HeroSection motionOn={motionOn} onCtaClick={() => scrollToHash("#scaling")} />
        <OrbitSection />
        <DuoBandSection />
        <WorkbenchSection />
        <ShelfSection motionOn={motionOn} />
        <ManifestoSection />
        <CookingSection />
        <ApprovalSection />
        <SpecsSection />
        <ClosingSection onAnchorClick={scrollToHash} />
      </main>

      <SiteFooter onAnchorClick={scrollToHash} />
    </div>
  )
}
