import { createContext, createElement, useCallback, useContext, useEffect, useRef, useState, type ReactNode } from "react"
import { check, type Update } from "@tauri-apps/plugin-updater"
import { relaunch } from "@tauri-apps/plugin-process"
import { toast } from "sonner"
import { translate } from "@/lib/i18n"
import { api } from "@/lib/tauri"
import type { AppConfig, CatalogData, SystemStatus } from "@/types/anybind"

export interface UpdateState {
  status: "idle" | "checking" | "available" | "upToDate" | "downloading" | "installing" | "error"
  version?: string
  notes?: string
  progress?: number
  downloaded?: number
  total?: number
  error?: string
}

function useWorkspaceState() {
  const [config, setConfig] = useState<AppConfig>()
  const [catalog, setCatalog] = useState<CatalogData>()
  const [status, setStatus] = useState<SystemStatus>()
  const [appVersion, setAppVersion] = useState("1.0.2")
  const [isPortable, setIsPortable] = useState(false)
  const [updateState, setUpdateState] = useState<UpdateState>({ status: "idle" })
  const [updateDialogOpen, setUpdateDialogOpen] = useState(false)
  const [loadError, setLoadError] = useState(false)
  const [busy, setBusy] = useState(false)
  const [dark, setDark] = useState(false)
  const request = useRef(0)
  const writing = useRef(false)
  const pendingUpdateRef = useRef<Update | null>(null)
  const autoCheckedRef = useRef(false)
  const latestTimerRef = useRef<number | undefined>(undefined)
  const updateStateRef = useRef(updateState)
  updateStateRef.current = updateState
  const t = translate(config?.language ?? "vi")

  const report = useCallback((error: unknown) => {
    toast.error(t("failed"), { description: String(error) })
  }, [t])

  const refresh = useCallback(async () => {
    const revision = ++request.current
    const [next, info] = await Promise.allSettled([api.config(), api.status()])
    if (revision !== request.current) return
    if (next.status === "rejected") throw next.reason
    setConfig(next.value)
    setStatus(info.status === "fulfilled" ? info.value : undefined)
  }, [])

  const load = useCallback(async () => {
    setLoadError(false)
    try {
      await Promise.all([
        refresh(),
        api.catalog().then(setCatalog),
        api.version().then(setAppVersion).catch(() => {}),
        api.isPortable().then(setIsPortable).catch(() => {}),
      ])
    } catch {
      setLoadError(true)
    }
  }, [refresh])

  const checkUpdates = useCallback(async (silent = false) => {
    const current = updateStateRef.current.status
    if (current === "checking" || current === "downloading" || current === "installing") return
    if (latestTimerRef.current !== undefined) {
      window.clearTimeout(latestTimerRef.current)
      latestTimerRef.current = undefined
    }
    setUpdateState({ status: "checking" })
    try {
      const found = await check()
      const previous = pendingUpdateRef.current
      if (previous && previous !== found) {
        void previous.close().catch(() => {})
      }
      if (found) {
        pendingUpdateRef.current = found
        setUpdateState({ status: "available", version: found.version, notes: found.body ?? "" })
        setUpdateDialogOpen(true)
        toast.info(`${t("updateAvailable")}: v${found.version}`)
      } else {
        pendingUpdateRef.current = null
        if (silent) {
          setUpdateState({ status: "idle" })
        } else {
          setUpdateState({ status: "upToDate" })
          latestTimerRef.current = window.setTimeout(() => setUpdateState({ status: "idle" }), 4000)
          toast.success(t("upToDate"))
        }
      }
    } catch (error) {
      const message = String(error)
      if (silent) {
        setUpdateState({ status: "idle" })
      } else {
        setUpdateState({ status: "error", error: message })
        toast.error(t("failed"), { description: message })
      }
    }
  }, [t])

  const installUpdate = useCallback(async () => {
    if (isPortable) {
      try {
        await api.openReleasePage("https://github.com/SpacerZ/AnyBind/releases/latest")
      } catch (error) {
        report(error)
      }
      return
    }
    const pending = pendingUpdateRef.current
    if (!pending) return
    let downloaded = 0
    let total = 0
    setUpdateState(prev => ({ ...prev, status: "downloading", progress: 0, downloaded: 0, total: 0 }))
    try {
      await pending.download(event => {
        if (event.event === "Started") {
          total = event.data.contentLength ?? 0
          downloaded = 0
          setUpdateState(prev => ({ ...prev, status: "downloading", progress: 0, downloaded: 0, total }))
        } else if (event.event === "Progress") {
          downloaded += event.data.chunkLength
          const progress = total > 0 ? Math.min(100, Math.round((downloaded / total) * 100)) : undefined
          setUpdateState(prev => ({ ...prev, status: "downloading", progress, downloaded, total }))
        } else if (event.event === "Finished") {
          setUpdateState(prev => ({ ...prev, status: "installing", progress: 100, downloaded, total }))
        }
      })
      setUpdateState(prev => ({ ...prev, status: "installing", progress: 100, downloaded, total }))
      await api.prepareForUpdate()
      await pending.install()
      await relaunch()
    } catch (error) {
      const message = String(error)
      setUpdateState(prev => ({ ...prev, status: "error", error: message }))
      report(error)
    }
  }, [isPortable, report])

  useEffect(() => {
    if (!config?.autoCheckUpdates || autoCheckedRef.current) return
    autoCheckedRef.current = true
    void checkUpdates(true)
  }, [config?.autoCheckUpdates, checkUpdates])

  useEffect(() => () => {
    if (latestTimerRef.current !== undefined) window.clearTimeout(latestTimerRef.current)
    void pendingUpdateRef.current?.close().catch(() => {})
    pendingUpdateRef.current = null
  }, [])

  useEffect(() => {
    void load()
    let unlisten: (() => void) | undefined
    let disposed = false
    void api.onConfigChanged(() => {
      if (!disposed) void refresh().catch(error => toast.error(String(error)))
    }).then(stop => { if (disposed) stop(); else unlisten = stop }).catch(() => {})
    return () => { disposed = true; unlisten?.() }
  }, [load, refresh])

  useEffect(() => {
    const media = matchMedia("(prefers-color-scheme: dark)")
    const apply = () => {
      const next = config?.theme === "dark" || ((config?.theme ?? "system") === "system" && media.matches)
      document.documentElement.classList.toggle("dark", next)
      setDark(next)
    }
    apply()
    document.documentElement.lang = config?.language ?? "vi"
    media.addEventListener("change", apply)
    return () => media.removeEventListener("change", apply)
  }, [config?.language, config?.theme])

  async function mutate(operation: () => Promise<unknown>, message?: string) {
    if (writing.current) return false
    writing.current = true
    setBusy(true)
    try {
      await operation()
      await refresh()
      if (message) toast.success(message)
      return true
    } catch (error) {
      report(error)
      await refresh().catch(() => {})
      return false
    } finally {
      writing.current = false
      setBusy(false)
    }
  }

  const save = (edit: (draft: AppConfig) => void, message?: string) => mutate(async () => {
    const draft = await api.config()
    edit(draft)
    await api.saveConfig(draft)
  }, message)

  return { config, catalog, status, appVersion, isPortable, updateState, updateDialogOpen, setUpdateDialogOpen, checkUpdates, installUpdate, busy, dark, loadError, load, report, mutate, save, t }
}

const WorkspaceContext = createContext<ReturnType<typeof useWorkspaceState> | null>(null)
export function WorkspaceProvider({ children }: { children: ReactNode }) {
  return createElement(WorkspaceContext.Provider, { value: useWorkspaceState() }, children)
}
export function useWorkspace() {
  const workspace = useContext(WorkspaceContext)
  if (!workspace) throw new Error("WorkspaceProvider is missing")
  return workspace
}
