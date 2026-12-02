(() => {
  const root = document.documentElement;
  const read = (key, fallback) => {
    try { return localStorage.getItem(`nuvora.reader.${key}`) ?? fallback; }
    catch { return fallback; }
  };
  const write = (key, value) => {
    try { localStorage.setItem(`nuvora.reader.${key}`, value); }
    catch { /* Preferences still apply for this page. */ }
  };
  const choose = (value, allowed, fallback) => allowed.includes(value) ? value : fallback;
  root.dataset.theme = choose(read("theme", root.dataset.defaultTheme), ["system", "light", "dark"], "system");
  root.dataset.readingFont = choose(read("font", "serif"), ["serif", "sans"], "serif");
  root.dataset.readingSize = choose(read("size", "regular"), ["regular", "large"], "regular");
  root.dataset.transparency = read("transparency", "auto") === "solid" ? "solid" : "auto";

  root.dataset.readerEntrance = "";
  window.addEventListener("pagereveal", ({viewTransition}) => {
    if (!viewTransition) return;
    delete root.dataset.readerEntrance;
    const activation = window.navigation?.activation;
    if (activation?.navigationType === "traverse" && activation.from?.index > activation.entry.index) {
      viewTransition.types?.add("reader-back");
    }
  });
  window.addEventListener("pagehide", () => { delete root.dataset.readerEntrance; });

  document.addEventListener("DOMContentLoaded", () => {
    for (const [key, property] of [["theme", "theme"], ["font", "readingFont"], ["size", "readingSize"]]) {
      const select = document.getElementById(`reader-${key}`);
      if (!select) continue;
      select.value = root.dataset[property];
      select.addEventListener("change", () => {
        root.dataset[property] = select.value;
        write(key, select.value);
      });
    }
    const solid = document.getElementById("reader-solid");
    if (solid) {
      solid.checked = root.dataset.transparency === "solid";
      solid.addEventListener("change", () => {
        root.dataset.transparency = solid.checked ? "solid" : "auto";
        write("transparency", root.dataset.transparency);
      });
    }
    const preferences = document.querySelector(".reader-preferences");
    if (preferences) {
      preferences.addEventListener("keydown", (event) => {
        if (event.key !== "Escape" || !preferences.open) return;
        preferences.open = false;
        preferences.querySelector("summary")?.focus();
      });
      document.addEventListener("pointerdown", (event) => {
        if (preferences.open && !preferences.contains(event.target)) preferences.open = false;
      });
    }

    const form = document.getElementById("reader-search");
    if (!form) return;
    const query = document.getElementById("search-query");
    const results = document.getElementById("search-results");
    const status = document.getElementById("search-status");
    let index;
    let request = 0;
    async function search() {
      const sequence = ++request;
      results.replaceChildren();
      const value = query.value.trim().slice(0, 180);
      if (!value) {
        status.textContent = "Enter a title, tag, or phrase.";
        return;
      }
      status.textContent = "Searching…";
      try {
        index ??= fetch("/search.json").then(response => {
          if (!response.ok) throw new Error("Search index unavailable");
          return response.json();
        }).catch(error => { index = undefined; throw error; });
        const rows = await index;
        if (sequence !== request) return;
        const terms = value.toLocaleLowerCase().split(/\s+/);
        const matches = rows.filter(row => {
          const text = [row.title, row.summary, row.text, ...row.tags].join(" ").toLocaleLowerCase();
          return terms.every(term => text.includes(term));
        });
        const visible = matches.slice(0, 50);
        status.textContent = visible.length ? `${visible.length} ${visible.length === 1 ? "result" : "results"}` : "No matching articles.";
        for (const row of visible) {
          if (!/^\/post\/[A-Za-z0-9][A-Za-z0-9_-]{0,99}\/$/.test(row.url)) continue;
          const entry = document.createElement("li");
          const link = document.createElement("a");
          link.href = row.url;
          link.textContent = row.title;
          const summary = document.createElement("p");
          summary.textContent = row.summary || row.date;
          entry.append(link, summary);
          results.append(entry);
        }
      } catch {
        if (sequence === request) status.textContent = "Search is unavailable. Try again or browse the archive.";
      }
    }
    query.value = (new URLSearchParams(location.search).get("q") ?? "").slice(0, 180);
    if (query.value) void search();
    form.addEventListener("submit", (event) => {
      event.preventDefault();
      const url = new URL(location.href);
      url.searchParams.set("q", query.value.trim().slice(0, 180));
      history.replaceState(null, "", url);
      void search();
    });
  });
})();
