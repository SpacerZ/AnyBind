import { getVersion } from "@tauri-apps/api/app"
import { invoke } from "@tauri-apps/api/core"
import { listen } from "@tauri-apps/api/event"
import { open, save } from "@tauri-apps/plugin-dialog"
import type { AppConfig, CaptureEvent, CaptureMode, CatalogData, ExportGroup, ImportMode, ImportPreview, RunningAppInfo, SystemStatus } from "@/types/anybind"

const jsonFilter = [{ name: "JSON", extensions: ["json"] }]

export const api = {
  config: () => invoke<AppConfig>("get_config"),
  saveConfig: (config: AppConfig) => invoke<void>("save_config", { config }),
  catalog: () => invoke<CatalogData>("get_catalog"),
  status: () => invoke<SystemStatus>("get_system_status"),
  enable: (enabled: boolean) => invoke<void>("set_global_enabled", { enabled }),
  profile: (profileId: string) => invoke<void>("set_active_profile", { profileId }),
  startup: (enabled: boolean) => invoke<void>("set_startup_enabled", { enabled }),
  capture: (mode: CaptureMode) => invoke<void>("start_capture", { mode }),
  stopCapture: () => invoke<void>("stop_capture"),
  apps: () => invoke<RunningAppInfo[]>("list_running_apps"),
  preview: (path: string, selectedGroups: ExportGroup[], mode: ImportMode) =>
    invoke<ImportPreview>("preview_import_file", { path, selectedGroups, mode }),
  import: (path: string, selectedGroups: ExportGroup[], mode: ImportMode) =>
    invoke<AppConfig>("import_config_file", { path, selectedGroups, mode }),
  export: (path: string, groups: ExportGroup[]) => invoke<void>("export_config_file", { path, groups }),
  window: (close = false) => invoke<void>("minimize_or_close", { close }),
  elevate: () => invoke<void>("relaunch_as_admin"),
  testDpi: (stageIndex: number) => invoke<void>("test_dpi_stage", { stageIndex }),
  version: () => getVersion(),
  isPortable: () => invoke<boolean>("is_portable_mode"),
  prepareForUpdate: () => invoke<void>("prepare_for_update"),
  openReleasePage: (url: string) => invoke<void>("open_release_page", { url }),
  pickExe: () => open({ multiple: false, filters: [{ name: "Windows executable", extensions: ["exe"] }] }),
  pickImport: () => open({ multiple: false, filters: jsonFilter }),
  pickExport: () => save({ defaultPath: "anybind-config.json", filters: jsonFilter }),
  onConfigChanged: (callback: () => void) => listen("anybind://config-changed", callback),
  async onCapture(callback: (event: CaptureEvent) => void) {
    const current = await listen<CaptureEvent>("anybind://capture", ({ payload }) => callback(payload))
    try {
      const documented = await listen<CaptureEvent>("anybind://capture-event", ({ payload }) => callback(payload))
      return () => { current(); documented() }
    } catch (error) {
      current()
      throw error
    }
  },
}
