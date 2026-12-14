import { useEffect, useState } from "react"
import { Cable, Copy, Minus, Moon, Square, Sun, X } from "lucide-react"
import { getCurrentWindow } from "@tauri-apps/api/window"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { useWorkspace } from "@/store/useWorkspace"

export function TitleBar() {
  const { config, appVersion, updateState, dark, busy, save, report, t } = useWorkspace()
  const [maximized, setMaximized] = useState(false)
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
      {updateState.status === "available" && updateState.version && (
        <Badge variant="outline" className="pointer-events-none border-emerald-500/40 bg-emerald-500/15 font-mono text-[10px] text-emerald-600 dark:text-emerald-400">
          ↑ v{updateState.version}
        </Badge>
      )}
      {config && <span className="pointer-events-none inline-flex items-center gap-1.5 rounded-full bg-muted px-2 py-0.5 text-[11px]" aria-live="polite">
        <span className={`size-1.5 rounded-full ${config.globalEnabled ? "bg-emerald-500" : "bg-amber-500"}`} />
        {t(config.globalEnabled ? "active" : "paused")}
      </span>}
    </div>
    <div className="flex h-full items-center gap-1">
      <Button variant="ghost" size="icon-sm" title={t("themeToggle")} aria-label={t("themeToggle")} disabled={!config || busy}
        onClick={() => void save(draft => { draft.theme = dark ? "light" : "dark" })}>{dark ? <Sun /> : <Moon />}</Button>
      <div aria-hidden="true" className="mx-1.5 h-5 w-px shrink-0 bg-border" />
      <Button variant="ghost" size="icon-sm" title={t("minimize")} aria-label={t("minimize")} onClick={() => run(() => getCurrentWindow().minimize())}><Minus /></Button>
      <Button variant="ghost" size="icon-sm" title={t(maximized ? "restore" : "maximize")} aria-label={t(maximized ? "restore" : "maximize")}
        onClick={() => run(async () => { const window = getCurrentWindow(); await window.toggleMaximize(); setMaximized(await window.isMaximized()) })}>
        {maximized ? <Copy /> : <Square />}
      </Button>
      <Button variant="ghost" size="icon-sm" className="hover:bg-destructive hover:text-white" title={t("close")} aria-label={t("close")} onClick={() => run(() => getCurrentWindow().close())}><X /></Button>
    </div>
  </header>
}
