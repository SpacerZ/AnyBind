import { useState } from "react"
import { Button } from "@/components/ui/button"
import { ScrollArea } from "@/components/ui/scroll-area"
import { Toaster } from "@/components/ui/sonner"
import { BindingsView } from "@/components/BindingsView"
import { MacrosView } from "@/components/MacrosView"
import { PerAppView } from "@/components/PerAppView"
import { SettingsView } from "@/components/SettingsView"
import { Sidebar, type View } from "@/components/Sidebar"
import { SyncView } from "@/components/SyncView"
import { TitleBar } from "@/components/TitleBar"
import { useWorkspace } from "@/store/useWorkspace"

const views = { bindings: BindingsView, macros: MacrosView, perApp: PerAppView, settings: SettingsView, sync: SyncView }

export default function App() {
  const { config, catalog, dark, loadError, load, t } = useWorkspace()
  const [view, setView] = useState<View>("bindings")
  const Content = views[view]
  return <div className="flex h-dvh min-h-0 flex-col overflow-hidden bg-background">
    <TitleBar />
    {config && catalog ? <div className="flex min-h-0 flex-1">
      <Sidebar view={view} onNavigate={setView} />
      <main className="min-w-0 flex-1">
        <ScrollArea className="h-full">
          <div className="mx-auto max-w-6xl p-6 lg:px-8"><Content key={view === "bindings" ? config.activeProfileId : view} /></div>
        </ScrollArea>
      </main>
    </div> : <main className="grid flex-1 place-items-center p-6">
      <div className="grid justify-items-center gap-3 text-sm" role="status">
        <p>{t(loadError ? "loadError" : "loading")}</p>
        {loadError && <Button variant="outline" onClick={() => void load()}>{t("retry")}</Button>}
      </div>
    </main>}
    <Toaster theme={dark ? "dark" : "light"} position="bottom-right" />
  </div>
}
