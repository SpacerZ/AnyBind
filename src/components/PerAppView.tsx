import { useRef, useState } from "react"
import { AppWindow, FolderOpen, Pencil, Plus, Trash2 } from "lucide-react"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import { Dialog, DialogContent, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Switch } from "@/components/ui/switch"
import { Choice, ConfirmDelete, ViewHeading } from "@/components/WorkspaceControls"
import { api } from "@/lib/tauri"
import { useWorkspace } from "@/store/useWorkspace"
import type { PerAppMode, PerAppRule, RunningAppInfo } from "@/types/anybind"

export function PerAppView() {
  const { config, t, save, busy, report } = useWorkspace()
  const [draft, setDraft] = useState<PerAppRule>()
  const [deleting, setDeleting] = useState<PerAppRule>()
  const [running, setRunning] = useState<RunningAppInfo[]>()
  const [picker, setPicker] = useState(false)
  const pickerRequest = useRef(0)
  if (!config) return null
  const profiles = config.profiles
  const modeOptions = [{ value: "disableApp", label: t("disableApp") }, { value: "useProfile", label: t("useProfile") }] as const

  async function showRunning() {
    const request = ++pickerRequest.current
    setPicker(true)
    setRunning(undefined)
    try {
      const apps = await api.apps()
      if (pickerRequest.current === request) setRunning(apps)
    } catch (error) {
      if (pickerRequest.current === request) { setRunning([]); report(error) }
    }
  }

  async function apply() {
    if (!draft?.appName.trim() || !draft.exePath.trim()) return
    const next = { ...draft, appName: draft.appName.trim(), exePath: draft.exePath.trim() }
    const ok = await save(cfg => {
      const index = cfg.perAppRules.findIndex(item => item.id === next.id)
      if (index < 0) cfg.perAppRules.push(next)
      else cfg.perAppRules[index] = next
    }, t("saved"))
    if (ok) setDraft(undefined)
  }
  return <>
    <ViewHeading title={t("perApp")} description={t("appIntro")} actions={<Button size="lg" disabled={busy} onClick={() => setDraft({
      id: crypto.randomUUID(), appName: "", exePath: "", enabled: true, mode: { type: "disableApp" },
    })}><Plus />{t("addApp")}</Button>} />
    <div className="grid gap-2.5">
      {!config.perAppRules.length && <div className="rounded-xl border border-dashed p-14 text-center text-sm text-muted-foreground">{t("noApps")}</div>}
      {config.perAppRules.map(rule => <Card key={rule.id} className="grid grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-3 px-4 py-3 shadow-none">
        <div className="grid size-9 place-items-center rounded-lg bg-accent text-accent-foreground"><AppWindow className="size-4" /></div>
        <div className="min-w-0">
          <div className="flex flex-wrap items-center gap-2"><h2 className="text-sm font-semibold">{rule.appName}</h2>
            <Badge variant="secondary">{rule.mode.type === "disableApp" ? t("disableApp") :
              profiles.find(profile => rule.mode.type === "useProfile" && profile.id === rule.mode.profileId)?.name ?? t("useProfile")}</Badge></div>
          <p title={rule.exePath} className="mt-1 truncate text-xs text-muted-foreground">{rule.exePath}</p>
        </div>
        <div className="flex items-center gap-2">
          <Switch checked={rule.enabled} disabled={busy} aria-label={`${t("active")} · ${rule.appName}`} className="cursor-pointer"
            onCheckedChange={enabled => void save(cfg => { const item = cfg.perAppRules.find(item => item.id === rule.id); if (item) item.enabled = enabled })} />
          <Button variant="ghost" size="icon-sm" aria-label={t("edit")} onClick={() => setDraft(rule)}><Pencil /></Button>
          <Button variant="ghost" size="icon-sm" className="text-destructive" aria-label={t("delete")} onClick={() => setDeleting(rule)}><Trash2 /></Button>
        </div>
      </Card>)}
    </div>
    {draft && <Dialog open onOpenChange={open => { if (!open && !busy) setDraft(undefined) }}>
      <DialogContent showCloseButton={false} className="sm:max-w-lg">
        <DialogHeader><DialogTitle>{t(config.perAppRules.some(item => item.id === draft.id) ? "editApp" : "addApp")}</DialogTitle></DialogHeader>
        <div className="grid gap-3">
          <div className="flex gap-2">
            <Button variant="outline" onClick={() => void showRunning()}><AppWindow />{t("runningApps")}</Button>
            <Button variant="outline" onClick={() => void api.pickExe().then(path => {
              if (path) setDraft({ ...draft, exePath: path, appName: draft.appName || path.split(/[\\/]/).at(-1)?.replace(/\.exe$/i, "") || path })
            }).catch(report)}><FolderOpen />{t("browse")}</Button>
          </div>
          <Label className="grid gap-1.5">{t("appName")}<Input autoFocus value={draft.appName} onChange={event => setDraft({ ...draft, appName: event.target.value })} /></Label>
          <Label className="grid gap-1.5">{t("executable")}<Input value={draft.exePath} onChange={event => setDraft({ ...draft, exePath: event.target.value })} /></Label>
          <Choice<PerAppMode["type"]> label={t("behavior")} className="w-full" value={draft.mode.type} options={modeOptions} onChange={type => setDraft({
            ...draft, mode: type === "disableApp" ? { type } : { type, profileId: profiles[0]?.id ?? "" },
          })} />
          {draft.mode.type === "useProfile" && <Choice label={t("profiles")} className="w-full" value={draft.mode.profileId}
            options={profiles.map(profile => ({ value: profile.id, label: profile.name }))}
            onChange={profileId => setDraft({ ...draft, mode: { type: "useProfile", profileId } })} />}
        </div>
        <DialogFooter><Button variant="outline" onClick={() => setDraft(undefined)} disabled={busy}>{t("cancel")}</Button>
          <Button onClick={() => void apply()} disabled={busy || !draft.appName.trim() || !/\.exe$/i.test(draft.exePath.trim()) ||
            (draft.mode.type === "useProfile" && !profiles.some(profile => draft.mode.type === "useProfile" && profile.id === draft.mode.profileId))}>{t("save")}</Button>
        </DialogFooter>
        <Dialog open={picker} onOpenChange={open => { if (!open) pickerRequest.current++; setPicker(open) }}>
          <DialogContent showCloseButton={false} className="sm:max-w-lg">
            <DialogHeader><DialogTitle>{t("runningApps")}</DialogTitle></DialogHeader>
            <div className="grid max-h-72 gap-1 overflow-y-auto">
              {!running && <p className="p-2 text-muted-foreground">{t("loading")}</p>}
              {running?.length === 0 && <p className="p-2 text-muted-foreground">{t("noRunning")}</p>}
              {running?.map(app => <Button key={app.exePath} variant="ghost" className="h-auto justify-start" onClick={() => {
                setDraft({ ...draft, ...app }); setPicker(false)
              }}><span className="grid min-w-0 text-left"><span className="truncate">{app.appName}</span><span className="truncate text-xs text-muted-foreground">{app.exePath}</span></span></Button>)}
            </div>
            <DialogFooter><Button variant="outline" onClick={() => { pickerRequest.current++; setPicker(false) }}>{t("cancel")}</Button></DialogFooter>
          </DialogContent>
        </Dialog>
      </DialogContent>
    </Dialog>}
    <ConfirmDelete open={!!deleting} title={t("deleteApp")} description={deleting?.appName} onClose={() => setDeleting(undefined)}
      onConfirm={() => void save(cfg => { cfg.perAppRules = cfg.perAppRules.filter(item => item.id !== deleting?.id) }).then(ok => { if (ok) setDeleting(undefined) })} />
  </>
}
