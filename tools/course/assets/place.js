const controls = document.querySelector("#progress")
let timer
let refreshing = false

function schedule() {
  clearTimeout(timer)
  const delay = Number(controls?.querySelector("[data-refresh-after]")?.dataset.refreshAfter)
  if (Number.isFinite(delay)) {
    timer = setTimeout(refresh, Math.max(1000, delay))
  }
}

async function refresh() {
  if (!controls || refreshing || document.visibilityState === "hidden") return
  refreshing = true
  try {
    const response = await fetch("/progress/", { cache: "no-store", redirect: "error" })
    if (!response.ok) return
    const focused = document.activeElement
    const zone = controls.querySelector("select[name=zone]")?.value
    if (controls.contains(focused) && focused.name === "zone") return
    controls.innerHTML = await response.text()
    const replacement = controls.querySelector("select[name=zone]")
    if (replacement && zone) replacement.value = zone
    if (focused instanceof HTMLButtonElement && focused.id) {
      document.getElementById(focused.id)?.focus()
    }
  } catch {
    // The full page and its forms remain usable if refresh fails.
  } finally {
    refreshing = false
    schedule()
  }
}

window.addEventListener("focus", refresh)
window.addEventListener("pageshow", event => {
  if (event.persisted) refresh()
})
document.addEventListener("visibilitychange", refresh)
schedule()
