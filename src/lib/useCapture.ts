import { useEffect, useEffectEvent, useRef } from "react"
import { api } from "@/lib/tauri"
import type { CaptureEvent, CaptureMode, InputTrigger } from "@/types/anybind"

// Capture is global to the backend. Serialize start and cleanup across views.
let captureQueue = Promise.resolve()
function enqueue(command: () => Promise<void>) {
  const next = captureQueue.then(command)
  captureQueue = next.catch(() => {})
  return next
}

const EXTENDED_CODES = new Set([
  "Insert", "Delete", "Home", "End", "PageUp", "PageDown",
  "ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight",
  "ControlRight", "AltRight", "MetaLeft", "MetaRight", "ContextMenu",
  "NumpadDivide", "NumpadEnter", "NumLock", "PrintScreen",
])

function domKeyToTrigger(event: KeyboardEvent): InputTrigger | null {
  let vk = event.keyCode || event.which
  if (!vk) return null
  // Map generic Shift/Ctrl/Alt to L/R virtual keys matching Windows WH_KEYBOARD_LL
  if (vk === 16) vk = event.code === "ShiftRight" ? 0xa1 : 0xa0
  else if (vk === 17) vk = event.code === "ControlRight" ? 0xa3 : 0xa2
  else if (vk === 18) vk = event.code === "AltRight" ? 0xa5 : 0xa4
  const extended = EXTENDED_CODES.has(event.code)
  const label = event.key.length === 1 ? event.key.toUpperCase() : event.key
  return { type: "key", vk, scan: 0, extended, label }
}

export function useCapture(
  mode: CaptureMode | null,
  onEvent: (event: CaptureEvent) => void,
  onCancel: () => void,
  onError: (error: unknown) => void,
) {
  const receive = useEffectEvent(onEvent)
  const cancel = useEffectEvent(onCancel)
  const fail = useEffectEvent(onError)
  const handledRef = useRef(false)

  useEffect(() => {
    if (!mode) return
    handledRef.current = false
    let disposed = false
    let unlisten: (() => void) | undefined
    let started = false

    const deliver = (event: CaptureEvent) => {
      if (disposed || handledRef.current) return
      handledRef.current = true
      receive(event)
    }

    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault()
        event.stopImmediatePropagation()
        cancel()
        return
      }
      if ((mode === "keyboard" || mode === "all") && !event.repeat) {
        const trigger = domKeyToTrigger(event)
        if (trigger) {
          event.preventDefault()
          event.stopImmediatePropagation()
          deliver({ trigger, timestampMs: Date.now() })
        }
      }
    }
    window.addEventListener("keydown", onKey, true)
    void enqueue(async () => {
      if (disposed) return
      unlisten = await api.onCapture(event => {
        if (disposed) return
        if (event.trigger.type === "key" && event.trigger.vk === 0x1b) cancel()
        else deliver(event)
      })
      if (!disposed) {
        started = true
        await api.capture(mode)
      }
    }).catch(error => { if (!disposed) { fail(error); cancel() } })
    return () => {
      disposed = true
      window.removeEventListener("keydown", onKey, true)
      void enqueue(async () => {
        unlisten?.()
        if (started) await api.stopCapture()
      }).catch(() => {})
    }
  }, [mode])
}
