import { useEffect, useMemo, useRef, useState } from "react"
import { ArrowDown, ArrowUp, Circle, Plus, Trash2 } from "lucide-react"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Switch } from "@/components/ui/switch"
import { Choice, ConfirmDelete, ViewHeading } from "@/components/WorkspaceControls"
import { catalogEntries, normalizeCapturedKey, sameTrigger } from "@/lib/catalog"
import { formatTrigger, mouseLabels } from "@/lib/labels"
import { useCapture } from "@/lib/useCapture"
import { useWorkspace } from "@/store/useWorkspace"
import type { CaptureEvent, MacroSequence, MacroStep, MouseButtonId } from "@/types/anybind"

const stepLabels = { keyDown: "KeyDown", keyUp: "KeyUp", mouseDown: "MouseDown", mouseUp: "MouseUp", delayMs: "DelayMs" }
const stepTypes = Object.keys(stepLabels) as MacroStep["type"][]
function newStep(type: MacroStep["type"]): MacroStep {
  if (type === "delayMs") return { type, ms: 100 }
  if (type === "keyDown" || type === "keyUp") return { type, vk: 65, scan: 0, extended: false, label: "A" }
  return { type, button: "left" }
}

export function MacrosView() {
  const { config, catalog, t, save, busy, report } = useWorkspace()
  const [draft, setDraft] = useState<MacroSequence>()
  const [deleting, setDeleting] = useState(false)
  const [record, setRecord] = useState(false)
  const lastPress = useRef(0)
  const pending = useRef<CaptureEvent[]>([])
  const flushTimer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined)
  const stopPointer = useRef(0)
  const inputs = useMemo(() => catalogEntries(catalog?.inputs ?? []), [catalog])
  const keys = useMemo(() => catalogEntries(catalog?.inputs ?? []).flatMap(entry => entry.trigger?.type === "key" ? [entry.trigger] : []), [catalog])
  const macros = config?.macros ?? []
  const current = draft ?? macros[0]
  const original = macros.find(item => item.id === current?.id)
  const dirty = !!current && JSON.stringify(current) !== JSON.stringify(original)

  useEffect(() => () => clearTimeout(flushTimer.current), [])

  function flushRecording() {
    clearTimeout(flushTimer.current)
    flushTimer.current = undefined
    const events = pending.current
    pending.current = []
    const steps: MacroStep[] = []
    for (const event of events) {
      const trigger = normalizeCapturedKey(event.trigger, inputs)
      if (trigger.type !== "key" && trigger.type !== "mouseButton") continue
      if (trigger.type === "mouseButton" && trigger.button === "left" && Math.abs(event.timestampMs - stopPointer.current) < 100) continue
      const delay = lastPress.current ? Math.max(0, event.timestampMs - lastPress.current) : 0
      lastPress.current = Math.max(lastPress.current, event.timestampMs)
      if (delay) steps.push({ type: "delayMs", ms: delay })
      if (trigger.type === "key") steps.push({ ...trigger, type: "keyDown" }, { ...trigger, type: "keyUp" })
      else steps.push({ type: "mouseDown", button: trigger.button }, { type: "mouseUp", button: trigger.button })
    }
    if (steps.length) setDraft(previous => {
      const item = previous ?? current
      return item ? { ...item, steps: [...item.steps, ...steps] } : item
    })
  }

  function stopRecording() {
    flushRecording()
    setRecord(false)
  }

  useCapture(record ? "all" : null, event => {
    pending.current.push(event)
    flushTimer.current ??= setTimeout(flushRecording, 120)
  }, stopRecording, report)

  function updateSteps(edit: (steps: MacroStep[]) => void) {
    if (!current) return
    const steps = [...current.steps]
    edit(steps)
    setDraft({ ...current, steps })
  }

  async function persist() {
    if (!current || !current.name.trim()) return
    const next = { ...current, name: current.name.trim() }
    await save(cfg => {
      const idx = cfg.macros.findIndex(item => item.id === next.id)
      if (idx < 0) cfg.macros.push(next)
      else cfg.macros[idx] = next
    }, t("saved")).then(ok => { if (ok) setDraft(next) })
  }

  return <>
    <ViewHeading title={t("macros")} description={t("macrosIntro")} actions={<Button size="lg" disabled={dirty || record}
      onClick={() => setDraft({ id: crypto.randomUUID(), name: "", steps: [] })}><Plus />{t("newMacro")}</Button>} />
    <div className="grid items-start gap-4 md:grid-cols-[minmax(10rem,1fr)_minmax(0,3fr)]">
      <Card className="gap-1 p-2 shadow-none">
        {macros.length === 0 && <p className="p-2 text-sm text-muted-foreground">{t("noMacros")}</p>}
        {macros.map(item => <Button key={item.id} variant="ghost" disabled={(dirty || record) && item.id !== current?.id}
          aria-pressed={item.id === current?.id} className="w-full justify-between aria-pressed:bg-accent" onClick={() => { if (item.id !== current?.id) setDraft(item) }}>
          <span className="truncate">{item.name}</span><Badge variant="secondary">{item.steps.length}</Badge>
        </Button>)}
      </Card>
      {current && <Card className="gap-4 p-4 shadow-none">
        <div className="flex flex-wrap items-end gap-2">
          <Label className="grid flex-1 gap-1.5">{t("macroName")}<Input value={current.name} disabled={record} onChange={event => setDraft({ ...current, name: event.target.value })} /></Label>
          <Button onClick={() => void persist()} disabled={!dirty || !current.name.trim() || busy || record}>{t("save")}</Button>
          {dirty && <Button variant="outline" disabled={record || busy} onClick={() => setDraft(original)}>{t("cancel")}</Button>}
          {original && <Button variant="ghost" className="text-destructive" size="icon" aria-label={t("delete")} disabled={record} onClick={() => setDeleting(true)}><Trash2 /></Button>}
        </div>
        <div className="flex flex-wrap items-center justify-between gap-2 rounded-lg bg-muted/60 p-2.5">
          <Label className="cursor-pointer" onPointerDown={() => { if (record) stopPointer.current = Date.now() }}><Circle className={`size-3 ${record ? "fill-destructive text-destructive" : "text-muted-foreground"}`} />
            {t(record ? "stopRecord" : "record")}
            <Switch checked={record} className="cursor-pointer" onCheckedChange={next => {
              if (next) { lastPress.current = 0; stopPointer.current = 0; setRecord(true) } else { stopRecording() }
            }} />
          </Label>
          <DropdownMenu>
            <DropdownMenuTrigger render={<Button variant="outline" size="sm" disabled={record} />}><Plus />{t("addStep")}</DropdownMenuTrigger>
            <DropdownMenuContent align="end" className="min-w-32">
              {stepTypes.map(type => <DropdownMenuItem key={type} onClick={() => updateSteps(steps => steps.push(newStep(type)))}>{stepLabels[type]}</DropdownMenuItem>)}
            </DropdownMenuContent>
          </DropdownMenu>
        </div>
        <p className="text-xs text-muted-foreground">{t(record ? "listening" : "recordHint")}</p>
        <ol className="grid gap-2">
          {!current.steps.length && <li className="rounded-lg border border-dashed p-5 text-center text-sm text-muted-foreground">{t("noSteps")}</li>}
          {current.steps.map((step, index) => <li key={index} className="flex flex-wrap items-center gap-2 rounded-lg border p-2">
            <Badge variant="secondary" className="font-mono">{stepLabels[step.type]}</Badge>
            <div className="min-w-24 flex-1">
              {step.type === "delayMs" ? <div className="flex items-center gap-2"><Input type="number" aria-label="DelayMs" min={0} step={1} className="w-24" value={step.ms} disabled={record}
                onChange={event => { const ms = Math.max(0, Math.min(Number.MAX_SAFE_INTEGER, Math.trunc(event.target.valueAsNumber || 0))); updateSteps(steps => { steps[index] = { type: "delayMs", ms } }) }} /><span className="text-xs text-muted-foreground">ms</span></div>
              : "vk" in step ? <Choice label={step.label || "Key"} value={String(keys.findIndex(key => sameTrigger(key, { ...step, type: "key" })))} disabled={record}
                options={keys.map((key, i) => ({ value: String(i), label: formatTrigger(key) }))} onChange={value => {
                  const next = keys[Number(value)]
                  if (next) updateSteps(steps => { steps[index] = { ...next, type: step.type } })
                }} />
              : <Choice<MouseButtonId> label={stepLabels[step.type]} value={step.button} disabled={record}
                options={(Object.keys(mouseLabels) as MouseButtonId[]).map(value => ({ value, label: mouseLabels[value] }))}
                onChange={button => updateSteps(steps => { steps[index] = { ...step, button } })} />}
            </div>
            <div className="flex gap-1">
              <Button size="icon-xs" variant="ghost" aria-label={t("moveUp")} disabled={record || index === 0}
                onClick={() => updateSteps(steps => { [steps[index - 1], steps[index]] = [steps[index], steps[index - 1]] })}><ArrowUp /></Button>
              <Button size="icon-xs" variant="ghost" aria-label={t("moveDown")} disabled={record || index + 1 === current.steps.length}
                onClick={() => updateSteps(steps => { [steps[index], steps[index + 1]] = [steps[index + 1], steps[index]] })}><ArrowDown /></Button>
              <Button size="icon-xs" variant="ghost" aria-label={t("delete")} disabled={record} onClick={() => updateSteps(steps => steps.splice(index, 1))}><Trash2 /></Button>
            </div>
          </li>)}
        </ol>
      </Card>}
    </div>
    <ConfirmDelete open={deleting} title={t("deleteMacro")} description={t("deleteMacroNote")} onClose={() => setDeleting(false)} onConfirm={() => void save(cfg => {
      cfg.macros = cfg.macros.filter(item => item.id !== current?.id)
      for (const profile of cfg.profiles) {
        for (const rule of profile.bindings) {
          if (rule.action.type === "macro" && rule.action.macroId === current?.id) rule.enabled = false
        }
      }
    }).then(ok => { if (ok) { setDraft(undefined); setDeleting(false) } })} />
  </>
}
