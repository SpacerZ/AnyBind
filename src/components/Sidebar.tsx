import { useState } from "react"
import { AppWindow, ArrowLeftRight, ListTree, MoreHorizontal, Power, Settings2, Shield, Timer } from "lucide-react"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import { Dialog, DialogContent, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog"
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger } from "@/components/ui/dropdown-menu"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Switch } from "@/components/ui/switch"
import { Choice, ConfirmDelete } from "@/components/WorkspaceControls"
import { api } from "@/lib/tauri"
import { useWorkspace } from "@/store/useWorkspace"

const nav = { bindings: ListTree, macros: Timer, perApp: AppWindow, sync: ArrowLeftRight, settings: Settings2 }
const navColors: Record<View, string> = {
  bindings: "text-indigo-500 dark:text-indigo-400",
  macros: "text-violet-500 dark:text-violet-400",
  perApp: "text-emerald-500 dark:text-emerald-400",
  sync: "text-sky-500 dark:text-sky-400",
  settings: "text-amber-500 dark:text-amber-400",
}
export type View = keyof typeof nav
type ProfileOperation = "newProfile" | "rename" | "duplicate"

export function Sidebar({ view, onNavigate }: { view: View; onNavigate: (view: View) => void }) {
  const { config, status, updateState, t, busy, mutate, save, report } = useWorkspace()
  const [operation, setOperation] = useState<ProfileOperation>()
  const [name, setName] = useState("")
  const [deleteOpen, setDeleteOpen] = useState(false)
  if (!config) return null
  const profile = config.profiles.find(item => item.id === config.activeProfileId)
  const profileId = profile?.id

  function open(next: ProfileOperation) {
    setName(next === "newProfile" ? "" : next === "duplicate" ? `${profile?.name ?? ""} · ${t("copy")}` : profile?.name ?? "")
    setOperation(next)
  }
  async function applyProfile() {
    const nextName = name.trim()
    if (!nextName || !operation) return
    const ok = await save(draft => {
      const original = draft.profiles.find(item => item.id === profileId)
      if (operation === "rename") {
        if (original) original.name = nextName
      } else {
        const id = crypto.randomUUID()
        const bindings = operation === "duplicate" && original
          ? original.bindings.map(rule => ({ ...rule, id: crypto.randomUUID() })) : []
        draft.profiles.push({ id, name: nextName, bindings })
        draft.activeProfileId = id
      }
    }, t("saved"))
    if (ok) setOperation(undefined)
  }
  async function deleteProfile() {
    const ok = await save(draft => {
      if (draft.profiles.length < 2) return
      draft.profiles = draft.profiles.filter(item => item.id !== profileId)
      draft.perAppRules = draft.perAppRules.filter(rule => rule.mode.type !== "useProfile" || rule.mode.profileId !== profileId)
      for (const item of draft.profiles) {
        for (const rule of item.bindings) {
          if (rule.action.type === "profileSwitch" && !rule.action.cycleNext && rule.action.profileId === profileId) rule.enabled = false
        }
      }
      if (draft.activeProfileId === profileId) draft.activeProfileId = draft.profiles[0].id
    })
    if (ok) setDeleteOpen(false)
  }

  return <aside className="flex w-54 shrink-0 flex-col gap-5 overflow-y-auto border-r bg-sidebar p-4 text-sidebar-foreground">
    <Card className="flex flex-row items-center justify-between gap-2 rounded-xl px-3 py-3 shadow-none">
      <span className="flex items-center gap-2 text-xs font-semibold"><Power className="size-4 text-primary" />{t("engine")}</span>
      <Switch className="cursor-pointer" aria-label={t("engine")} checked={config.globalEnabled} disabled={busy}
        onCheckedChange={enabled => void mutate(() => api.enable(enabled))} />
    </Card>
    <div className="grid gap-2">
      <p className="px-1 text-xs font-medium text-muted-foreground">{t("activeProfile")}</p>
      <div className="flex gap-1.5">
        <Choice label={t("activeProfile")} value={config.activeProfileId} className="w-full flex-1" disabled={busy}
          options={config.profiles.map(item => ({ value: item.id, label: item.name }))}
          onChange={id => void mutate(() => api.profile(id))} />
        <DropdownMenu>
          <DropdownMenuTrigger render={<Button variant="outline" size="icon" aria-label={t("profileMenu")} />}><MoreHorizontal /></DropdownMenuTrigger>
          <DropdownMenuContent align="end" className="w-40">
            <DropdownMenuItem onClick={() => open("newProfile")}>{t("newProfile")}</DropdownMenuItem>
            <DropdownMenuItem disabled={!profile} onClick={() => open("rename")}>{t("rename")}</DropdownMenuItem>
            <DropdownMenuItem disabled={!profile} onClick={() => open("duplicate")}>{t("duplicate")}</DropdownMenuItem>
            <DropdownMenuSeparator />
            <DropdownMenuItem variant="destructive" disabled={config.profiles.length < 2} onClick={() => setDeleteOpen(true)}>{t("delete")}</DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      </div>
    </div>
    <nav className="grid gap-1">
      {(Object.keys(nav) as View[]).map(item => {
        const Icon = nav[item]
        return <Button key={item} variant="ghost" size="lg" aria-current={item === view ? "page" : undefined}
          className={`w-full cursor-pointer justify-start gap-2.5 px-3 ${item === view ? "bg-sidebar-accent font-semibold text-sidebar-accent-foreground" : "text-muted-foreground"}`}
          onClick={() => onNavigate(item)}>
          <Icon className={item === view ? navColors[item] : ""} />
          <span>{t(item)}</span>
          {item === "settings" && updateState.status === "available" && <span className="ml-auto size-2 rounded-full bg-emerald-500" />}
        </Button>
      })}
    </nav>
    <div className="mt-auto grid gap-2 border-t pt-4">
      <Badge variant="outline" className="w-fit"><Shield />{t(status ? status.isElevated ? "admin" : "standard" : "statusUnavailable")}</Badge>
      {status && !status.isElevated && <Button variant="outline" size="sm" className="w-full whitespace-normal" onClick={() => void api.elevate().catch(report)}>{t("elevate")}</Button>}
    </div>

    <Dialog open={!!operation} onOpenChange={next => { if (!next && !busy) setOperation(undefined) }}>
      <DialogContent showCloseButton={false}>
        <DialogHeader><DialogTitle>{t(operation ?? "newProfile")}</DialogTitle></DialogHeader>
        <form onSubmit={event => { event.preventDefault(); void applyProfile() }} className="grid gap-3">
          <Label htmlFor="profile-name">{t("name")}</Label>
          <Input id="profile-name" value={name} autoFocus onChange={event => setName(event.target.value)} />
          <DialogFooter><Button type="button" variant="outline" onClick={() => setOperation(undefined)}>{t("cancel")}</Button><Button type="submit" disabled={!name.trim() || busy}>{t("save")}</Button></DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
    <ConfirmDelete title={t("removeProfile")} description={t("removeProfileNote")} open={deleteOpen} onClose={() => setDeleteOpen(false)} onConfirm={() => void deleteProfile()} />
  </aside>
}
