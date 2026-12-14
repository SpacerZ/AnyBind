export type Language = "vi" | "en"
export type Theme = "system" | "dark" | "light"
export type BindingGroup = "mouse" | "keyboard" | "combo"
export type MouseButtonId = "left" | "right" | "middle" | "x1" | "x2"
export type ScrollDir = "up" | "down" | "left" | "right"
export type MacroRepeatMode = "once" | "whileHeld" | "toggle"
export type CaptureMode = "all" | "mouse" | "keyboard" | "rawHid" | "combo"
export type ExportGroup = "mouseRules" | "keyboardRules" | "comboRules" | "macros" | "perAppRules" | "generalDpi"
export type ImportMode = "merge" | "overwrite"
export type MouseOutput = "leftClick" | "rightClick" | "middleClick" | "doubleClick" | "scrollUp" | "scrollDown" | "scrollLeft" | "scrollRight" | "forward" | "backward" | "dpiStageUp" | "dpiStageDown" | "dpiCycleUp" | "dpiCycleDown" | "dpiShift"
export type MediaAction = "playPause" | "stop" | "nextTrack" | "prevTrack" | "volumeUp" | "volumeDown" | "mute"
export type BrowserAction = "back" | "forward" | "refresh" | "stop" | "search" | "favorites" | "home"
export type SystemOutputAction = "lockScreen" | "sleep" | "taskManager" | "showDesktop" | "screenshotSnip" | "switchWindow" | "virtualDesktopLeft" | "virtualDesktopRight" | "taskView"

export interface KeyFields { vk: number; scan: number; extended: boolean; label: string }
export type InputTrigger =
  | ({ type: "key" } & KeyFields)
  | { type: "mouseButton"; button: MouseButtonId }
  | { type: "mouseScroll"; dir: ScrollDir }
  | { type: "combo"; hold: InputTrigger; extraHolds?: InputTrigger[]; press: InputTrigger }
  | { type: "rawHid"; usagePage: number; usage: number; vendorId: number; productId: number; buttonIndex: number; label: string }

export type OutputAction =
  | ({ type: "keyboardKey" } & KeyFields)
  | { type: "mouseAction"; action: MouseOutput }
  | { type: "shortcutKeys"; modifiers: number[]; key: number; label: string }
  | { type: "disable" }
  | { type: "macro"; macroId: string; mode: MacroRepeatMode }
  | { type: "profileSwitch"; profileId: string | null; cycleNext: boolean }
  | { type: "multimedia"; action: MediaAction }
  | { type: "webBrowser"; action: BrowserAction }
  | { type: "webLink"; url: string }
  | { type: "email"; address: string }
  | { type: "calculator" }
  | { type: "myComputer" }
  | { type: "launchApp"; path: string; args: string }
  | { type: "systemAction"; action: SystemOutputAction }

export type MacroStep =
  | ({ type: "keyDown" | "keyUp" } & KeyFields)
  | { type: "mouseDown" | "mouseUp"; button: MouseButtonId }
  | { type: "delayMs"; ms: number }

export interface ChordOptions { dragThresholdPx: number; holdTimeoutMs: number }
export interface BindingRule { id: string; name: string; enabled: boolean; group: BindingGroup; trigger: InputTrigger; action: OutputAction; chordOptions: ChordOptions | null }
export interface Profile { id: string; name: string; bindings: BindingRule[] }
export interface MacroSequence { id: string; name: string; steps: MacroStep[] }
export type PerAppMode = { type: "disableApp" } | { type: "useProfile"; profileId: string }
export interface PerAppRule { id: string; appName: string; exePath: string; enabled: boolean; mode: PerAppMode }
export interface DpiConfig { stages: number[]; currentStageIndex: number; shiftSpeed: number }
export interface GeneralDpi {
  dpi: DpiConfig
  language: Language
  theme: Theme
  startupEnabled: boolean
  allowAppLaunch: boolean
  ignoreInjectedEvents: boolean
  autoCheckUpdates: boolean
}
export interface AppConfig extends GeneralDpi {
  version: number
  globalEnabled: boolean
  activeProfileId: string
  profiles: Profile[]
  macros: MacroSequence[]
  perAppRules: PerAppRule[]
}
export interface ExportBundle {
  version: number
  exportedAt: string
  groups: ExportGroup[]
  mouseRules?: BindingRule[]
  keyboardRules?: BindingRule[]
  comboRules?: BindingRule[]
  macros?: MacroSequence[]
  perAppRules?: PerAppRule[]
  generalDpi?: GeneralDpi
}
export interface ImportPreview { totalRules: number; macrosCount: number; perAppCount: number; hasGeneralDpi: boolean; dangerousRuleNames: string[]; blockedLeftDisableNames: string[] }
export interface CatalogEntry { label: string; trigger: InputTrigger | null; action: OutputAction | null }
export interface CatalogCategory { name: string; entries: CatalogEntry[]; subcategories: CatalogCategory[] }
export interface CatalogData { inputs: CatalogCategory[]; outputs: CatalogCategory[] }
export interface SystemStatus { isElevated: boolean; startupEnabled: boolean; globalEnabled: boolean }
export interface RunningAppInfo { appName: string; exePath: string }
export interface CaptureEvent { trigger: InputTrigger; timestampMs: number }
