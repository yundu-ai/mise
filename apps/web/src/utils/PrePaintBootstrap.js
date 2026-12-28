;(() => {
  try {
    const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches
    document.documentElement.classList.add(reduced ? "is-reduced" : "has-motion")
    const raw = localStorage.getItem("__PREFERENCES_STORAGE_KEY__")
    if (!raw) return
    const parsed = JSON.parse(raw)
    const st = parsed?.state
    if (st && (st.locale === "zh-CN" || st.locale === "en-US")) {
      document.documentElement.setAttribute("lang", st.locale)
    }
  } catch {}
})()
