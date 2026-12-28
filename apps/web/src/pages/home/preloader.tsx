import { useGSAP } from "@gsap/react"
import { gsap } from "gsap"
import { useRef } from "react"
import { useTranslation } from "react-i18next"

const RAINBOW = ["#C25938", "#4F6D5A", "#E0A93B", "#3E5C86", "#C9788A", "#E0775A"]
const DOT_COLORS = ["#C25938", "#4F6D5A", "#E0A93B", "#C9788A", "#3E5C86", "#E0775A"]

const WIPE_DOTS = Array.from({ length: 9 }, (_, i) => {
  const gx = i % 3
  const gy = Math.floor(i / 3)
  return {
    id: `dot-${gx}-${gy}`,
    left: `${17 + gx * 33}%`,
    top: `${17 + gy * 33}%`,
    color: DOT_COLORS[i % DOT_COLORS.length] ?? "#C25938",
  }
})

interface IntroPreloaderProps {
  ready: boolean
  onReveal: () => void
  onComplete: () => void
}

export function IntroPreloader({ ready, onReveal, onComplete }: IntroPreloaderProps) {
  const { t } = useTranslation("home")
  const rootRef = useRef<HTMLDivElement>(null)
  const startedRef = useRef(false)

  const introWord = t("intro.word")
  const chars = [...introWord].map((ch, pos) => ({ id: `intro-ch-${pos}`, ch }))

  useGSAP(
    () => {
      if (!ready || startedRef.current || !rootRef.current) return
      startedRef.current = true

      const letters = rootRef.current.querySelectorAll<HTMLElement>("[data-intro-letter]")
      const dots = rootRef.current.querySelectorAll<HTMLElement>("[data-wipe-dot]")

      const rainbow = (el: HTMLElement) => {
        RAINBOW.forEach((c, idx) => {
          gsap.delayedCall(idx * 0.085, () => {
            el.style.color = c
          })
        })
        gsap.delayedCall(RAINBOW.length * 0.085, () => {
          el.style.color = ""
        })
      }

      gsap.set(letters, { scale: 0.8, autoAlpha: 0 })
      gsap.set("[data-intro-sub]", { yPercent: 100, autoAlpha: 0 })
      gsap.set("[data-intro-sparkle]", { autoAlpha: 0 })

      const tl = gsap.timeline({ delay: 0.1 })
      letters.forEach((letter, idx) => {
        tl.to(
          letter,
          {
            scale: 1,
            autoAlpha: 1,
            duration: 0.55,
            ease: "elastic.out(2, 0.5)",
            onComplete: () => rainbow(letter),
          },
          0.25 + idx * 0.06,
        )
      })

      tl.to(
        "[data-intro-sub]",
        {
          yPercent: 0,
          autoAlpha: 1,
          duration: 0.85,
          stagger: 0.08,
          ease: "elastic.out(0.8, 0.35)",
        },
        0.8,
      )

      tl.fromTo(
        "[data-intro-sparkle]",
        {
          y: 200,
          scale: 0.5,
          rotation: () => gsap.utils.random(-360, 360),
        },
        {
          y: 0,
          scale: () => gsap.utils.random(0.6, 1),
          rotation: 0,
          autoAlpha: 1,
          duration: 1.2,
          stagger: 0.08,
          ease: "elastic.out(0.8, 0.35)",
        },
        0.95,
      )

      tl.to(
        dots,
        {
          scale: 1,
          duration: 0.6,
          stagger: { each: 0.04, from: "center" },
          ease: "power3.in",
        },
        1.95,
      )

      tl.add(() => {
        gsap.set("[data-intro-core]", { autoAlpha: 0 })
        if (rootRef.current) {
          rootRef.current.style.background = "transparent"
        }
        onReveal()
      })

      tl.to(dots, {
        scale: 0,
        duration: 0.7,
        stagger: { each: 0.04, from: "edges" },
        ease: "power3.out",
      })

      tl.add(() => {
        onComplete()
      })
    },
    { scope: rootRef, dependencies: [ready] },
  )

  return (
    <div
      ref={rootRef}
      id="intro"
      className="fixed inset-0 z-[100] hidden items-center justify-center overflow-hidden bg-background in-[.has-motion]:flex"
      aria-hidden="true"
    >
      <div data-intro-core className="relative px-6 text-center">
        <div
          aria-label={introWord}
          className="font-serif text-[clamp(3.6rem,15vw,12rem)] leading-[1.05] font-bold tracking-[-0.02em] text-foreground"
        >
          {chars.map((item) => (
            <span
              key={item.id}
              data-intro-letter
              className="inline-block origin-[50%_70%] will-change-transform"
              aria-hidden="true"
            >
              {item.ch === " " ? "\u00A0" : item.ch}
            </span>
          ))}
        </div>
        <div className="mt-4.5 flex flex-col items-center text-[clamp(1rem,2vw,1.45rem)] font-semibold text-foreground">
          <span className="block overflow-hidden py-0.5">
            <span data-intro-sub className="block">
              {t("intro.sub1")}
            </span>
          </span>
          <span className="block overflow-hidden py-0.5">
            <span data-intro-sub className="block">
              {t("intro.sub2")}
            </span>
          </span>
        </div>
        <svg
          data-intro-sparkle
          className="absolute -top-[12%] -left-[2%] h-auto w-[clamp(26px,3.4vw,54px)] [--c1:var(--primary)]"
          viewBox="0 0 100 100"
        >
          <use href="#i-spark" />
        </svg>
        <svg
          data-intro-sparkle
          className="absolute top-[4%] -right-[1%] h-auto w-[clamp(26px,3.4vw,54px)] [--c1:#e0a93b]"
          viewBox="0 0 100 100"
        >
          <use href="#i-spark" />
        </svg>
        <svg
          data-intro-sparkle
          className="absolute -bottom-[26%] left-[8%] h-auto w-[clamp(26px,3.4vw,54px)] [--c1:var(--sage)]"
          viewBox="0 0 100 100"
        >
          <use href="#i-spark" />
        </svg>
        <svg
          data-intro-sparkle
          className="absolute right-[10%] -bottom-[20%] h-auto w-[clamp(26px,3.4vw,54px)] [--c1:#c9788a]"
          viewBox="0 0 100 100"
        >
          <use href="#i-spark" />
        </svg>
      </div>
      <div className="pointer-events-none absolute inset-0">
        {WIPE_DOTS.map((dot) => (
          <div
            key={dot.id}
            data-wipe-dot
            className="absolute -mt-[39vmax] -ml-[39vmax] size-[78vmax] scale-0 rounded-full will-change-transform"
            style={{ left: dot.left, top: dot.top, background: dot.color }}
          />
        ))}
      </div>
    </div>
  )
}
