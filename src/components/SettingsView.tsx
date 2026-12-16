import { useState, type ReactNode } from "react"
import { Gauge, Plus, Shield, Trash2 } from "lucide-react"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Switch } from "@/components/ui/switch"
import { Choice, ViewHeading } from "@/components/WorkspaceControls"
import { api } from "@/lib/tauri"
import { useWorkspace } from "@/store/useWorkspace"
import type { DpiConfig, Language, Theme } from "@/types/anybind"

function Row({ label, hint, children }: { label: string; hint?: string; children: ReactNode }) {
  return <div className="flex items-center justify-between gap-3 border-b py-3 last:border-0">
    <div className="min-w-0"><p className="text-sm font-medium">{label}</p>{hint && <p className="mt-1 text-xs leading-relaxed text-muted-foreground">{hint}</p>}</div>
    {children}
  </div>
}
const defaults: DpiConfig = { stages: [4, 8, 10, 14, 18], currentStageIndex: 2, shiftSpeed: 4 }

function DpiSettings({ value, enabled }: { value: DpiConfig; enabled: boolean }) {
  const { t, busy, save, report } = useWorkspace()
  const [draft, setDraft] = useState(value)
  const dirty = JSON.stringify(draft) !== JSON.stringify(value)
  const valid = [...draft.stages, draft.shiftSpeed].every(speed => Number.isInteger(speed) && speed >= 1 && speed <= 20)
  const display = (speed: number) => speed || ""
  return <Card className="shadow-none">
    <CardHeader><CardTitle className="flex items-center gap-2"><Gauge className="size-4 text-primary" />{t("dpi")}</CardTitle><CardDescription>{t("dpiIntro")}</CardDescription></CardHeader>
    <CardContent className="space-y-3">
      <div className="grid grid-cols-[repeat(auto-fill,minmax(9rem,1fr))] gap-2">
        {draft.stages.map((speed, index) => <div key={index} className={`space-y-1.5 rounded-lg border p-2 ${index === draft.currentStageIndex ? "border-primary/50 bg-accent/40" : ""}`}>
          <div className="flex items-center justify-between">
            <Button size="xs" variant={index === draft.currentStageIndex ? "secondary" : "ghost"} aria-pressed={index === draft.currentStageIndex}
              onClick={() => setDraft({ ...draft, currentStageIndex: index })}>{t("stage")} {index + 1}</Button>
            <Button size="icon-xs" variant="ghost" aria-label={`${t("removeStage")} ${index + 1}`} disabled={draft.stages.length <= 1}
              onClick={() => setDraft({
                ...draft, stages: draft.stages.filter((_, i) => i !== index),
                currentStageIndex: Math.min(draft.stages.length - 2, draft.currentStageIndex - Number(index < draft.currentStageIndex)),
              })}><Trash2 /></Button>
          </div>
          <div className="flex gap-1.5">
            <Input type="number" min={1} max={20} aria-label={`${t("stage")} ${index + 1}`} value={display(speed)}
              onChange={event => { const next = event.target.valueAsNumber || 0; setDraft({ ...draft, stages: draft.stages.map((item, i) => i === index ? next : item) }) }} />
            <Button size="sm" variant="outline" disabled={!enabled || dirty || busy}
              onClick={() => void api.testDpi(index).catch(report)}>{t("test")}</Button>
          </div>
        </div>)}
      </div>
      <div className="flex flex-wrap items-end justify-between gap-3">
        <Label className="grid gap-1.5">{t("shiftSpeed")}<Input type="number" min={1} max={20} className="w-28" value={display(draft.shiftSpeed)}
          onChange={event => setDraft({ ...draft, shiftSpeed: event.target.valueAsNumber || 0 })} /></Label>
        <div className="flex flex-wrap gap-2">
          <Button variant="outline" size="sm" disabled={draft.stages.length >= 20}
            onClick={() => setDraft({ ...draft, stages: [...draft.stages, 10] })}><Plus />{t("addStage")}</Button>
          <Button variant="outline" size="sm" onClick={() => setDraft(defaults)}>{t("reset")}</Button>
          <Button size="sm" disabled={!dirty || !valid || busy} onClick={() => void save(config => { config.dpi = draft }, t("saved"))}>{t("save")}</Button>
        </div>
      </div>
    </CardContent>
  </Card>
}

export function SettingsView() {
  const { config, status, t, busy, save, mutate, report } = useWorkspace()
  if (!config) return null
  return <>
    <ViewHeading title={t("settings")} description={t("settingsIntro")} />
    <div className="grid gap-4">
      <div className="grid items-start gap-4 lg:grid-cols-2">
        <Card className="gap-2 shadow-none">
          <CardHeader><CardTitle>{t("general")}</CardTitle></CardHeader>
          <CardContent>
            <Row label={t("language")}><Choice<Language> label={t("language")} value={config.language} disabled={busy}
              options={[{ value: "vi", label: "Tiếng Việt" }, { value: "en", label: "English" }]}
              onChange={language => void save(draft => { draft.language = language })} /></Row>
            <Row label={t("theme")}><Choice<Theme> label={t("theme")} value={config.theme} disabled={busy}
              options={["system", "dark", "light"].map(value => ({ value: value as Theme, label: t(value as Theme) }))}
              onChange={theme => void save(draft => { draft.theme = theme })} /></Row>
            <Row label={t("startup")}><Switch aria-label={t("startup")} className="cursor-pointer" checked={status?.startupEnabled ?? config.startupEnabled} disabled={busy}
              onCheckedChange={enabled => void mutate(() => api.startup(enabled))} /></Row>
          </CardContent>
        </Card>
        <Card className="gap-2 shadow-none">
          <CardHeader><CardTitle className="flex items-center gap-2"><Shield className="size-4 text-primary" />{t("safety")}</CardTitle></CardHeader>
          <CardContent>
            <Row label={t("allowLaunch")} hint={t("allowLaunchHint")}><Switch aria-label={t("allowLaunch")} className="cursor-pointer" checked={config.allowAppLaunch} disabled={busy}
              onCheckedChange={enabled => void save(draft => { draft.allowAppLaunch = enabled })} /></Row>
            <Row label={t("injected")} hint={t("injectedHint")}><Switch aria-label={t("injected")} className="cursor-pointer" checked={config.ignoreInjectedEvents} disabled={busy}
              onCheckedChange={enabled => void save(draft => { draft.ignoreInjectedEvents = enabled })} /></Row>
            <Row label={t("panic")}><Badge variant="outline" className="font-mono">Ctrl + Alt + Shift + Pause</Badge></Row>
          </CardContent>
        </Card>
      </div>
      <DpiSettings key={JSON.stringify(config.dpi)} value={config.dpi} enabled={config.globalEnabled} />
      <Card className="gap-2 shadow-none">
        <CardHeader><CardTitle>{t("system")}</CardTitle></CardHeader>
        <CardContent>
          <Row label={t("admin")}><div className="flex flex-wrap items-center gap-2">
            <Badge variant="secondary">{t(status ? status.isElevated ? "admin" : "standard" : "statusUnavailable")}</Badge>
            {status && !status.isElevated && <Button variant="outline" onClick={() => void api.elevate().catch(report)}>{t("elevate")}</Button>}
          </div></Row>
        </CardContent>
      </Card>
    </div>
  </>
}
