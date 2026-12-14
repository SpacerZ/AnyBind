import { useEffect, useState } from "react"
import { Cable, CheckCircle2, Copy, Download, ExternalLink, Minus, Moon, RefreshCw, Square, Sun, X } from "lucide-react"
import { getCurrentWindow } from "@tauri-apps/api/window"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog"
import { Progress } from "@/components/ui/progress"
import { useWorkspace } from "@/store/useWorkspace"

function formatBytes(bytes?: number) {
  if (!bytes || bytes <= 0) return "0 B"
  const units = ["B", "KB", "MB", "GB"]
  let value = bytes
  let index = 0
  while (value >= 1024 && index < units.length - 1) {
    value /= 1024
    index++
  }
  return `${value >= 10 || index === 0 ? value.toFixed(0) : value.toFixed(1)} ${units[index]}`
}

export function TitleBar() {
  const {
    config, appVersion, isPortable, updateState, updateDialogOpen,
    setUpdateDialogOpen, checkUpdates, installUpdate, dark, busy, save, report, t,
  } = useWorkspace()
  const [maximized, setMaximized] = useState(false)
  const updateInstalling = updateState.status === "downloading" || updateState.status === "installing"
  const hasUpdate = updateState.status === "available" || updateInstalling
  useEffect(() => {
    const window = getCurrentWindow()
    let disposed = false
    let unlisten: (() => void) | undefined
    const sync = () => { void window.isMaximized().then(value => { if (!disposed) setMaximized(value) }).catch(() => {}) }
    sync()
    void window.onResized(sync).then(stop => { if (disposed) stop(); else unlisten = stop }).catch(() => {})
    return () => { disposed = true; unlisten?.() }
  }, [])

  const run = (action: () => Promise<unknown>) => { void action().catch(report) }
  return <header data-tauri-drag-region className="flex h-10 shrink-0 items-center justify-between border-b bg-card px-3">
    <div data-tauri-drag-region className="flex items-center gap-2.5">
      <span className="pointer-events-none grid size-6 place-items-center rounded-md bg-indigo-600 text-white"><Cable className="size-4" /></span>
      <span className="pointer-events-none text-sm font-semibold">AnyBind</span>
      <Badge variant="secondary" className="pointer-events-none font-mono text-[10px]">v{appVersion}</Badge>
      {config && <span className="pointer-events-none inline-flex items-center gap-1.5 rounded-full bg-muted px-2 py-0.5 text-[11px]" aria-live="polite">
        <span className={`size-1.5 rounded-full ${config.globalEnabled ? "bg-emerald-500" : "bg-amber-500"}`} />
        {t(config.globalEnabled ? "active" : "paused")}
      </span>}
    </div>
    <div className="flex h-full items-center gap-1">
      {hasUpdate ? (
        <Button variant="ghost" size="xs"
          className="h-7 gap-1.5 border border-emerald-500/35 bg-emerald-500/10 px-2.5 text-xs font-medium text-emerald-700 hover:bg-emerald-500/20 dark:text-emerald-400"
          title={t("updateAvailable")} aria-label={t("updateAvailable")}
          onClick={() => setUpdateDialogOpen(true)}>
          <Download className="size-3.5" />
          <span>{updateState.status === "downloading" ? `${updateState.progress ?? 0}%` : `v${updateState.version}`}</span>
        </Button>
      ) : (
        <Button variant="ghost" size="xs" className="h-7 gap-1.5 px-2.5 text-xs text-muted-foreground hover:text-foreground"
          title={t("checkUpdates")} aria-label={t("checkUpdates")}
          disabled={updateState.status === "checking"}
          onClick={() => void checkUpdates(false)}>
          {updateState.status === "checking" ? <RefreshCw className="size-3.5 animate-spin" />
            : updateState.status === "upToDate" ? <CheckCircle2 className="size-3.5 text-emerald-500" />
            : <RefreshCw className="size-3.5" />}
          <span>{t(updateState.status === "checking" ? "checkingUpdates" : updateState.status === "upToDate" ? "latestShort" : "checkUpdates")}</span>
        </Button>
      )}
      <Button variant="ghost" size="icon-sm" title={t("themeToggle")} aria-label={t("themeToggle")} disabled={!config || busy}
        onClick={() => void save(draft => { draft.theme = dark ? "light" : "dark" })}>{dark ? <Sun /> : <Moon />}</Button>
      <div aria-hidden="true" className="mx-1.5 h-5 w-px shrink-0 bg-border" />
      <Button variant="ghost" size="icon-sm" title={t("minimize")} aria-label={t("minimize")} onClick={() => run(() => getCurrentWindow().minimize())}><Minus /></Button>
      <Button variant="ghost" size="icon-sm" title={t(maximized ? "restore" : "maximize")} aria-label={t(maximized ? "restore" : "maximize")}
        onClick={() => run(async () => { const window = getCurrentWindow(); await window.toggleMaximize(); setMaximized(await window.isMaximized()) })}>
        {maximized ? <Copy /> : <Square />}
      </Button>
      <Button variant="ghost" size="icon-sm" className="hover:bg-destructive hover:text-white" title={t("close")} aria-label={t("close")} disabled={updateInstalling} onClick={() => run(() => getCurrentWindow().close())}><X /></Button>
    </div>
    <Dialog open={updateDialogOpen} onOpenChange={next => { if (!updateInstalling) setUpdateDialogOpen(next) }}>
      <DialogContent showCloseButton={!updateInstalling} className="sm:max-w-lg">
        {updateState.version && <>
          <DialogHeader>
            <DialogTitle>{t("updateAvailable")}</DialogTitle>
            <DialogDescription>{t("updateDesc")}</DialogDescription>
          </DialogHeader>
          <div className="grid gap-2.5 rounded-lg border bg-muted/30 p-3.5 text-sm">
            <div className="flex items-center justify-between gap-4"><span className="text-muted-foreground">{t("currentVersion")}</span><strong className="font-mono">v{appVersion}</strong></div>
            <div className="flex items-center justify-between gap-4"><span className="text-muted-foreground">{t("newVersion")}</span><strong className="font-mono text-emerald-600 dark:text-emerald-400">v{updateState.version}</strong></div>
            <div className="flex items-center justify-between gap-4"><span className="text-muted-foreground">Type</span><Badge variant="outline">{t(isPortable ? "portableMode" : "installedMode")}</Badge></div>
          </div>
          {updateState.notes && (
            <div className="flex max-h-40 flex-col gap-1 overflow-y-auto text-sm">
              <h3 className="text-xs font-semibold text-muted-foreground">{t("releaseNotes")}</h3>
              <p className="whitespace-pre-wrap rounded-md border bg-background/60 p-2.5 text-xs text-muted-foreground">{updateState.notes}</p>
            </div>
          )}
          {updateInstalling && (
            <div className="flex flex-col gap-2" aria-live="polite">
              <div className="flex items-center justify-between gap-3 text-sm">
                <span className="truncate">{t(updateState.status === "installing" ? "installingUpdate" : "downloadingUpdate")}</span>
                <span className="shrink-0 tabular-nums">{updateState.progress ?? 0}%</span>
              </div>
              <Progress value={updateState.progress ?? 0} />
              {(updateState.total ?? 0) > 0 && (
                <p className="text-xs text-muted-foreground">{t("downloadedSize")} {formatBytes(updateState.downloaded)} / {formatBytes(updateState.total)}</p>
              )}
            </div>
          )}
          <DialogFooter>
            {!updateInstalling ? <>
              <Button variant="outline" onClick={() => setUpdateDialogOpen(false)}>{t("later")}</Button>
              <Button onClick={() => void installUpdate()}>
                {isPortable ? <ExternalLink /> : <Download />}
                {t(isPortable ? "downloadPortable" : "updateNow")}
              </Button>
            </> : (
              <Button disabled><RefreshCw className="animate-spin" />{t(updateState.status === "installing" ? "installingUpdate" : "downloadingUpdate")}</Button>
            )}
          </DialogFooter>
        </>}
      </DialogContent>
    </Dialog>
  </header>
}
