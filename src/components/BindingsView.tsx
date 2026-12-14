import { useState } from "react"
import { ArrowRight, Ban, Keyboard, Layers, ListFilter, Mouse, Music, Pencil, Play, Plus, Search, Trash2, Zap } from "lucide-react"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import { Switch } from "@/components/ui/switch"
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group"
import { BindingEditorDialog } from "@/components/BindingEditorDialog"
import { ConfirmDelete, ViewHeading } from "@/components/WorkspaceControls"
import { blocksLeftClick, formatAction, formatGroup, formatTrigger, groups } from "@/lib/labels"
import { useWorkspace } from "@/store/useWorkspace"
import type { BindingGroup, BindingRule, OutputAction } from "@/types/anybind"

const groupMeta: Record<BindingGroup, { icon: typeof Mouse; badgeClass: string }> = {
  mouse: { icon: Mouse, badgeClass: "border-indigo-500/30 bg-indigo-500/10 text-indigo-600 dark:text-indigo-400" },
  keyboard: { icon: Keyboard, badgeClass: "border-emerald-500/30 bg-emerald-500/10 text-emerald-600 dark:text-emerald-400" },
  combo: { icon: Layers, badgeClass: "border-amber-500/30 bg-amber-500/10 text-amber-600 dark:text-amber-400" },
}

function outputBadge(action: OutputAction) {
  switch (action.type) {
    case "mouseAction": return { icon: Mouse, cls: "border-indigo-500/30 bg-indigo-500/10 text-indigo-600 dark:text-indigo-400" }
    case "keyboardKey":
    case "systemAction": return { icon: Keyboard, cls: "border-emerald-500/30 bg-emerald-500/10 text-emerald-600 dark:text-emerald-400" }
    case "multimedia": return { icon: Music, cls: "border-pink-500/30 bg-pink-500/10 text-pink-600 dark:text-pink-400" }
    case "macro": return { icon: Play, cls: "border-violet-500/30 bg-violet-500/10 text-violet-600 dark:text-violet-400" }
    case "shortcutKeys":
    case "launchApp": return { icon: Zap, cls: "border-sky-500/30 bg-sky-500/10 text-sky-600 dark:text-sky-400" }
    case "disable": return { icon: Ban, cls: "border-rose-500/30 bg-rose-500/10 text-rose-600 dark:text-rose-400" }
    default: return { icon: Zap, cls: "" }
  }
}

export function BindingsView() {
  const { config, t, busy, save } = useWorkspace()
  const [search, setSearch] = useState("")
  const [filter, setFilter] = useState<BindingGroup | "all">("all")
  const [editing, setEditing] = useState<{ open: boolean; rule?: BindingRule }>({ open: false })
  const [deleting, setDeleting] = useState<BindingRule>()
  const profile = config?.profiles.find(item => item.id === config.activeProfileId)
  if (!profile) return null
  const profileId = profile.id
  const query = search.trim().toLocaleLowerCase()
  const shown = profile.bindings.filter(rule => (filter === "all" || rule.group === filter)
    && [rule.name, formatTrigger(rule.trigger), formatAction(rule.action)].some(label => label.toLocaleLowerCase().includes(query)))

  async function commit(rule: BindingRule) {
    const ok = await save(draft => {
      const current = draft.profiles.find(item => item.id === profileId)
      if (!current) return
      const index = current.bindings.findIndex(item => item.id === rule.id)
      if (index === -1) current.bindings.push(rule)
      else current.bindings[index] = rule
    }, t("saved"))
    if (ok) setEditing({ open: false })
  }

  return <>
    <ViewHeading title={t("bindings")} description={t("bindingIntro")} actions={
      <Button size="lg" disabled={busy} onClick={() => setEditing({ open: true })}><Plus />{t("addBinding")}</Button>
    } />
    <div className="mb-4 flex flex-wrap items-center justify-between gap-3">
      <div className="relative w-full max-w-64">
        <Search className="pointer-events-none absolute top-2 left-2.5 size-4 text-muted-foreground" />
        <Input aria-label={t("searchBindings")} placeholder={t("searchBindings")} className="pl-8" value={search} onChange={event => setSearch(event.target.value)} />
      </div>
      <ToggleGroup value={[filter]} onValueChange={values => { if (values[0]) setFilter(values[0] as typeof filter) }} aria-label={t("bindings")} className="bg-muted p-1" size="sm">
        {(["all", ...groups] as const).map(group => {
          const Icon = group === "all" ? null : groupMeta[group].icon
          return <ToggleGroupItem className="cursor-pointer gap-1.5 data-pressed:bg-card data-pressed:shadow-xs" key={group} value={group}>
            {Icon && <Icon className="size-3.5" />}
            {group === "all" ? t("all") : group === "combo" ? "Combo" : formatGroup(group)}
          </ToggleGroupItem>
        })}
      </ToggleGroup>
    </div>
    <div className="grid gap-2.5">
      {shown.map(rule => {
        const meta = groupMeta[rule.group]
        const GroupIcon = meta.icon
        const out = outputBadge(rule.action)
        const OutIcon = out.icon
        return <Card key={rule.id} className="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-3 px-4 py-3 shadow-none">
          <div className="min-w-0">
            <div className="mb-2 flex items-center gap-2">
              <h2 className="truncate text-sm font-semibold">{rule.name}</h2>
              <Badge variant="outline" className={`gap-1 ${meta.badgeClass}`}><GroupIcon className="size-3" />{formatGroup(rule.group)}</Badge>
            </div>
            <div className="flex flex-wrap items-center gap-1.5">
              <Badge variant="secondary" title={formatTrigger(rule.trigger)} className="max-w-full gap-1">
                <GroupIcon className="size-3 shrink-0 text-muted-foreground" />
                <span className="truncate">{formatTrigger(rule.trigger)}</span>
              </Badge>
              <ArrowRight className="size-3.5 text-muted-foreground" />
              <Badge variant="outline" title={formatAction(rule.action)} className={`max-w-full gap-1 ${out.cls}`}>
                <OutIcon className="size-3 shrink-0" />
                <span className="truncate">{formatAction(rule.action)}</span>
              </Badge>
            </div>
          </div>
          <div className="flex items-center gap-2">
            <Switch aria-label={`${t("enableBinding")} · ${rule.name}`} className="cursor-pointer" checked={rule.enabled}
              disabled={busy || (!rule.enabled && blocksLeftClick(rule.trigger, rule.action))} onCheckedChange={enabled => void save(draft => {
                const current = draft.profiles.find(item => item.id === profileId)?.bindings.find(item => item.id === rule.id)
                if (current) current.enabled = enabled
              })} />
            <Button aria-label={`${t("edit")} · ${rule.name}`} title={t("edit")} variant="ghost" size="icon-sm" onClick={() => setEditing({ open: true, rule })}><Pencil /></Button>
            <Button aria-label={`${t("delete")} · ${rule.name}`} title={t("delete")} variant="ghost" size="icon-sm" className="text-destructive" onClick={() => setDeleting(rule)}><Trash2 /></Button>
          </div>
        </Card>
      })}
      {!shown.length && <div className="grid justify-items-center gap-2 rounded-xl border border-dashed bg-card/50 py-16 text-center">
        <ListFilter className="mb-1 size-7 text-muted-foreground" /><p className="text-sm font-semibold">{t("noBindings")}</p>
        <p className="text-sm text-muted-foreground">{t("noBindingsHint")}</p>
      </div>}
    </div>
    {editing.open && <BindingEditorDialog rule={editing.rule} onClose={() => setEditing({ open: false })} onSave={commit} />}
    <ConfirmDelete open={!!deleting} title={t("deleteBinding")} description={deleting?.name} onClose={() => setDeleting(undefined)}
      onConfirm={() => void save(draft => {
        const current = draft.profiles.find(item => item.id === profileId)
        if (current) current.bindings = current.bindings.filter(item => item.id !== deleting?.id)
      }).then(ok => { if (ok) setDeleting(undefined) })} />
  </>
}
