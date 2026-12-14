import { StrictMode } from "react"
import { createRoot } from "react-dom/client"
import App from "@/App"
import { WorkspaceProvider } from "@/store/useWorkspace"
import "./index.css"

window.addEventListener("contextmenu", event => event.preventDefault())

const root = document.getElementById("root")
if (!root) throw new Error("Missing app root")
createRoot(root).render(<StrictMode><WorkspaceProvider><App /></WorkspaceProvider></StrictMode>)
