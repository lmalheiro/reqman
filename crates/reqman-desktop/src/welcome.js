// Each button holds what the client is asked, as the editor's page asks it from
// its menu of the project.
for (const button of document.querySelectorAll("button")) {
  button.addEventListener("click", () => window.ipc.postMessage(button.value));
}
