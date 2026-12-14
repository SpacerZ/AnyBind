import { useState } from "react"
import { Download, TriangleAlert, Upload } from "lucide-react"
import { toast } from "sonner"
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Checkbox } from "@/components/ui/checkbox"
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { ViewHeading } from "@/components/WorkspaceControls"
import { api } from "@/lib/tauri"
import { useWorkspace } from "@/store/useWorkspace"
import type { ExportGroup, ImportMode, ImportPreview } from "@/types/anybind"

const groups: ExportGroup[] = ["mouseRules", "keyboardRules", "comboRules", "macros", "perAppRules", "generalDpi"]
interface Confirmation { path: string; groups: ExportGroup[]; mode: ImportMode; preview: ImportPreview }

export function SyncView() {
  const { t, report, mutate, busy } = useWorkspace()
  const [exportGroups, setExportGroups] = useState(groups)
  const [importGroups, setImportGroups] = useState(groups)
  const [mode, setMode] = useState<ImportMode>("merge")
  const [working, setWorking] = useState(false)
  const [confirmation, setConfirmation] = useState<Confirmation>()

  function checkboxes(selected: ExportGroup[], onChange: (groups: ExportGroup[]) => void) {
    return <div className="grid gap-1.5">
      {groups.map(group => <Label key={group} className="cursor-pointer rounded-lg px-2 py-2 hover:bg-muted">
        <Checkbox checked={selected.includes(group)} onCheckedChange={checked => onChange(checked ? [...selected, group] : selected.filter(item => item !== group))} />
        {t(group)}
      </Label>)}
    </div>
  }
  async function openFile(kind: "export" | "import") {
    setWorking(true)
    try {
      if (kind === "export") {
        const path = await api.pickExport()
        if (path) {
          await api.export(path, exportGroups)
          toast.success(t("exported"))
        }
      } else {
        const path = await api.pickImport()
        if (path) {
          const preview = await api.preview(path, importGroups, mode)
          setConfirmation({ path, groups: importGroups, mode, preview })
        }
      }
    } catch (error) {
      report(error)
    } finally {
      setWorking(false)
    }
  }
  const preview = confirmation?.preview
  return <>
    <ViewHeading title={t("sync")} description={t("syncIntro")} />
    <div className="grid items-start gap-4 md:grid-cols-2">
      <Card className="shadow-none">
        <CardHeader><CardTitle className="flex items-center gap-2"><Upload className="size-4 text-primary" />{t("export")}</CardTitle><CardDescription>{t("exportNote")}</CardDescription></CardHeader>
        <CardContent className="grid gap-4">
          {checkboxes(exportGroups, setExportGroups)}
          <Button className="w-fit" onClick={() => void openFile("export")} disabled={busy || working || !exportGroups.length}>{t("exportFile")}</Button>
        </CardContent>
      </Card>
      <Card className="shadow-none">
        <CardHeader><CardTitle className="flex items-center gap-2"><Download className="size-4 text-primary" />{t("import")}</CardTitle><CardDescription>{t("importNote")}</CardDescription></CardHeader>
        <CardContent className="grid gap-4">
          {checkboxes(importGroups, setImportGroups)}
          <fieldset className="grid gap-2 rounded-lg border p-3">
            <legend className="px-1 text-xs font-medium text-muted-foreground">{t("mode")}</legend>
            <div className="flex flex-wrap gap-3">
              {(["merge", "overwrite"] as const).map(item => <label key={item} className="flex cursor-pointer items-center gap-2 text-sm">
                <Input type="radio" name="import-mode" className="size-4 cursor-pointer accent-primary" checked={mode === item} onChange={() => setMode(item)} />
                {t(item)}
              </label>)}
            </div>
            {mode === "overwrite" && <p className="text-xs text-muted-foreground">{t("overwriteHint")}</p>}
          </fieldset>
          <Button className="w-fit" onClick={() => void openFile("import")} disabled={busy || working || !importGroups.length}>{t("importFile")}</Button>
        </CardContent>
      </Card>
    </div>
    {confirmation && preview && <Dialog open onOpenChange={open => { if (!open && !busy) setConfirmation(undefined) }}>
      <DialogContent showCloseButton={false} className="max-h-[90dvh] grid-rows-[auto_minmax(0,1fr)_auto] sm:max-w-xl">
        <DialogHeader><DialogTitle>{t("preview")}</DialogTitle>
          <DialogDescription className="break-all">{confirmation.path.split(/[\\/]/).at(-1)} · {t(confirmation.mode)}</DialogDescription>
        </DialogHeader>
        <div className="grid gap-3 overflow-y-auto p-1">
          <dl className="grid grid-cols-4 gap-2">
            {([
              [t("totalRules"), preview.totalRules], [t("macros"), preview.macrosCount],
              [t("perApp"), preview.perAppCount], [t("generalDpi"), t(preview.hasGeneralDpi ? "included" : "absent")],
            ] as const).map(([label, value]) => <div key={label} className="rounded-lg border bg-muted/40 p-2">
              <dt className="text-xs text-muted-foreground">{label}</dt><dd className="mt-1 font-semibold">{value}</dd>
            </div>)}
          </dl>
          {([
            [t("riskyRules"), preview.dangerousRuleNames], [t("blockedRules"), preview.blockedLeftDisableNames],
          ] as const).filter(([, names]) => names.length).map(([title, names]) => <Alert key={title} variant="destructive">
            <TriangleAlert /><AlertTitle>{title}</AlertTitle><AlertDescription>
              <ul className="list-disc pl-4">{names.map((name, i) => <li className="break-all" key={i}>{name}</li>)}</ul>
            </AlertDescription>
          </Alert>)}
        </div>
        <DialogFooter>
          <Button variant="outline" disabled={busy} onClick={() => setConfirmation(undefined)}>{t("cancel")}</Button>
          <Button disabled={busy} onClick={() => void mutate(() => api.import(confirmation.path, confirmation.groups, confirmation.mode), t("imported"))
            .then(ok => { if (ok) setConfirmation(undefined) })}>{t("import")}</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>}
  </>
}
