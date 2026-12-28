import { CaretLeftIcon, CaretRightIcon, MinusIcon, PlusIcon } from "@phosphor-icons/react"
import { cn } from "cn"
import { gsap } from "gsap"
import { type CSSProperties, useCallback, useEffect, useRef } from "react"
import { useTranslation } from "react-i18next"

import { Button } from "@/components/ui/button"
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group"
import type { CameraPreset, MoodId } from "@/lib/schemas/recipe"
import { MOOD_ORDER, stageActions, stageRig, stageSelectors, useStageStore } from "@/stores/stage"

interface HeroSectionProps {
  motionOn: boolean
  onCtaClick: () => void
}

type IllustrationStyle = CSSProperties & { "--s": string; "--r": string }

const MOOD_SURFACE_CLASSES: Record<MoodId, string> = {
  terracotta: "bg-mood-terracotta text-foreground [--c1:#fffdf8] [--c2:#4f6d5a] [--c3:#c25938] [--c4:#f4d27a]",
  sage: "bg-mood-sage text-foreground [--c1:#fffdf8] [--c2:#3f5b4a] [--c3:#e0775a] [--c4:#f4d27a]",
  charcoal: "dark bg-background text-foreground [--c1:#df7655] [--c2:#7b9e87] [--c3:#e0a93b] [--c4:#3c3630]",
}

const LEFT_ITEMS: Array<{ id: string; href: string; style: IllustrationStyle }> = [
  {
    id: "l-garlic",
    href: "#i-garlic",
    style: { left: "5%", bottom: "22%", "--s": "clamp(96px,13vw,190px)", "--r": "-14deg" },
  },
  {
    id: "l-leaf",
    href: "#i-leaf",
    style: { left: "21%", bottom: "44%", "--s": "clamp(110px,15vw,230px)", "--r": "24deg" },
  },
  {
    id: "l-lemon",
    href: "#i-lemon",
    style: { left: "1%", bottom: "58%", "--s": "clamp(80px,10vw,150px)", "--r": "10deg" },
  },
  {
    id: "l-spark-1",
    href: "#i-spark",
    style: { left: "34%", bottom: "28%", "--s": "clamp(28px,3.4vw,54px)", "--r": "0deg" },
  },
  {
    id: "l-spark-2",
    href: "#i-spark",
    style: { left: "12%", bottom: "76%", "--s": "clamp(26px,3vw,46px)", "--r": "12deg" },
  },
]

const RIGHT_ITEMS: Array<{ id: string; href: string; flip?: boolean; style: IllustrationStyle }> = [
  {
    id: "r-chili",
    href: "#i-chili",
    style: { right: "6%", bottom: "22%", "--s": "clamp(110px,15vw,220px)", "--r": "28deg" },
  },
  {
    id: "r-leaf",
    href: "#i-leaf",
    flip: true,
    style: { right: "22%", bottom: "46%", "--s": "clamp(100px,14vw,210px)", "--r": "-26deg" },
  },
  {
    id: "r-pepper",
    href: "#i-pepper",
    style: { right: "2%", bottom: "60%", "--s": "clamp(70px,9vw,130px)", "--r": "-8deg" },
  },
  {
    id: "r-spark-1",
    href: "#i-spark",
    style: { right: "34%", bottom: "28%", "--s": "clamp(30px,3.6vw,58px)", "--r": "0deg" },
  },
  {
    id: "r-spark-2",
    href: "#i-spark",
    style: { right: "14%", bottom: "78%", "--s": "clamp(24px,2.8vw,42px)", "--r": "-10deg" },
  },
]

export function HeroSection({ motionOn, onCtaClick }: HeroSectionProps) {
  const { t } = useTranslation("home")
  const mood = useStageStore(stageSelectors.mood)
  const cameraPreset = useStageStore(stageSelectors.cameraPreset)
  const isDraggingOrbit = useStageStore(stageSelectors.isDraggingOrbit)

  const heroRef = useRef<HTMLElement>(null)
  const moodPillRef = useRef<HTMLButtonElement>(null)
  const moodBusyRef = useRef(false)

  const orbitHitRef = useCallback((node: HTMLDivElement | null) => {
    stageActions.setOrbitHitElement(node)
  }, [])

  useEffect(
    () => () => {
      stageActions.setOrbitHitElement(null)
    },
    [],
  )

  const switchMood = (dir: -1 | 1) => {
    if (moodBusyRef.current) return
    const idx = MOOD_ORDER.indexOf(mood)
    const nextMood = MOOD_ORDER[(idx + dir + MOOD_ORDER.length) % MOOD_ORDER.length] ?? "terracotta"

    if (!motionOn || !heroRef.current) {
      stageActions.setMood(nextMood)
      return
    }

    moodBusyRef.current = true
    const pillEl = moodPillRef.current
    const w0 = pillEl?.offsetWidth ?? 208
    const leftIllu = heroRef.current.querySelector('[data-illu="left"]')
    const rightIllu = heroRef.current.querySelector('[data-illu="right"]')
    const allIllu = heroRef.current.querySelectorAll("[data-illu]")

    const tl = gsap.timeline({
      onComplete: () => {
        moodBusyRef.current = false
      },
    })

    tl.to(stageRig, { moodSpin: 0.3 * dir * Math.PI * 2, duration: 0.3, ease: "power2.in" }, 0)
      .to(stageRig, { moodSpin: dir * Math.PI * 2, duration: 1.3, ease: "elastic.out(0.34, 0.26)" }, 0.3)
      .set(stageRig, { moodSpin: 0 })
      .to(stageRig, { nudgeX: -0.05 * dir, duration: 0.5, yoyo: true, repeat: 1, ease: "power1.inOut" }, 0)

    if (leftIllu && rightIllu) {
      tl.to(leftIllu, { rotation: -30 * dir, duration: 0.4, ease: "power2.in" }, 0)
        .to(rightIllu, { rotation: 30 * dir, duration: 0.4, ease: "power2.in" }, 0)
        .add(() => {
          stageActions.setMood(nextMood)
          if (pillEl) {
            requestAnimationFrame(() => {
              const w1 = pillEl.offsetWidth
              gsap.fromTo(
                pillEl,
                { width: w0 },
                { width: w1, duration: 0.5, ease: "power4.inOut", clearProps: "width" },
              )
            })
          }
        }, 0.3)
        .to(allIllu, { rotation: 0, duration: 1.2, ease: "elastic.out(0.34, 0.26)" }, 0.4)
    } else {
      tl.add(() => stageActions.setMood(nextMood), 0.3)
    }
  }

  const line1 = t("hero.line1")
  const line2 = t("hero.line2")
  const line1Chars = [...line1].map((ch, pos) => ({ id: `h1-${pos}`, ch }))
  const line2Chars = [...line2].map((ch, pos) => ({ id: `h2-${pos}`, ch }))

  return (
    <section
      ref={heroRef}
      id="hero"
      data-mood={mood}
      aria-labelledby="hero-title"
      className={cn(
        "relative h-svh min-h-[560px] touch-pan-y overflow-hidden transition-[background-color,color] duration-400",
        MOOD_SURFACE_CLASSES[mood],
      )}
    >
      <div
        ref={orbitHitRef}
        id="orbit-hit"
        className={cn("absolute inset-0 z-6 touch-pan-y", isDraggingOrbit ? "cursor-grabbing" : "cursor-grab")}
        title={t("hero.orbitTitle")}
      />

      <div
        data-illu="left"
        className="pointer-events-none absolute bottom-0 left-0 z-1 h-[52vh] w-[80vw] origin-bottom-left md:h-[min(74vh,640px)] md:w-[min(54vw,760px)]"
        aria-hidden="true"
      >
        <div data-illu-in="left" className="absolute inset-0 origin-bottom-left">
          {LEFT_ITEMS.map((item) => (
            <svg key={item.id} className="absolute size-(--s) rotate-(--r) overflow-visible" style={item.style}>
              <use href={item.href} />
            </svg>
          ))}
        </div>
      </div>

      <div
        data-illu="right"
        className="pointer-events-none absolute right-0 bottom-0 z-1 h-[52vh] w-[80vw] origin-bottom-right md:h-[min(74vh,640px)] md:w-[min(54vw,760px)]"
        aria-hidden="true"
      >
        <div data-illu-in="right" className="absolute inset-0 origin-bottom-right">
          {RIGHT_ITEMS.map((item) => (
            <svg
              key={item.id}
              className={cn("absolute size-(--s) rotate-(--r) overflow-visible", item.flip && "-scale-x-100")}
              style={item.style}
            >
              <use href={item.href} />
            </svg>
          ))}
        </div>
      </div>

      <h1
        id="hero-title"
        data-hero-title
        className="pointer-events-none absolute inset-x-0 top-[calc(var(--nav-h)+3vh)] z-2 m-0 text-center type-display text-[clamp(2.8rem,7.8vw,8.4rem)]"
      >
        <span className="block" aria-label={line1}>
          {line1Chars.map((item) => (
            <span
              key={item.id}
              data-hero-letter
              className="inline-block origin-[50%_70%] will-change-transform"
              aria-hidden="true"
            >
              {item.ch === " " ? "\u00A0" : item.ch}
            </span>
          ))}
        </span>
        <span className="block" aria-label={line2}>
          {line2Chars.map((item) => (
            <span
              key={item.id}
              data-hero-letter
              className="inline-block origin-[50%_70%] will-change-transform"
              aria-hidden="true"
            >
              {item.ch === " " ? "\u00A0" : item.ch}
            </span>
          ))}
        </span>
      </h1>

      <p
        data-hero-lead
        className="absolute inset-x-(--gutter) top-[calc(var(--nav-h)+20svh)] z-10 m-0 text-center text-sm leading-relaxed md:top-auto md:right-auto md:bottom-[6vh] md:max-w-[26ch] md:text-left md:text-[15px]"
      >
        {t("hero.lead")}
      </p>

      <div data-hero-cta className="absolute right-(--gutter) bottom-[6vh] z-10 hidden md:block">
        <Button
          variant="tactile-primary"
          size="lg"
          render={
            <a
              href="#scaling"
              aria-label={t("hero.cta")}
              onClick={(e) => {
                e.preventDefault()
                onCtaClick()
              }}
            />
          }
          nativeButton={false}
        >
          {t("hero.cta")}
        </Button>
      </div>

      <fieldset
        data-hero-control
        className="absolute bottom-[calc(5vh+58px)] left-1/2 z-10 m-0 inline-flex -translate-x-1/2 items-center gap-0.5 rounded-4xl border border-hairline bg-card/92 p-1 shadow-tactile-sm"
        aria-label={t("hero.camGroupAria")}
      >
        <ToggleGroup
          value={[cameraPreset]}
          onValueChange={(next) => {
            const val = next[0] as CameraPreset | undefined
            if (val) stageActions.setCameraPreset(val)
          }}
          variant="camera"
          size="xs"
          spacing={0}
        >
          <ToggleGroupItem value="iso">{t("hero.camIso")}</ToggleGroupItem>
          <ToggleGroupItem value="top">{t("hero.camTop")}</ToggleGroupItem>
          <ToggleGroupItem value="front">{t("hero.camFront")}</ToggleGroupItem>
        </ToggleGroup>

        <span className="mx-1 h-3.5 w-px bg-current/25" aria-hidden="true" />

        <Button
          variant="ghost"
          size="icon-xs"
          onClick={() => stageActions.stepZoom(-0.14)}
          aria-label={t("hero.zoomInAria")}
        >
          <PlusIcon />
        </Button>
        <Button
          variant="ghost"
          size="icon-xs"
          onClick={() => stageActions.stepZoom(0.14)}
          aria-label={t("hero.zoomOutAria")}
        >
          <MinusIcon />
        </Button>
      </fieldset>

      <fieldset
        data-hero-control
        data-mood-switcher
        className="absolute bottom-[5vh] left-1/2 z-10 m-0 inline-flex -translate-x-1/2 items-center gap-2.5 border-0 p-0"
        aria-label={t("hero.moodGroupAria")}
      >
        <Button variant="tactile" size="icon" onClick={() => switchMood(-1)} aria-label={t("hero.moodPrevAria")}>
          <CaretLeftIcon weight="bold" />
        </Button>

        <Button
          ref={moodPillRef}
          variant={mood === "sage" ? "tactile-sage" : "tactile-primary"}
          size="lg"
          onClick={() => switchMood(1)}
          className="min-w-[180px] overflow-hidden md:min-w-[216px]"
        >
          {t(`hero.moods.${mood}`)}
        </Button>

        <Button variant="tactile" size="icon" onClick={() => switchMood(1)} aria-label={t("hero.moodNextAria")}>
          <CaretRightIcon weight="bold" />
        </Button>
      </fieldset>
    </section>
  )
}
