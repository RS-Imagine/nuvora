const id = await dioxus.recv();
const dialog = document.getElementById(id);
if (dialog instanceof HTMLDialogElement && !dialog.open) {
  if (!dialog.hasAttribute("data-nv-dialog-ready")) bindDialog(dialog);
  dialog.showModal();
}

function bindDialog(dialog) {
  dialog.dataset.nvDialogReady = "";
  const handle = dialog.querySelector(".nv-sheet-handle");
  if (handle) bindSnapSheet(dialog, handle);
  dialog.addEventListener("keydown", (event) => {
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
  });
}

function bindSnapSheet(dialog, handle) {
  let drag;
  let dragged = false;
  const clearDrag = () => {
    drag = undefined;
    delete dialog.dataset.dragging;
    dialog.style.removeProperty("--nv-sheet-drag-size");
  };
  const snap = (expanded) => {
    dialog.classList.toggle("nv-expanded", expanded);
    dialog.classList.toggle("nv-snapped", !expanded);
    handle.setAttribute("aria-expanded", String(expanded));
  };
  handle.addEventListener("click", (event) => {
    if (!event.detail || !dragged) snap(!dialog.classList.contains("nv-expanded"));
    dragged = false;
  });
  handle.addEventListener("pointerdown", (event) => {
    if (!event.isPrimary || event.button !== 0) return;
    dragged = false;
    drag = {id: event.pointerId, y: event.clientY, height: dialog.offsetHeight};
    handle.setPointerCapture(event.pointerId);
  });
  handle.addEventListener("pointermove", (event) => {
    if (event.pointerId !== drag?.id) return;
    const distance = drag.y - event.clientY;
    if (!dragged && Math.abs(distance) < 6) return;
    dragged = true;
    dialog.dataset.dragging = "";
    dialog.style.setProperty("--nv-sheet-drag-size", `${drag.height + distance}px`);
  });
  handle.addEventListener("pointerup", (event) => {
    if (event.pointerId !== drag?.id) return;
    const distance = drag.y - event.clientY;
    if (dragged && Math.abs(distance) >= 30) snap(distance > 0);
    clearDrag();
  });
  for (const eventName of ["pointercancel", "lostpointercapture"]) {
    handle.addEventListener(eventName, (event) => {
      if (event.pointerId === drag?.id) clearDrag();
    });
  }
  dialog.addEventListener("close", () => {
    if (drag) clearDrag();
  });
}
