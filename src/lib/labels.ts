import type { BindingGroup, InputTrigger, MacroRepeatMode, OutputAction } from "@/types/anybind"

export const groups: BindingGroup[] = ["mouse", "keyboard", "combo"]
export const repeatLabels: Record<MacroRepeatMode, string> = { once: "Once", whileHeld: "WhileHeld", toggle: "Toggle" }
export const mouseLabels = { left: "Left Click", right: "Right Click", middle: "Middle Click", x1: "Mouse X1", x2: "Mouse X2" }
export const modifiers = [[0x11, "Ctrl"], [0x10, "Shift"], [0x12, "Alt"], [0x5b, "Win"]] as const
export const englishLabel = (value: string) => /^playPause$/i.test(value) ? "Play/Pause"
  : value.replace(/([a-z])([A-Z])/g, "$1 $2").replace(/\b\w/g, c => c.toUpperCase()).replace(/\bDpi\b/g, "DPI")
export function formatGroup(group: BindingGroup) {
  return { mouse: "Mouse", keyboard: "Keyboard", combo: "Multi-step Combo" }[group]
}
export function formatTrigger(trigger: InputTrigger): string {
  switch (trigger.type) {
    case "mouseButton": return mouseLabels[trigger.button]
    case "mouseScroll": return "Scroll " + englishLabel(trigger.dir)
    case "key": return trigger.label || formatVk(trigger.vk)
    case "rawHid": return trigger.label || `HID ${trigger.usagePage.toString(16)}:${trigger.usage.toString(16)}`
    case "combo": return [trigger.hold, ...(trigger.extraHolds ?? []), trigger.press].map(formatTrigger).join(" + ")
  }
}
function formatVk(vk: number) {
  return vk >= 48 && vk <= 90 ? String.fromCharCode(vk) : `VK ${vk.toString(16).toUpperCase()}`
}
export function formatAction(action: OutputAction): string {
  switch (action.type) {
    case "keyboardKey": return action.label || formatVk(action.vk)
    case "mouseAction":
    case "multimedia":
    case "systemAction":
    case "webBrowser": return englishLabel(action.action)
    case "launchApp": return action.path ? `Launch app · ${action.path.split(/[\\/]/).at(-1)}` : "Launch app"
    case "shortcutKeys": return action.key ? [...action.modifiers.map(vk => modifiers.find(([key]) => key === vk)?.[1] ?? formatVk(vk)), action.label || formatVk(action.key)].join(" + ") : "Key chord"
    case "macro": return `Macro · ${repeatLabels[action.mode]}`
    case "webLink": return `Web link · ${action.url}`
    case "email": return `Email · ${action.address}`
    default: return englishLabel(action.type)
  }
}
export function blocksLeftClick(trigger: InputTrigger, action: OutputAction) {
  return trigger.type === "mouseButton" && trigger.button === "left" && action.type === "disable"
}
