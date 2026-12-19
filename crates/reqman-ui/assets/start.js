// Starts the page: its theme, so that it does not flash, then reqman-ui.
import init from "./reqman_ui.js"

const kept = localStorage.getItem("reqman-theme")
const system = matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light"
document.documentElement.dataset.theme = kept || system

init({module_or_path: "./reqman_ui_bg.wasm"}).catch(error => {
  document.getElementById("starting").textContent = `The editor does not start in this browser: ${error}`
})
