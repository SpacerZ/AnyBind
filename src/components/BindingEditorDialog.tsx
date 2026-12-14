import { useEffect, useMemo, useRef, useState } from "react"
import { Ban, CheckCircle2, ChevronDown, FolderOpen, Keyboard, Layers, Mouse, Music, Play, Plus, Radio, Search, Sparkles, Trash2, TriangleAlert, Zap } from "lucide-react"
import { toast } from "sonner"
import { Alert, AlertDescription } from "@/components/ui/alert"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Checkbox } from "@/components/ui/checkbox"
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "@/components/ui/collapsible"
import { Dialog, DialogContent, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover"
import { ScrollArea } from "@/components/ui/scroll-area"
import { Choice } from "@/components/WorkspaceControls"
import { catalogEntries, normalizeCapturedKey, sameTrigger } from "@/lib/catalog"
import { blocksLeftClick, englishLabel, formatAction, formatGroup, formatTrigger, modifiers, repeatLabels } from "@/lib/labels"
import { api } from "@/lib/tauri"
import { useCapture } from "@/lib/useCapture"
import { useWorkspace } from "@/store/useWorkspace"
import type { BindingGroup, BindingRule, CaptureMode, CatalogCategory, CatalogEntry, InputTrigger, MacroRepeatMode, OutputAction } from "@/types/anybind"

const x1: InputTrigger = { type: "mouseButton", button: "x1" }
const x2: InputTrigger = { type: "mouseButton", button: "x2" }

const categoryLabel = (name: string) => ({
  CommonShortcuts: "Common Shortcuts",
  Editing: "Editing & Clipboard",
  BrowserTabs: "Browser & Tabs",
  WindowOs: "Window & OS",
  MouseActions: "Mouse Actions",
  KeyboardRemap: "Keyboard Remap",
  NumSymbol: "Numbers & Symbols",
})[name] ?? name
const outputLabel = (entry: CatalogEntry) =>
  entry.action?.type === "keyboardKey" || entry.action?.type === "shortcutKeys" ? entry.label : englishLabel(entry.label)

const categoryStyle: Record<string, { icon: typeof Mouse; color: string }> = {
  CommonShortcuts: { icon: Sparkles, color: "text-amber-500 dark:text-amber-400" },
  MouseActions: { icon: Mouse, color: "text-indigo-500 dark:text-indigo-400" },
  KeyboardRemap: { icon: Keyboard, color: "text-emerald-500 dark:text-emerald-400" },
  Multimedia: { icon: Music, color: "text-pink-500 dark:text-pink-400" },
  Macro: { icon: Play, color: "text-violet-500 dark:text-violet-400" },
  Shortcut: { icon: Zap, color: "text-sky-500 dark:text-sky-400" },
  Disable: { icon: Ban, color: "text-rose-500 dark:text-rose-400" },
}

const groupMeta: Record<BindingGroup, { icon: typeof Mouse; badgeClass: string }> = {
  mouse: { icon: Mouse, badgeClass: "border-indigo-500/30 bg-indigo-500/10 text-indigo-600 dark:text-indigo-400" },
  keyboard: { icon: Keyboard, badgeClass: "border-emerald-500/30 bg-emerald-500/10 text-emerald-600 dark:text-emerald-400" },
  combo: { icon: Layers, badgeClass: "border-amber-500/30 bg-amber-500/10 text-amber-600 dark:text-amber-400" },
}

function inferGroup(trigger: InputTrigger): BindingGroup {
  if (trigger.type === "combo") return "combo"
  if (trigger.type === "key") return "keyboard"
  return "mouse"
}

function matchesOutput(entry: CatalogEntry, action: OutputAction) {
  if (!entry.action || entry.action.type !== action.type) return false
  if (action.type === "macro" || action.type === "launchApp") return true
  if (entry.action.type === "shortcutKeys" && action.type === "shortcutKeys") {
    if (entry.action.key === 0) return action.key === 0
    return entry.action.key === action.key &&
      entry.action.modifiers.length === action.modifiers.length &&
      entry.action.modifiers.every(mod => action.modifiers.includes(mod))
  }
  return formatAction(entry.action) === formatAction(action)
}

function CategorizedInputPicker({
  value,
  holdOnly,
  onSelect,
}: {
  value: InputTrigger
  holdOnly: boolean
  onSelect: (trigger: InputTrigger) => void
}) {
  const { catalog, t } = useWorkspace()
  const [open, setOpen] = useState(false)
  const [query, setQuery] = useState("")
  const [tab, setTab] = useState<"mouse" | "keyboard">(() => (value.type === "key" ? "keyboard" : "mouse"))

  const mouseCategories = useMemo(() => {
    const raw = catalog?.inputs.find(c => c.name === "Mouse")
    if (!raw) return []
    const entries = raw.entries.filter(e => e.trigger && (!holdOnly || e.trigger.type !== "mouseScroll"))
    const buttons = entries.filter(e => e.trigger?.type === "mouseButton")
    const scrolls = entries.filter(e => e.trigger?.type === "mouseScroll")
    return [
      { name: "Buttons", entries: buttons },
      ...(scrolls.length ? [{ name: "Scroll", entries: scrolls }] : []),
    ]
  }, [catalog, holdOnly])

  const keyboardCategories = useMemo(() => {
    return catalog?.inputs.find(c => c.name === "Keyboard")?.subcategories ?? []
  }, [catalog])

  const q = query.trim().toLowerCase()
  const activeGroups = (tab === "mouse" ? mouseCategories : keyboardCategories)
    .map(group => ({
      name: group.name,
      entries: group.entries.filter(e => {
        if (!e.trigger) return false
        const lbl = formatTrigger(e.trigger).toLowerCase()
        return !q || lbl.includes(q) || e.label.toLowerCase().includes(q)
      }),
    }))
    .filter(g => g.entries.length > 0)

  return (
    <Popover open={open} onOpenChange={next => { setOpen(next); if (next) setTab(value.type === "key" ? "keyboard" : "mouse") }}>
      <PopoverTrigger render={<Button variant="outline" size="sm" className="w-full justify-between font-normal" />}>
        <span className="flex items-center gap-1.5 truncate">
          {value.type === "key" ? <Keyboard className="size-3.5 text-emerald-500" /> : <Mouse className="size-3.5 text-indigo-500" />}
          <span className="truncate">{formatTrigger(value)}</span>
        </span>
        <ChevronDown className="size-3.5 shrink-0 text-muted-foreground" />
      </PopoverTrigger>
      <PopoverContent align="start" className="w-80 p-2">
        <div className="mb-2 grid grid-cols-2 gap-1 rounded-md bg-muted p-1">
          <Button type="button" size="xs" variant={tab === "mouse" ? "secondary" : "ghost"} className="gap-1.5" onClick={() => setTab("mouse")}>
            <Mouse className="size-3.5 text-indigo-500" />Mouse
          </Button>
          <Button type="button" size="xs" variant={tab === "keyboard" ? "secondary" : "ghost"} className="gap-1.5" onClick={() => setTab("keyboard")}>
            <Keyboard className="size-3.5 text-emerald-500" />Keyboard
          </Button>
        </div>
        <div className="relative mb-2">
          <Search className="pointer-events-none absolute top-2 left-2 size-3.5 text-muted-foreground" />
          <Input value={query} onChange={e => setQuery(e.target.value)} placeholder={t("searchInput")} className="h-7 pl-7 text-xs" />
        </div>
        <ScrollArea className="h-56 pr-1">
          <div className="grid gap-2">
            {activeGroups.map(group => (
              <div key={group.name} className="grid gap-1">
                <p className="px-1.5 text-[11px] font-semibold uppercase tracking-wide text-muted-foreground">{categoryLabel(group.name)}</p>
                <div className="grid grid-cols-2 gap-1">
                  {group.entries.map((entry, idx) => {
                    const trig = entry.trigger!
                    const active = sameTrigger(trig, value)
                    return (
                      <Button key={`${group.name}-${idx}`} type="button" size="xs" variant={active ? "secondary" : "ghost"}
                        className="justify-start truncate font-normal"
                        onClick={() => { onSelect(trig); setOpen(false) }}>
                        <span className="truncate">{formatTrigger(trig)}</span>
                      </Button>
                    )
                  })}
                </div>
              </div>
            ))}
            {!activeGroups.length && <p className="py-4 text-center text-xs text-muted-foreground">{t("noOutputs")}</p>}
          </div>
        </ScrollArea>
      </PopoverContent>
    </Popover>
  )
}

export function BindingEditorDialog({ rule, onClose, onSave }: {
  rule?: BindingRule; onClose: () => void; onSave: (rule: BindingRule) => Promise<void>
}) {
  const { catalog, config, busy, t, report } = useWorkspace()
  const [name, setName] = useState(rule?.name ?? "")
  const [trigger, setTrigger] = useState<InputTrigger>(rule?.trigger ?? x1)
  const [action, setAction] = useState<OutputAction | null>(rule?.action ?? null)
  const [options, setOptions] = useState(rule?.chordOptions ?? { dragThresholdPx: 6, holdTimeoutMs: 250 })
  const [search, setSearch] = useState("")
  const output = catalog?.outputs ?? []
  const [category, setCategory] = useState(() => {
    if (rule) {
      const matched = output.find(item => catalogEntries([item]).some(entry => matchesOutput(entry, rule.action)))
      if (matched) return matched.name
      if (rule.action.type === "shortcutKeys") return "Shortcut"
    }
    return output[0]?.name ?? ""
  })
  const [capture, setCapture] = useState<{ mode: CaptureMode; target: number | "shortcut" }>()
  const [capturedTarget, setCapturedTarget] = useState<number | "shortcut" | null>(null)
  const flashTimerRef = useRef<number | undefined>(undefined)
  const inputs = useMemo(() => catalogEntries(catalog?.inputs ?? []).filter(entry => entry.trigger && entry.trigger.type !== "combo" && entry.trigger.type !== "rawHid"), [catalog])
  const combo = trigger.type === "combo" ? trigger : null
  const holds = combo ? [combo.hold, ...(combo.extraHolds ?? [])] : []
  const group = inferGroup(trigger)
  const meta = groupMeta[group]
  const GroupIcon = meta.icon

  function setInput(target: number, value: InputTrigger) {
    if (!combo) { setTrigger(value); return }
    if (target === -1) { setTrigger({ ...combo, press: value }); return }
    const next = holds.map((item, index) => index === target ? value : item)
    setTrigger({ ...combo, hold: next[0], extraHolds: next.slice(1) })
  }

  useEffect(() => () => {
    if (flashTimerRef.current !== undefined) window.clearTimeout(flashTimerRef.current)
  }, [])

  function flashCaptured(target: number | "shortcut", label: string) {
    setCapturedTarget(target)
    if (flashTimerRef.current !== undefined) window.clearTimeout(flashTimerRef.current)
    flashTimerRef.current = window.setTimeout(() => setCapturedTarget(null), 1200)
    toast.success(`${t("captured")}: ${label}`)
  }

  useCapture(capture?.mode ?? null, ({ trigger: captured }) => {
    if (!capture || captured.type === "combo") return
    const next = normalizeCapturedKey(captured, inputs)
    if (capture.target === "shortcut") {
      if (action?.type !== "shortcutKeys" || next.type !== "key") return
      setAction({ ...action, key: next.vk, label: next.label })
      flashCaptured("shortcut", next.label)
    } else {
      if (combo && capture.target >= 0 && next.type === "mouseScroll") return
      setInput(capture.target, next)
      flashCaptured(capture.target, formatTrigger(next))
    }
    setCapture(undefined)
  }, () => setCapture(undefined), report)

  const forbidden = action !== null && blocksLeftClick(trigger, action)
  const comboInvalid = !!combo && (holds.some((item, index) => item.type === "mouseScroll" ||
    sameTrigger(item, combo.press) || holds.slice(0, index).some(previous => sameTrigger(previous, item))) ||
    !Number.isInteger(options.dragThresholdPx) || options.dragThresholdPx < 0 || options.dragThresholdPx > 2147483647 ||
    !Number.isSafeInteger(options.holdTimeoutMs) || options.holdTimeoutMs < 0)
  const actionInvalid = !action ||
    (action.type === "macro" && !config?.macros.some(item => item.id === action.macroId)) ||
    (action.type === "shortcutKeys" && !action.key) ||
    (action.type === "launchApp" && !action.path.trim())
  const searchTerm = search.toLowerCase().trim()
  const selectedCategory = output.find(item => item.name === category || item.subcategories.some(sub => sub.name === category))
  const selectedNode = selectedCategory?.subcategories.find(sub => sub.name === category) ?? selectedCategory
  const choices = catalogEntries(searchTerm ? output : selectedNode ? [selectedNode] : []).filter(entry =>
    !searchTerm || outputLabel(entry).toLowerCase().includes(searchTerm) || entry.label.toLowerCase().includes(searchTerm))

  function addHoldStep() {
    setCapture(undefined)
    if (!combo) {
      const holdCandidate = trigger.type !== "mouseScroll" ? trigger : x1
      const pressCandidate = inputs.map(i => i.trigger).find(t => t && !sameTrigger(t, holdCandidate)) ?? x2
      setTrigger({ type: "combo", hold: holdCandidate, extraHolds: [], press: pressCandidate })
    } else {
      const next = inputs.map(item => item.trigger).find(item => item && item.type !== "mouseScroll" && ![...holds, combo.press].some(used => sameTrigger(used, item)))
      if (next) setTrigger({ ...combo, extraHolds: [...holds.slice(1), next] })
    }
  }

  function removeHoldStep(index: number) {
    if (!combo) return
    setCapture(undefined)
    if (holds.length <= 1) {
      setTrigger(combo.press)
    } else {
      const remaining = holds.filter((_, i) => i !== index)
      setTrigger({ ...combo, hold: remaining[0], extraHolds: remaining.slice(1) })
    }
  }

  function inputRow(value: InputTrigger, target: number, hold = false) {
    const justCaptured = capturedTarget === target
    return <div className="grid gap-2">
      <div className="flex items-center gap-1.5">
        <div className="min-w-0 flex-1"><CategorizedInputPicker value={value} holdOnly={hold} onSelect={next => setInput(target, next)} /></div>
        {justCaptured && <Badge className="shrink-0 gap-1 border-emerald-500/40 bg-emerald-500/15 text-emerald-600 dark:text-emerald-400"><CheckCircle2 className="size-3" />{t("captured")}</Badge>}
      </div>
      <div className="flex flex-wrap gap-1.5">
        <Button size="sm" variant="outline" onClick={() => setCapture({ mode: "all", target })} disabled={!!capture}><Radio className="text-indigo-500" />{t("listen")}</Button>
        <Button size="sm" variant="outline" onClick={() => setCapture({ mode: "rawHid", target })} disabled={!!capture}>{t("learnHid")}</Button>
      </div>
    </div>
  }

  function treeNode(item: CatalogCategory, topName?: string) {
    const style = categoryStyle[topName ?? item.name]
    const Icon = style?.icon
    if (!item.subcategories.length) {
      return <Button key={item.name} variant="ghost" size="sm" aria-pressed={item.name === category && !searchTerm}
        className="w-full justify-start gap-1.5 whitespace-normal aria-pressed:bg-accent" onClick={() => { setCategory(item.name); setSearch("") }}>
        {Icon && <Icon className={`size-3.5 shrink-0 ${style.color}`} />}
        <span className="truncate">{categoryLabel(item.name)}</span>
      </Button>
    }
    return <Collapsible key={item.name} defaultOpen={selectedCategory?.name === item.name}>
      <CollapsibleTrigger render={<Button variant="ghost" size="sm" className="group w-full justify-start gap-1.5 whitespace-normal" />}
        onClick={() => { setCategory(item.name); setSearch("") }}>
        <ChevronDown className="size-3.5 shrink-0 transition-transform group-data-closed:-rotate-90" />
        {Icon && <Icon className={`size-3.5 shrink-0 ${style.color}`} />}
        <span className="truncate">{categoryLabel(item.name)}</span>
      </CollapsibleTrigger>
      <CollapsibleContent className="ml-2 border-l pl-1">{item.subcategories.map(sub => treeNode(sub, item.name))}</CollapsibleContent>
    </Collapsible>
  }

  return <Dialog open onOpenChange={next => { if (!next && !busy) { if (capture) setCapture(undefined); else onClose() } }}>
    <DialogContent showCloseButton={false} className="h-[640px] max-h-[calc(100dvh-2rem)] grid-rows-[auto_minmax(0,1fr)_auto] sm:max-w-[960px]">
      {capture && (
        <div className="absolute inset-0 z-50 flex items-center justify-center rounded-xl bg-background/85 p-6">
          <div className="flex max-w-sm flex-col items-center gap-3 rounded-xl border bg-card p-6 text-center shadow-lg">
            <div className="rounded-full bg-indigo-500/15 p-3 text-indigo-500 animate-pulse">
              <Radio className="size-6" />
            </div>
            <p className="text-base font-semibold" aria-live="polite">{t("listening")}</p>
            <p className="text-xs leading-relaxed text-muted-foreground">{t("listeningHint")}</p>
            <Button type="button" variant="outline" size="sm" onClick={() => setCapture(undefined)}>{t("cancel")}</Button>
          </div>
        </div>
      )}
      <DialogHeader className="flex-row items-center justify-between gap-2">
        <DialogTitle>{t(rule ? "editBinding" : "addBinding")}</DialogTitle>
        <Badge variant="outline" className={`gap-1.5 ${meta.badgeClass}`}><GroupIcon className="size-3.5" />{formatGroup(group)}</Badge>
      </DialogHeader>
      <div className="flex min-h-0 flex-col gap-3 overflow-hidden p-1">
        <div className="flex flex-wrap items-end gap-3 border-b pb-3">
          <div className="grid min-w-48 flex-1 gap-1.5"><Label htmlFor="binding-name">{t("name")}</Label><Input id="binding-name" value={name} onChange={event => setName(event.target.value)} /></div>
          <Button type="button" variant="outline" size="sm" onClick={addHoldStep}><Plus className="text-amber-500" />{t("addHold")}</Button>
        </div>
        <div className="grid min-h-0 flex-1 gap-5 sm:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
          <section className="flex min-h-0 min-w-0 flex-col gap-2">
            <h3 className="shrink-0 font-semibold">{t("input")}</h3>
            <ScrollArea className="min-h-0 flex-1 pr-2">
              <div className="space-y-2.5 pb-1">
                {combo ? <>
                  {holds.map((hold, index) => <div key={index} className={`grid gap-2 rounded-lg border p-2.5 transition-all ${capturedTarget === index ? "border-emerald-500 bg-emerald-500/10 ring-2 ring-emerald-500/40" : "border-amber-500/25 bg-amber-500/5"}`}>
                    <div className="flex items-center justify-between">
                      <span className="font-mono text-xs font-semibold text-amber-600 dark:text-amber-400">HOLD {holds.length > 1 ? index + 1 : ""}</span>
                      <Button variant="ghost" size="icon-xs" aria-label={t("removeHold")} onClick={() => removeHoldStep(index)}><Trash2 className="text-destructive" /></Button>
                    </div>{inputRow(hold, index, true)}
                  </div>)}
                  <div className={`grid gap-2 rounded-lg border p-2.5 transition-all ${capturedTarget === -1 ? "border-emerald-500 bg-emerald-500/10 ring-2 ring-emerald-500/40" : "border-indigo-500/25 bg-indigo-500/5"}`}>
                    <span className="font-mono text-xs font-semibold text-indigo-600 dark:text-indigo-400">PRESS</span>
                    {inputRow(combo.press, -1)}
                  </div>
                  <div className="grid grid-cols-2 gap-2">
                    <Label className="grid gap-1.5 text-xs">{t("dragThreshold")}<Input type="number" min={0} value={options.dragThresholdPx} onChange={event => setOptions({ ...options, dragThresholdPx: event.target.valueAsNumber || 0 })} /></Label>
                    <Label className="grid gap-1.5 text-xs">{t("holdTimeout")}<Input type="number" min={0} value={options.holdTimeoutMs} onChange={event => setOptions({ ...options, holdTimeoutMs: event.target.valueAsNumber || 0 })} /></Label>
                  </div>
                </> : <div className={`grid gap-2 rounded-lg border p-3 transition-all ${capturedTarget === -1 ? "border-emerald-500 bg-emerald-500/10 ring-2 ring-emerald-500/40" : ""}`}>
                  <span className="font-mono text-xs font-semibold text-muted-foreground">{t("trigger").toUpperCase()}</span>
                  {inputRow(trigger, -1)}
                </div>}
              </div>
            </ScrollArea>
          </section>
          <section className="flex min-h-0 min-w-0 flex-col gap-2.5">
            <h3 className="shrink-0 font-semibold">{t("output")}</h3>
            <div className="relative shrink-0">
              <Search className="pointer-events-none absolute top-2 left-2.5 size-4 text-muted-foreground" />
              <Input aria-label={t("searchOutput")} placeholder={t("searchOutput")} className="pl-8" value={search} onChange={event => setSearch(event.target.value)} />
            </div>
            <div className="grid min-h-0 flex-1 grid-cols-[minmax(9rem,2fr)_minmax(0,3fr)] overflow-hidden rounded-lg border">
              <ScrollArea className="h-full border-r bg-muted/40 p-1">{output.map(item => treeNode(item))}</ScrollArea>
              <ScrollArea className="h-full p-1">
                {choices.map((entry, index) => <Button key={index} size="sm" variant="ghost"
                  aria-pressed={!!action && matchesOutput(entry, action)} className="w-full justify-start aria-pressed:bg-accent"
                  onClick={() => { if (entry.action) { setCapture(undefined); setAction(entry.action) } }}>
                  <span className="truncate">{outputLabel(entry)}</span>
                </Button>)}
                {!choices.length && <p className="p-2 text-xs text-muted-foreground">{t(searchTerm ? "noOutputs" : "chooseCategory")}</p>}
              </ScrollArea>
            </div>
            {action && <Badge variant="secondary" className="max-w-full shrink-0"><span className="truncate">{formatAction(action)}</span></Badge>}
            {action?.type === "macro" && <div className="grid shrink-0 grid-cols-2 gap-2">
              <Choice label={t("macroSelect")} className="w-full" value={action.macroId || null}
                options={(config?.macros ?? []).map(item => ({ value: item.id, label: item.name }))} onChange={macroId => setAction({ ...action, macroId })} />
              <Choice label={t("repeatMode")} className="w-full" value={action.mode}
                options={(Object.keys(repeatLabels) as MacroRepeatMode[]).map(value => ({ value, label: repeatLabels[value] }))} onChange={mode => setAction({ ...action, mode })} />
            </div>}
            {action?.type === "shortcutKeys" && <div className={`flex shrink-0 flex-wrap items-center gap-3 rounded-lg p-1.5 transition-all ${capturedTarget === "shortcut" ? "bg-emerald-500/10 ring-2 ring-emerald-500/40" : ""}`}>
              <Button variant="outline" size="sm" disabled={!!capture} onClick={() => setCapture({ mode: "keyboard", target: "shortcut" })}><Radio className="text-sky-500" />{t("captureKey")}</Button>
              {modifiers.map(([vk, label]) => <Label key={vk} className="cursor-pointer"><Checkbox checked={action.modifiers.includes(vk)} onCheckedChange={checked => setAction({
                ...action, modifiers: checked ? [...action.modifiers, vk] : action.modifiers.filter(item => item !== vk),
              })} />{label}</Label>)}
            </div>}
            {action?.type === "launchApp" && <div className="grid shrink-0 gap-2">
              <Label htmlFor="launch-path">{t("executable")}</Label>
              <div className="flex gap-2"><Input id="launch-path" value={action.path} onChange={event => setAction({ ...action, path: event.target.value })} />
                <Button variant="outline" onClick={() => void api.pickExe().then(path => { if (path) setAction({ ...action, path }) }).catch(report)}><FolderOpen />{t("browse")}</Button>
              </div>
              <Label htmlFor="launch-args">{t("args")}</Label><Input id="launch-args" value={action.args} onChange={event => setAction({ ...action, args: event.target.value })} />
              {!config?.allowAppLaunch && <Alert><TriangleAlert /><AlertDescription>{t("launchWarning")}</AlertDescription></Alert>}
            </div>}
          </section>
        </div>
        {forbidden && <Alert variant="destructive" className="shrink-0"><TriangleAlert /><AlertDescription>{t("leftGuard")}</AlertDescription></Alert>}
      </div>
      <DialogFooter>
        <Button variant="outline" onClick={onClose} disabled={busy}>{t("cancel")}</Button>
        <Button disabled={busy || !!capture || !name.trim() || forbidden || actionInvalid || comboInvalid} onClick={() => {
          if (action) void onSave({ id: rule?.id ?? crypto.randomUUID(), name: name.trim(), enabled: rule?.enabled ?? true, group, trigger, action, chordOptions: combo ? options : null })
        }}>{t("save")}</Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
}
