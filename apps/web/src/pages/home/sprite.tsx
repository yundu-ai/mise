export function IllustrationSprite() {
  const outline = "stroke-(--il-stroke) [stroke-linecap:round] [stroke-linejoin:round] [stroke-width:3]"
  const line = "fill-none stroke-(--il-stroke) [stroke-linecap:round] [stroke-linejoin:round] [stroke-width:2.5]"

  return (
    <svg width="0" height="0" className="pointer-events-none absolute" aria-hidden="true" focusable="false">
      <defs>
        <symbol id="i-garlic" viewBox="0 0 100 100">
          <path
            className={`${outline} fill-(--c1,#fffdf8)`}
            d="M50 10C52 22 58 26 66 34C80 46 82 66 70 80C62 90 38 90 30 80C18 66 20 46 34 34C42 26 48 22 50 10Z"
          />
          <path className={line} d="M50 18V86M39 36C33 54 35 74 43 86M61 36C67 54 65 74 57 86" />
        </symbol>
        <symbol id="i-leaf" viewBox="0 0 100 100">
          <path className={`${outline} fill-(--c2,#4f6d5a)`} d="M12 88C10 50 40 14 90 10C92 58 62 90 12 88Z" />
          <path className={line} d="M14 86C38 62 60 40 86 14M40 62L40 40M56 48L72 50M32 74L16 66" />
        </symbol>
        <symbol id="i-chili" viewBox="0 0 100 100">
          <path
            className={`${outline} fill-(--c3,#c25938)`}
            d="M70 16C80 12 86 20 78 26C60 36 62 58 44 76C34 86 20 92 10 86C22 80 28 70 34 58C44 38 52 26 70 16Z"
          />
          <path className={line} d="M70 16C68 8 74 4 80 6" />
        </symbol>
        <symbol id="i-lemon" viewBox="0 0 100 100">
          <circle className={`${outline} fill-(--c4,#f4d27a)`} cx="50" cy="50" r="40" />
          <circle className={`${outline} fill-(--c1,#fffdf8)`} cx="50" cy="50" r="31" />
          <path className={line} d="M50 50V20M50 50L76 35M50 50L76 65M50 50V80M50 50L24 65M50 50L24 35" />
        </symbol>
        <symbol id="i-spark" viewBox="0 0 100 100">
          <path
            className={`${outline} fill-(--c1,#fffdf8)`}
            d="M50 4C54 30 70 46 96 50C70 54 54 70 50 96C46 70 30 54 4 50C30 46 46 30 50 4Z"
          />
        </symbol>
        <symbol id="i-pepper" viewBox="0 0 100 100">
          <circle className={`${outline} fill-(--c3,#c25938)`} cx="30" cy="58" r="16" />
          <circle className={`${outline} fill-(--c3,#c25938)`} cx="62" cy="36" r="14" />
          <circle className={`${outline} fill-(--c3,#c25938)`} cx="68" cy="72" r="12" />
        </symbol>
      </defs>
    </svg>
  )
}
