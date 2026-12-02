const id = await dioxus.recv();
const dialog = document.getElementById(id);
if (dialog instanceof HTMLDialogElement && !dialog.open) {
  const wrap = (event) => {
    if (event.key !== "Tab") return;
    const stops = Array.from(dialog.querySelectorAll(
      "a[href], button, input, select, textarea, summary, [tabindex]"
    )).filter(element => (
      element.tabIndex >= 0 && !element.matches(":disabled") && element.getClientRects().length > 0
    ));
    const first = stops[0];
    const last = stops.at(-1);
    if (!first) return;
    if (event.shiftKey && document.activeElement === first) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault();
      first.focus();
    }
  };
  dialog.addEventListener("keydown", wrap);
  dialog.addEventListener("close", () => dialog.removeEventListener("keydown", wrap), {once: true});
  dialog.showModal();
}
