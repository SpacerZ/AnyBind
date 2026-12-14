import type { CatalogCategory, CatalogEntry, InputTrigger } from "@/types/anybind"

export function catalogEntries(categories: CatalogCategory[]): CatalogEntry[] {
  return categories.flatMap(category => [...category.entries, ...catalogEntries(category.subcategories)])
}

export function sameTrigger(a: InputTrigger, b: InputTrigger) {
  if (a.type === "key" && b.type === "key") return a.vk === b.vk && a.extended === b.extended && (!a.scan || !b.scan || a.scan === b.scan)
  if (a.type === "mouseButton" && b.type === "mouseButton") return a.button === b.button
  if (a.type === "mouseScroll" && b.type === "mouseScroll") return a.dir === b.dir
  if (a.type === "rawHid" && b.type === "rawHid") return a.usagePage === b.usagePage && a.usage === b.usage && a.vendorId === b.vendorId && a.productId === b.productId && a.buttonIndex === b.buttonIndex
  return false
}

export function normalizeCapturedKey(trigger: InputTrigger, entries: CatalogEntry[]): InputTrigger {
  if (trigger.type !== "key") return trigger
  return { ...trigger, label: entries.find(entry => entry.trigger?.type === "key" && sameTrigger(entry.trigger, trigger))?.label
    ?? `VK ${trigger.vk.toString(16).toUpperCase()}` }
}
