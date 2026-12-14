import { createContext, createElement, useCallback, useContext, useEffect, useRef, useState, type ReactNode } from "react"
import { toast } from "sonner"
import { translate } from "@/lib/i18n"
import { api } from "@/lib/tauri"
import type { AppConfig, CatalogData, SystemStatus } from "@/types/anybind"

function useWorkspaceState() {
  const [config, setConfig] = useState<AppConfig>()
  const [catalog, setCatalog] = useState<CatalogData>()
  const [status, setStatus] = useState<SystemStatus>()
  const [loadError, setLoadError] = useState(false)
  const [busy, setBusy] = useState(false)
  const [dark, setDark] = useState(false)
  const request = useRef(0)
  const writing = useRef(false)
  const t = translate(config?.language ?? "vi")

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
      await Promise.all([refresh(), api.catalog().then(setCatalog)])
    } catch {
      setLoadError(true)
    }
  }, [refresh])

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

  function report(error: unknown) {
    toast.error(t("failed"), { description: String(error) })
  }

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

  return { config, catalog, status, busy, dark, loadError, load, report, mutate, save, t }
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
