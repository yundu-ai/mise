import { cn } from "cn"

interface SectionArcProps {
  fillClassName: string
  className?: string
}

export function SectionArc({ fillClassName, className }: SectionArcProps) {
  return (
    <svg
      data-arc-svg
      viewBox="0 0 1517 93"
      preserveAspectRatio="none"
      className={cn(
        "pointer-events-none absolute inset-x-0 bottom-[calc(100%-1px)] block h-[clamp(36px,6vw,96px)] w-full origin-bottom in-[.is-reduced]:hidden",
        className,
      )}
      aria-hidden="true"
    >
      <path d="M0 93V72C380 -14 1137 -14 1517 72V93Z" className={fillClassName} />
    </svg>
  )
}
