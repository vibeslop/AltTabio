(() => {
  "use strict";
  const $ = (selector, root = document) => root.querySelector(selector);
  const $$ = (selector, root = document) => [...root.querySelectorAll(selector)];
  const root = document.documentElement;
  const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");

  /* Theme: the stored choice, else the system appearance. */
  const themeBtn = $("#theme-btn");
  if (themeBtn) {
    const sync = () => {
      const dark = root.dataset.theme === "dark";
      $("use", themeBtn).setAttribute("href", dark ? "#i-sun" : "#i-moon");
      themeBtn.setAttribute("aria-label", dark ? "Use the light appearance" : "Use the dark appearance");
      if ($(".site-head")) $$('meta[name="theme-color"]').forEach((m) => {
        m.content = dark ? "#171716" : "#f8f8f6";
      });
    };
    sync();
    themeBtn.addEventListener("click", () => {
      const next = root.dataset.theme === "dark" ? "light" : "dark";
      try { localStorage.setItem("alttabio-theme", next); } catch (e) {}
      root.dataset.theme = next;
      sync();
    });
  }

  /* Copy buttons */
  $$("[data-copy]").forEach((button) => {
    const source = document.getElementById(button.dataset.copy);
    const status = $(".copy-status", button.closest(".cmd"));
    const label = button.getAttribute("aria-label");
    let timer = 0;
    button.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(source.textContent.trim());
      } catch (e) {
        const range = document.createRange();
        range.selectNodeContents(source);
        getSelection().removeAllRanges();
        getSelection().addRange(range);
        return;
      }
      button.setAttribute("data-copied", "");
      button.setAttribute("aria-label", "Copied");
      if (status) status.textContent = "Copied to the clipboard";
      clearTimeout(timer);
      timer = setTimeout(() => {
        button.removeAttribute("data-copied");
        button.setAttribute("aria-label", label);
        if (status) status.textContent = "";
      }, 1800);
    });
  });

  const followFragment = () => {
    const target = document.getElementById(location.hash.slice(1));
    if (target instanceof HTMLDetailsElement) target.open = true;
    if (target?.id === "demo") $(".sw", target).focus({ preventScroll: true });
  };
  window.addEventListener("hashchange", followFragment);
  followFragment();

  /* A link to a section of this page jumps at once; where the browser can, the jump cross-fades.
     The browser still follows the link itself, so history, :target and focus behave as usual. */
  if (document.startViewTransition) {
    document.addEventListener("click", (e) => {
      if (reducedMotion.matches) return;
      const link = e.target.closest('a[href^="#"]');
      if (!link || e.defaultPrevented || e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
      const target = link.hash.length > 1 && document.getElementById(decodeURIComponent(link.hash.slice(1)));
      if (!target) return;
      e.preventDefault();
      document.startViewTransition(() => {
        if (location.hash === link.hash) {
          followFragment();
          target.scrollIntoView();
        } else location.hash = link.hash;
      });
    });
  }

  /* The switcher demo. Apps and windows are kept in most-recent order, as the real switcher
     keeps them; switching moves the chosen window to the front of both. */
  const desk = $(".desk");
  if (desk) {
    const panel = $(".sw", desk);
    const front = $(".desk-front", desk);
    const reopen = $(".reopen", desk);
    const status = $("#demo-status");
    let mode = root.dataset.demo;
    const icons = {
      mac: ["store", "video", "files", "mail", "maps", "messages", "music", "notes", "photos", "reminders", "web", "settings", "trash"],
      windows: ["web", "explorer", "notes", "mail", "photos", "music", "store"],
    };
    const icon = (kind) => {
      const sheet = icons[mode];
      return `<span class="app-icon" aria-hidden="true" style="background-position:${100 * sheet.indexOf(kind) / (sheet.length - 1)}% 50%"></span>`;
    };
    const names = { photos: "Photos", web: "Browser", mail: "Mail", notes: "Notes", music: "Music", explorer: "Files" };
    const nameOf = (a) => names[a.kind];
    const page = (inner) => `<div class="main">${inner}</div>`;
    const table = (rows) => `<table>${rows.map((r) => `<tr>${r.map((c) => `<td>${c}</td>`).join("")}</tr>`).join("")}</table>`;
    const mail = (pick, subject, from, text) => `<div class="side inbox">${[["Maya Chen", "Re: Friday dinner"], ["Casa Alfama", "Your stay is confirmed"], ["Lisbon Air", "Your booking LX4821"], ["Sam Ortiz", "Lunch Thursday?"], ["Rui Costa", "Photos from the trip"]].map(([n, s], i) => `<p${i === pick ? ' class="on"' : ""}><b>${n}</b>${s}</p>`).join("")}</div><div class="main"><h4>${subject}</h4><p class="meta">${from}</p>${text.map((t) => `<p>${t}</p>`).join("")}</div>`;
    const albums = {
      "Beach weekend": [12, 6, 10, 8, 13, 5, 9, 3],
      "In the mountains": [1, 4, 0, 7, 2, 3, 9, 5],
      "Summer travels": [14, 9, 16, 11, 6, 12, 5, 7],
      Favourites: [7, 14, 3, 12, 16, 5, 2, 10],
    };
    const photo = (index) => `<i class="photo" style="background-position:${index * 100 / 16}% center"></i>`;
    const album = (title) => `<div class="side tree">${["Library", ...Object.keys(albums)].map((a) => `<p class="${a === title ? 'on' : ''}">${a}</p>`).join("")}</div>
      <div class="main"><h3>${title}</h3><div class="shots">${albums[title].map(photo).join("")}</div></div>`;
    const songs = (name, meta, rows) => `<div class="main"><div class="album-art">${photo(name === "Morning" ? 3 : 9)}</div><h3>${name}</h3><p class="meta">${meta}</p>${table(rows)}</div>`;
    const bodies = {
      ...Object.fromEntries(Object.keys(albums).map((title) => [title, album(title)])),
      "Lisbon in three days": `<div class="post"><div class="masthead"><b>Atlas</b><span>Destinations　　 Travel guides　　 Journal</span></div>
        <div class="cover"><small>PORTUGAL</small><h3>Lisbon in three days</h3></div>
        <h4>Day one · The streets of Alfama</h4><p>Start at the river and follow the tram tracks uphill to the old town.</p></div>`,
      "Flights to Lisbon": page(`<h3>London → Lisbon</h3><p class="meta">Fri 14 Mar · 1 adult</p>${table([["07:40", "10:25", "Direct", "€89"], ["11:15", "14:05", "Direct", "€104"], ["16:50", "19:35", "Direct", "€76"], ["19:20", "23:40", "1 stop", "€61"]])}`),
      "Recipe: green curry": page(`${photo(15)}<h3>Thai green curry</h3><p class="meta">35 minutes · serves 4</p><ul><li>3 tbsp green curry paste</li><li>400 ml coconut milk</li><li>500 g chicken thighs</li><li>1 handful Thai basil</li><li>2 tsp fish sauce</li></ul>`),
      "Train times to Sintra": page(`<h3>Rossio → Sintra</h3><p class="meta">Every 20 minutes · 40 min</p>${table([["09:11", "09:51", "Platform 3"], ["09:31", "10:11", "Platform 1"], ["09:51", "10:31", "Platform 3"], ["10:11", "10:51", "Platform 2"]])}`),
      "Casa Alfama — booking": page(`${photo(14)}<h3>Casa Alfama</h3><p class="meta">14–18 Mar · 4 nights · ★ 4.9</p><p>A bright two-room flat over the river, five minutes from the tram 28 stop.</p><p class="meta">Free cancellation until 7 Mar</p>`),
      "Weather this week": page(`<h3>Lisbon</h3><p class="meta">This week</p>${table([["Friday", "Sunny", "19°"], ["Saturday", "Sunny", "21°"], ["Sunday", "Some cloud", "18°"], ["Monday", "Showers", "16°"]])}`),
      Downloads: `<div class="side tree"><p>Home</p><p>Desktop</p><p class="on">Downloads</p><p>Documents</p><p>Pictures</p></div>
        <div class="main"><h4>Downloads</h4>${table([["Boarding pass.pdf", "148 KB"], ["Hotel booking.pdf", "92 KB"], ["Tram routes.png", "1.2 MB"], ["Itinerary.txt", "3 KB"]])}</div>`,
      Inbox: mail(1, "Your stay is confirmed", "Casa Alfama · 09:12", ["Thank you for booking. Your flat is ready from 3 pm on 14 March.", "The keys are in the lock box by the door. We'll send the code the day before."]),
      "Re: Friday dinner": mail(0, "Re: Friday dinner", "Maya Chen · 08:47", ["Sounds good. I'll book the table for eight, at half past seven.", "Can you bring the photos from the trip?"]),
      "Packing for Lisbon": `<div class="main"><h3>Packing list</h3><ul class="check"><li class="done">Passport</li><li class="done">Charger and adapter</li><li>Sunglasses</li><li>Rain jacket</li><li>Book for the flight</li><li>Camera</li></ul></div>`,
      "Gift ideas": `<div class="main"><h3>Gift ideas</h3><ul><li>A book of Lisbon photographs</li><li>An olive-wood board</li><li>Concert tickets</li></ul></div>`,
      Morning: songs("Morning", "12 songs · 46 minutes", [["Slow Tide", "Marta Reis", "3:42"], ["Paper Boats", "The Lanterns", "4:05"], ["Azulejo", "Tiago Sol Trio", "2:58"], ["Window Seat", "Ana Vale", "3:27"]]),
      "Road trip": songs("Road trip", "18 songs · 1 hour 9 minutes", [["Open Road", "The Lanterns", "3:51"], ["Coastline", "Ana Vale", "4:12"], ["Twenty-Eight", "Tiago Sol Trio", "3:08"], ["Last Light", "Marta Reis", "4:40"]]),
    };
    const macApps = [
      { kind: "photos",
        windows: Object.keys(albums).map((t) => ({ t, s: t === "Favourites" ? "Other desktop" : "" })) },
      { kind: "web",
        windows: [{ t: "Lisbon in three days" }, { t: "Flights to Lisbon" }, { t: "Recipe: green curry", s: "Minimized" }, { t: "Train times to Sintra" }, { t: "Casa Alfama — booking" }, { t: "Weather this week" }] },
      { kind: "mail",
        windows: [{ t: "Inbox" }, { t: "Re: Friday dinner" }] },
      { kind: "notes",
        windows: [{ t: "Packing for Lisbon" }, { t: "Gift ideas", s: "Hidden" }] },
      { kind: "music",
        windows: [{ t: "Morning" }, { t: "Road trip" }] },
    ];
    const windowsApps = [
      { kind: "photos", windows: [{ t: "Beach weekend" }] },
      { kind: "web", windows: [{ t: "Lisbon in three days" }] },
      { kind: "mail", windows: [{ t: "Inbox" }] },
      { kind: "explorer", windows: [{ t: "Downloads" }] },
      { kind: "notes", windows: [{ t: "Packing for Lisbon" }] },
      { kind: "music", windows: [{ t: "Road trip" }] },
    ];
    let apps = mode === "mac" ? macApps : windowsApps;
    let app = 1;
    let win = 0;
    let flat = 1;
    let open = true;
    const glyph = (path, fill = "none") => `<svg viewBox="0 0 24 24" fill="${fill}" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="${path}"/></svg>`;
    const search = glyph("M18 10a8 8 0 1 1-16 0 8 8 0 0 1 16 0ZM16 16l6 6");
    const wifi = glyph("M1 8Q12-1 23 8M5 12Q12 6 19 12M8 16Q12 13 16 16M11.8 20h.4");
    const battery = `<svg class="battery" viewBox="0 0 28 14"><rect x=".5" y=".5" width="24" height="13" rx="3" fill="none" stroke="currentColor" opacity=".65"/><rect x="2" y="2" width="19" height="10" rx="2" fill="currentColor"/><path d="M26 5q3 2 0 4" fill="currentColor"/></svg>`;
    const controls = `<svg viewBox="0 0 24 24" fill="currentColor"><path fill-rule="evenodd" d="M6 2h12a4.5 4.5 0 1 1 0 9H6a4.5 4.5 0 1 1 0-9Zm0 2a2.5 2.5 0 1 0 .01 5A2.5 2.5 0 0 0 6 4ZM6 13h12a4.5 4.5 0 1 1 0 9H6a4.5 4.5 0 1 1 0-9Zm12 2a2.5 2.5 0 1 0 .01 5A2.5 2.5 0 0 0 18 15Z"/></svg>`;
    const desktopMenu = glyph("M4 3H20Q22 3 22 5V15Q22 17 20 17H4Q2 17 2 15V5Q2 3 4 3ZM12 17V21M7 21H17");
    const volume = glyph("M2 9h4l5-4v14l-5-4H2ZM15 8q4 4 0 8M18 5q7 7 0 14");
    const sketch = (a, w) => {
      const web = a.kind === "web";
      const title = web && mode === "mac" && w.t === "Lisbon in three days" ? "atlas.travel" : w.t;
      const address = web && mode === "windows" ? `<div class="address-bar">${glyph("M21 12H3m7-7-7 7 7 7")}${glyph("M20 10a8 8 0 1 0-1 7M20 4v6h-6")}<span>${w.t === "Lisbon in three days" ? "atlas.travel" : w.t}</span>•••</div>` : "";
      const tools = web ? `<span class="browser-tools">${glyph("M10 5l-7 7 7 7M16 5l7 7-7 7")}</span>` : "";
      return `<div class="win pv-${a.kind}"><div class="win-bar"><i></i><i></i><i></i>${tools}<b><span class="win-ic">${icon(a.kind)}</span>${title}</b></div>${address}<div class="win-body">${bodies[w.t]}</div></div>`;
    };

    // The desktop around the panel: the menu bar and Dock on a Mac, the taskbar on Windows.
    // The Dock and taskbar keep one order; the menu bar names the app in front.
    const osTop = $(".os-top", desk);
    const osBottom = $(".os-bottom", desk);
    desk.classList.add("live");
    const pinned = ["files", "web", "messages", "mail", "maps", "photos", "video", "notes", "reminders", "music", "store", "settings", "trash"];
    const paintDesktop = () => {
      const runningApps = new Set(apps.map((a) => a.kind));
      const now = new Date();
      const time = now.toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });
      if (mode === "mac") {
        const day = now.toLocaleDateString([], { weekday: "short", day: "numeric", month: "short" });
        const active = shown ? nameOf(apps[0]) : "Desktop";
        const menus = ["File", "Edit", "View", ...(!shown ? ["Go"] : []), "Window", "Help"];
        osTop.innerHTML = `<div class="menubar">${desktopMenu}<b>${active}</b>${menus.map((m) => `<span>${m}</span>`).join("")}
          <div class="status"><svg viewBox="0 0 25 16"><use href="#mark"/></svg>${battery}${wifi}${search}${controls}<span>${day}&ensp;${time}</span></div></div>`;
        osBottom.innerHTML = `<div class="dock">${pinned.map((kind) => {
          const running = kind === "files" || runningApps.has(kind);
          return `<span class="${running ? "running" : "pinned"}">${icon(kind)}</span>`;
        }).join("")}</div>`;
      } else {
        osTop.innerHTML = "";
        const items = ["explorer", "web", "store", "photos", "mail", "notes", "music"];
        osBottom.innerHTML = `<div class="taskbar">
          <div class="widgets"><span></span>21°C<br>Sunny</div>
          <div class="tb-apps"><span class="start"></span><span class="tb-search">${search}<span>Search</span></span><span class="task-view"></span>
          ${items.map((kind) => `<span class="${shown && apps[0].kind === kind ? "on" : runningApps.has(kind) ? "running" : "pinned"}">${icon(kind)}</span>`).join("")}</div>
          <div class="tb-tray">${glyph("M6 15l6-6 6 6")}${wifi}${volume}${battery}<span class="tb-clock">${time}<br>${now.toLocaleDateString()}</span></div></div>`;
      }
    };
    const filter = document.createElement("div");
    filter.className = "sw-filter";
    filter.innerHTML = `${search}<input type="text" aria-label="Filter windows" autocomplete="off" spellcheck="false" tabindex="-1"><button type="button" tabindex="-1" aria-label="Clear search">×</button>`;
    const input = $("input", filter);
    const rows = () => {
      if (mode === "mac") return apps[app].windows.map((w, wi) => ({ a: apps[app], ai: app, w, wi }));
      const query = input.value.trim().toLowerCase();
      return windowsApps.flatMap((a, i) => {
        const [w] = a.windows;
        const match = [w.t, nameOf(a), String(i + 1)].some((text) => text.toLowerCase().includes(query));
        return match ? [{ a, ai: i, w, wi: 0 }] : [];
      });
    };
    const picked = () => (mode === "mac" ? win : flat);

    // Leave the desktop visible until the first switch.
    let shown = null;
    const paintFront = () => {
      const top = apps[0].windows[0];
      if (top === shown) return;
      shown = top;
      front.innerHTML = sketch(apps[0], top);
    };
    const updateScroll = () => {
      const list = $(".sw-list", panel);
      panel.classList.toggle("more-above", list.scrollTop > 1);
      panel.classList.toggle("more-below", list.scrollHeight - list.clientHeight - list.scrollTop > 1);
    };
    const revealRow = () => {
      const list = $(".sw-list", panel);
      const row = $('[aria-current="true"]', list);
      if (row) {
        const box = list.getBoundingClientRect();
        const item = row.getBoundingClientRect();
        if (item.top < box.top) list.scrollTop -= box.top - item.top;
        else if (item.bottom > box.bottom) list.scrollTop += item.bottom - box.bottom;
      }
      updateScroll();
    };
    // Keep movement local. A wrap or direct jump should never sweep through other choices.
    const moveHighlight = (container, from, to) => {
      container.classList.toggle("adjacent", Math.abs(from - to) === 1);
      container.style.setProperty("--slot", to);
    };
    const selectRow = (index, reveal = true) => {
      moveHighlight($(".sw-list", panel), picked(), index);
      if (mode === "mac") win = index;
      else flat = index;
      const { a, w } = rows()[index];
      $$(".row", panel).forEach((button, i) => button.setAttribute("aria-current", String(i === index)));
      $(".sw-well", panel).innerHTML = sketch(a, w);
      if (reveal) {
        revealRow();
        status.textContent = `${nameOf(a)}, ${w.t}`;
      }
    };
    const renderRows = () => {
      const list = rows();
      const pick = picked();
      const items = list.map(({ a, w }, i) => {
        const label = mode === "mac" ? `<span class="n">${i + 1}</span>` : `<span class="ic">${icon(a.kind)}</span>`;
        const state = mode === "mac" && w.s ? `<span class="s">${w.s}</span>` : "";
        return `<li><button class="row" type="button" tabindex="-1" data-row="${i}" aria-current="${i === pick}" aria-label="${nameOf(a)}, ${w.t}">${label}<span class="t">${w.t}</span>${state}</button></li>`;
      }).join("");
      const windows = $(".sw-list", panel);
      moveHighlight(windows, pick, pick);
      windows.innerHTML = items || '<li class="empty-results">No matching windows</li>';
      const chosen = list[pick];
      $(".sw-well", panel).innerHTML = chosen ? sketch(chosen.a, chosen.w) : "";
      revealRow();
    };
    const render = () => {
      const strip = apps.map((a, ai) => `<button class="tile" type="button" tabindex="-1" data-app="${ai}" aria-pressed="${ai === app}" aria-label="${nameOf(a)}">${icon(a.kind)}</button>`).join("");
      panel.innerHTML = `<div class="sw-strip">${strip}</div><div class="sw-name"><span>${nameOf(apps[app])}</span></div><div class="sw-body"><ol class="sw-list" aria-label="Windows"></ol><div class="sw-well" aria-hidden="true"></div></div>`;
      moveHighlight($(".sw-strip", panel), app, app);
      if (mode === "windows") {
        filter.hidden = true;
        panel.append(filter);
        $(".sw-list", panel).addEventListener("scroll", updateScroll);
      }
      renderRows();
    };
    const selectApp = (index, windowIndex) => {
      moveHighlight($(".sw-strip", panel), app, index);
      app = index;
      win = windowIndex;
      $$(".tile", panel).forEach((button, i) => button.setAttribute("aria-pressed", String(i === app)));
      $(".sw-name span", panel).textContent = nameOf(apps[app]);
      renderRows();
      status.textContent = `${nameOf(apps[app])}, ${rows()[win].w.t}`;
    };
    const focusPanel = () => panel.focus({ preventScroll: true });
    const searchWindows = () => {
      flat = 0;
      filter.hidden = !input.value;
      renderRows();
      if (filter.hidden) focusPanel();
      else input.focus({ preventScroll: true });
      status.textContent = `${rows().length} matching windows`;
    };
    input.addEventListener("input", searchWindows);
    $("button", filter).addEventListener("click", () => {
      input.value = "";
      searchWindows();
    });
    const syncPlatform = () => {
      desk.dataset.mode = mode;
      paintDesktop();
      $$("[data-os-pick]").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.osPick === mode)));
    };

    // A switch: the window goes to the front of its app, and the app to the front of the list.
    const go = (ai, wi) => {
      const [a] = apps.splice(ai, 1);
      const [w] = a.windows.splice(wi, 1);
      w.s = "";
      a.windows.unshift(w);
      apps.unshift(a);
      open = false;
      releaseKeys();
      input.value = "";
      desk.classList.add("closed", "switched");
      reopen.hidden = false;
      // The panel keeps its list while it fades out; it is redrawn when it opens again.
      paintFront();
      paintDesktop();
      status.textContent = `Switched to ${w.t} in ${nameOf(a)}.`;
      // Focus stays with the demo, so the next key brings the switcher back.
      focusPanel();
    };
    // It opens where the system switcher does: on the app or window used before this one.
    const show = (focus = true) => {
      open = true;
      input.value = "";
      app = 1;
      win = 0;
      flat = 1;
      desk.classList.remove("closed", "switched");
      reopen.hidden = true;
      render();
      if (focus) focusPanel();
    };
    const choose = (i) => {
      const r = rows()[i];
      if (r) go(r.ai, r.wi);
    };
    const step = (key, reverse) => {
      const direction = reverse ? -1 : 1;
      if (mode === "mac" && ["Tab", "ArrowLeft", "ArrowRight", "`"].includes(key)) {
        const next = (app + direction + apps.length) % apps.length;
        selectApp(next, next === 0 && apps[0].windows.length > 1 ? 1 : 0);
        return;
      }
      const n = rows().length;
      if (!n) return;
      const next = key === "Home" ? 0 : key === "End" ? n - 1 : (picked() + direction + n) % n;
      selectRow(next);
    };

    // Space stands in for the modifier because the OS usually owns Alt/Command + Tab.
    const keycaps = $$("#demo-keys [data-key]");
    const light = (key, down) => keycaps.find((k) => k.dataset.key === key)?.classList.toggle("down", down);
    let held = "";
    let cycling = false;
    const releaseKeys = () => {
      held = "";
      cycling = false;
      keycaps.forEach((k) => k.classList.remove("down"));
    };
    const cancel = () => {
      releaseKeys();
      open = false;
      input.value = "";
      desk.classList.add("closed");
      reopen.hidden = false;
      reopen.focus({ preventScroll: true });
      status.textContent = "Switcher closed. Tab moves through the page.";
    };
    const inView = () => {
      const r = desk.getBoundingClientRect();
      return Math.min(r.bottom, innerHeight) - Math.max(r.top, 0) > r.height / 2;
    };
    window.addEventListener("blur", releaseKeys);
    document.addEventListener("keyup", (e) => {
      light(e.key, false);
      if (e.key !== held) return;
      const commit = cycling && open && !input.value && inView() && panel.contains(document.activeElement);
      releaseKeys();
      if (commit) choose(picked());
    });
    document.addEventListener("keydown", (e) => {
      if (e.defaultPrevented || e.isComposing || !inView()) return;
      if (e.ctrlKey) {
        if (e.target === input && e.key === "a") {
          e.preventDefault();
          input.select();
        }
        return;
      }
      const key = e.key;
      const editing = e.target === input;
      const focused = panel.contains(e.target);
      const reopenKey = e.target === reopen;
      if (!focused && !reopenKey && e.target !== document.body && !e.target.closest("#demo [data-os-pick]")) return;
      if (reopenKey && key === " ") {
        if (!e.repeat) {
          held = key;
          light(key, true);
        }
        return;
      }
      if (e.target !== document.body && !focused && !held && ["Tab", " ", "Enter"].includes(key)) return;
      const tab = key === "Tab";
      const digit = /^[1-9]$/.test(key);
      const nativeTab = tab && (e.altKey || (mode === "mac" && e.metaKey));
      if ((e.metaKey || e.altKey) && !nativeTab) return;
      if (editing && !["ArrowDown", "ArrowUp", "Tab", "Escape", "Enter"].includes(key)) return;
      if (key === "Escape") {
        e.preventDefault();
        cancel();
        return;
      }
      if (key === " ") {
        e.preventDefault();
        if (!e.repeat) {
          held = key;
          light(key, true);
          focusPanel();
        }
        return;
      }
      const navigation = tab || key.startsWith("Arrow") ||
        (mode === "mac" ? key === "`" : key === "Home" || key === "End");
      const typing = mode === "windows" && key.length === 1 && (!digit || input.value);
      if (!navigation && !digit && !typing && key !== "Enter") return;
      e.preventDefault();
      if (e.repeat && !navigation) return;
      const wasOpen = open;
      if (!open) show();
      if (!editing) focusPanel();
      light(key, true);
      if (nativeTab) held = e.metaKey ? "Meta" : "Alt";
      if (navigation) {
        cycling = !!held;
        const reverse = key === "ArrowLeft" || key === "ArrowUp" || key === "`" || (tab && e.shiftKey);
        if (wasOpen) step(key, reverse);
        else if (reverse) {
          if (mode === "mac") app = 0;
          else flat = 0;
          step(key, true);
        }
      } else if (typing) {
        input.value += key;
        searchWindows();
      } else if (digit) choose(Number(key) - 1);
      else if (wasOpen) choose(picked());
    });
    desk.addEventListener("click", (event) => {
      if (open && !event.composedPath().includes(panel) && event.target !== reopen) cancel();
    });
    panel.addEventListener("click", (e) => {
      const tile = e.target.closest("[data-app]");
      const row = e.target.closest("[data-row]");
      if (tile) {
        selectApp(Number(tile.dataset.app), 0);
        focusPanel();
      } else if (row) choose(Number(row.dataset.row));
    });
    // Pointing at a row selects it, as hovering does in the real panel.
    panel.addEventListener("pointermove", (e) => {
      const row = e.target.closest("[data-row]");
      if (!row || e.pointerType !== "mouse" || Number(row.dataset.row) === picked()) return;
      selectRow(Number(row.dataset.row), false);
    });
    reopen.addEventListener("click", () => show());
    $$("[data-os-pick]").forEach((button) => button.addEventListener("click", () => {
      releaseKeys();
      const focus = !!button.closest("#demo");
      if (mode === button.dataset.osPick) {
        if (focus && !open) show();
        else if (focus) focusPanel();
        return;
      }
      shown = null;
      front.replaceChildren();
      mode = button.dataset.osPick;
      apps = mode === "mac" ? macApps : windowsApps;
      root.dataset.demo = mode;
      syncPlatform();
      show(focus);
    }));
    $$('a[href="#demo"]').forEach((link) => link.addEventListener("click", (event) => {
      if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      show();
    }));
    syncPlatform();
    render();
    new ResizeObserver(updateScroll).observe(panel);
  }
})();
