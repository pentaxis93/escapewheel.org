const notice = document.querySelector("#journal-status")
const sessionNotice = document.querySelector("#journal-session-status")
const signedOut = "Your sign-in has ended. Open the journal again to sign in."
const unconfirmedSave = "The service could not confirm the save. Check the saved entry before trying again."
let region = document.querySelector("#journal-private")
let original = ""
let active = true
let saving = false
let verification
let expiryTimer
let refreshTimer
let request

function textarea() {
  return region?.querySelector("#journal-body")
}

function dirty() {
  const field = textarea()
  return field && field.value !== original
}

function clearPrivate(message) {
  active = false
  request?.abort()
  clearTimeout(expiryTimer)
  clearTimeout(refreshTimer)
  original = ""
  const field = textarea()
  if (field) {
    field.value = ""
    field.defaultValue = ""
  }
  region?.replaceChildren()
  sessionNotice.textContent = ""
  if (message) notice.textContent = message
}

function verify() {
  if (!active) return
  verification ??= checkSession().finally(() => { verification = undefined })
  return verification
}

async function checkSession() {
  let response
  try {
    response = await fetch("/journal/session/", {
      cache: "no-store",
      redirect: "error",
      headers: { "X-Course-Form-Token": region.dataset.session },
    })
  } catch {
    // Retry on the next scheduled check.
  }
  if (!active) return false
  if (response?.status === 204) {
    sessionNotice.textContent = ""
    return true
  }
  if (response?.status === 401) {
    clearPrivate(signedOut)
  } else if (!sessionNotice.textContent) {
    sessionNotice.textContent = "Your sign-in could not be checked. The journal will try again."
  }
  return false
}

function schedule() {
  clearTimeout(expiryTimer)
  clearTimeout(refreshTimer)
  const expires = Number(region.dataset.expires)
  const warn = () => {
    notice.textContent = "Your sign-in is due to expire soon. Save your words before it ends."
  }
  const remaining = expires - Date.now()
  if (remaining > 0) {
    if (remaining <= 120000) warn()
    else refreshTimer = setTimeout(warn, remaining - 120000)
  }
  expiryTimer = setTimeout(() => {
    clearPrivate("The displayed sign-in time ended. Open the journal again to check.")
  }, Math.max(0, remaining))
}

async function save(form) {
  saving = true
  request = new AbortController()
  const draft = textarea().value
  const body = new URLSearchParams(new FormData(form))
  const button = form.querySelector("button")
  button.disabled = true
  try {
    const response = await fetch(form.action, {
      method: "POST",
      body,
      cache: "no-store",
      redirect: "error",
      signal: request.signal,
    })
    if (!active) return
    if (response.status === 401) {
      clearPrivate(signedOut)
      return
    }
    if (response.status === 403) {
      notice.textContent = "Writing is unavailable. You can copy your unsaved words."
      return
    }
    if (!response.ok && response.status !== 409) {
      notice.textContent = response.status === 413
        ? "The entry is too large or contains an unsupported character. It has not been saved."
        : unconfirmedSave
      await verify()
      return
    }
    // Recheck the session before displaying a response that contains words.
    const verified = await verify()
    if (!active) return
    if (!verified) {
      notice.textContent = unconfirmedSave
      return
    }
    const reply = new DOMParser().parseFromString(await response.text(), "text/html")
    if (!active) return
    const next = reply.querySelector("#journal-private")
    if (!next || next.dataset.session !== region.dataset.session || next.dataset.page !== region.dataset.page) {
      notice.textContent = unconfirmedSave
      return
    }
    const current = textarea().value
    region.replaceWith(next)
    region = next
    notice.textContent = reply.querySelector("#journal-status").textContent
    if (response.ok) original = textarea()?.value ?? ""
    // Keep edits made while the save was in flight.
    if (textarea() && current !== draft) {
      textarea().value = current
      notice.textContent += " You have further unsaved edits."
    }
    if (response.status === 409 && textarea()) {
      original = ""
      textarea().focus()
    }
    schedule()
  } catch {
    if (active) {
      notice.textContent = unconfirmedSave
      await verify()
    }
  } finally {
    button.disabled = false
    saving = false
  }
}

async function signOut(form) {
  const body = new URLSearchParams(new FormData(form))
  clearPrivate("Signing out…")
  try {
    const response = await fetch(form.action, { method: "POST", body, cache: "no-store" })
    if (response.ok && response.redirected) {
      window.location.replace("/course/sign-in/")
      return
    }
  } catch {
    // The form's private contents were cleared before trying to sign out.
  }
  notice.textContent = "Sign-out could not be confirmed. Open the journal again to check."
}

if (region) {
  original = textarea()?.value ?? ""
  const page = region.dataset.page
  schedule()
  document.addEventListener("submit", event => {
    const form = event.target
    if (form.id === "journal-save") {
      event.preventDefault()
      if (active && !saving) save(form)
    } else if (form.getAttribute("action") === "/course/sign-out") {
      event.preventDefault()
      if (!dirty() || window.confirm("Leave your unsaved words and sign out?")) signOut(form)
    }
  })
  window.addEventListener("beforeunload", event => {
    if (!active || (!dirty() && !saving)) return
    event.preventDefault()
    event.returnValue = true
  })
  window.addEventListener("pagehide", () => clearPrivate())
  window.addEventListener("pageshow", event => {
    if (event.persisted) window.location.replace(page)
    else verify()
  })
  window.addEventListener("focus", verify)
  document.addEventListener("visibilitychange", () => {
    if (document.visibilityState === "visible") verify()
  })
  setInterval(() => {
    if (document.visibilityState === "visible") verify()
  }, 15000)
}
