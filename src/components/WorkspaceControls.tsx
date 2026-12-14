import type { ReactNode } from "react"
import { AlertDialog, AlertDialogContent, AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle } from "@/components/ui/alert-dialog"
import { Button } from "@/components/ui/button"
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { useWorkspace } from "@/store/useWorkspace"

export function Choice<T extends string>({ label, value, options, onChange, disabled, placeholder, className }: {
  label: string
  value: T | null
  options: readonly { value: T; label: string }[]
  onChange: (value: T) => void
  disabled?: boolean
  placeholder?: string
  className?: string
}) {
  return <Select<T> value={value} items={options} onValueChange={next => { if (next !== null) onChange(next) }} disabled={disabled}>
    <SelectTrigger aria-label={label} className={`min-w-0 cursor-pointer ${className ?? ""}`}>
      <SelectValue placeholder={placeholder ?? label} />
    </SelectTrigger>
    <SelectContent alignItemWithTrigger={false}>
      {options.map(option => <SelectItem key={option.value} value={option.value}>{option.label}</SelectItem>)}
    </SelectContent>
  </Select>
}

export function ViewHeading({ title, description, actions }: { title: string; description: string; actions?: ReactNode }) {
  return <header className="mb-6 flex flex-wrap items-center justify-between gap-4">
    <div>
      <h1 className="text-2xl font-semibold tracking-tight">{title}</h1>
      <p className="mt-1 text-sm text-muted-foreground">{description}</p>
    </div>
    {actions}
  </header>
}

export function ConfirmDelete({ title, description, open, onClose, onConfirm }: {
  title: string; description?: string; open: boolean; onClose: () => void; onConfirm: () => void
}) {
  const { t, busy } = useWorkspace()
  return <AlertDialog open={open} onOpenChange={next => { if (!next && !busy) onClose() }}>
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>{title}</AlertDialogTitle>
        {description && <AlertDialogDescription>{description}</AlertDialogDescription>}
      </AlertDialogHeader>
      <AlertDialogFooter>
        <Button variant="outline" onClick={onClose} disabled={busy}>{t("cancel")}</Button>
        <Button variant="destructive" onClick={onConfirm} disabled={busy}>{t("delete")}</Button>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>
}
