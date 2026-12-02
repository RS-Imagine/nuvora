(() => {
  try {
    const mode = localStorage.getItem("nuvora.studio.mode");
    if (["light", "dark", "system"].includes(mode)) document.documentElement.dataset.theme = mode;
    if (localStorage.getItem("nuvora.studio.transparency") === "solid") document.documentElement.dataset.transparency = "solid";
  } catch { /* Use system preferences when storage is unavailable. */ }
})();
