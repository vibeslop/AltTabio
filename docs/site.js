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

  $(".intro .install-link")?.addEventListener("click", (event) => {
    if (!event.defaultPrevented && !event.ctrlKey && !event.metaKey && !event.shiftKey && !event.altKey) {
      $(".download-note").classList.add("started");
    }
  });

  /* Let visitors inspect the command and copy it themselves. */
  $$(".cmd button[aria-controls]").forEach((button) => {
    const command = document.getElementById(button.getAttribute("aria-controls"));
    const hint = document.getElementById(button.getAttribute("aria-describedby"));
    const instruction = (state, prompt) => {
      const line = document.createElement("span");
      const shortcut = document.createElement("kbd");
      shortcut.textContent = /^(Mac|iP)/.test(navigator.platform) ? "Command+C" : "Ctrl+C";
      line.className = state;
      line.append(prompt, shortcut, " to copy it.");
      return line;
    };
    const ready = instruction("ready", "Select the command and press ");
    const selected = instruction("selected", "Command selected. Press ");
    const touch = matchMedia("(hover: none) and (pointer: coarse)");
    const describeSelection = () => {
      const selection = getSelection();
      const full = !selection.isCollapsed && selection.containsNode(command, true)
        && selection.toString() === command.textContent;
      const state = touch.matches ? "touch" : full ? "selected" : "ready";
      if (hint.dataset.state === state) return;
      hint.dataset.state = state;
      if (touch.matches) hint.textContent = "Touch and hold the command, then tap Copy.";
      else if (!ready.isConnected) hint.replaceChildren(ready, selected);
    };
    const select = () => getSelection().selectAllChildren(command);
    /* A second click on selected text can collapse the range after the click event. */
    command.addEventListener("click", () => requestAnimationFrame(() => {
      if (getSelection().isCollapsed) select();
    }));
    button.addEventListener("click", select);
    button.hidden = false;
    describeSelection();
    hint.setAttribute("role", "status");
    document.addEventListener("selectionchange", describeSelection);
    touch.addEventListener("change", describeSelection);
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

  /* The demo lists windows in most-recent order. */
  const desk = $(".desk");
  if (desk) {
    const panel = $(".sw", desk);
    const front = $(".desk-front", desk);
    const reopen = $(".reopen", desk);
    const status = $("#demo-status");
    const icons = ["web", "explorer", "notes", "mail", "photos", "music", "store"];
    const icon = (kind) => {
      return `<span class="app-icon" aria-hidden="true" style="background-position:${100 * icons.indexOf(kind) / (icons.length - 1)}% 50%"></span>`;
    };
    const names = { photos: "Photos", web: "Browser", mail: "Mail", notes: "Notes", music: "Music", explorer: "Files" };
    const nameOf = (item) => names[item.kind];
    const table = (rows) => `<table>${rows.map((r) => `<tr>${r.map((c) => `<td>${c}</td>`).join("")}</tr>`).join("")}</table>`;
    const mail = (pick, subject, from, text) => `<div class="side inbox">${[["Maya Chen", "Re: Friday dinner"], ["Casa Alfama", "Your stay is confirmed"], ["Lisbon Air", "Your booking LX4821"], ["Sam Ortiz", "Lunch Thursday?"], ["Rui Costa", "Photos from the trip"]].map(([n, s], i) => `<p${i === pick ? ' class="on"' : ""}><b>${n}</b>${s}</p>`).join("")}</div><div class="main"><h4>${subject}</h4><p class="meta">${from}</p>${text.map((t) => `<p>${t}</p>`).join("")}</div>`;
    const photo = (index) => `<i class="photo" style="background-position:${index * 100 / 16}% center"></i>`;
    const songs = (name, meta, rows) => `<div class="main"><div class="album-art">${photo(9)}</div><h3>${name}</h3><p class="meta">${meta}</p>${table(rows)}</div>`;
    const bodies = {
      "Beach weekend": `<div class="side tree"><p>Library</p><p class="on">Beach weekend</p><p>In the mountains</p><p>Summer travels</p><p>Favourites</p></div>
        <div class="main"><h3>Beach weekend</h3><div class="shots">${[12, 6, 10, 8, 13, 5, 9, 3].map(photo).join("")}</div></div>`,
      "Lisbon in three days": `<div class="post"><div class="masthead"><b>Atlas</b><span>Destinations　　 Travel guides　　 Journal</span></div>
        <div class="cover"><small>PORTUGAL</small><h3>Lisbon in three days</h3></div>
        <h4>Day one · The streets of Alfama</h4><p>Start at the river and follow the tram tracks uphill to the old town.</p></div>`,
      Downloads: `<div class="side tree"><p>Home</p><p>Desktop</p><p class="on">Downloads</p><p>Documents</p><p>Pictures</p></div>
        <div class="main"><h4>Downloads</h4>${table([["Boarding pass.pdf", "148 KB"], ["Hotel booking.pdf", "92 KB"], ["Tram routes.png", "1.2 MB"], ["Itinerary.txt", "3 KB"]])}</div>`,
      Inbox: mail(1, "Your stay is confirmed", "Casa Alfama · 09:12", ["Thank you for booking. Your flat is ready from 3 pm on 14 March.", "The keys are in the lock box by the door. We'll send the code the day before."]),
      "Packing for Lisbon": `<div class="main"><h3>Packing list</h3><ul class="check"><li class="done">Passport</li><li class="done">Charger and adapter</li><li>Sunglasses</li><li>Rain jacket</li><li>Book for the flight</li><li>Camera</li></ul></div>`,
      "Road trip": songs("Road trip", "18 songs · 1 hour 9 minutes", [["Open Road", "The Lanterns", "3:51"], ["Coastline", "Ana Vale", "4:12"], ["Twenty-Eight", "Tiago Sol Trio", "3:08"], ["Last Light", "Marta Reis", "4:40"]]),
    };
    const tasks = [
      { kind: "photos", title: "Beach weekend" },
      { kind: "web", title: "Lisbon in three days" },
      { kind: "mail", title: "Inbox" },
      { kind: "explorer", title: "Downloads" },
      { kind: "notes", title: "Packing for Lisbon" },
      { kind: "music", title: "Road trip" },
    ];
    let selected = 1;
    let open = true;
    const glyph = (path, fill = "none") => `<svg viewBox="0 0 24 24" fill="${fill}" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="${path}"/></svg>`;
    const search = glyph("M18 10a8 8 0 1 1-16 0 8 8 0 0 1 16 0ZM16 16l6 6");
    const wifi = glyph("M1 8Q12-1 23 8M5 12Q12 6 19 12M8 16Q12 13 16 16M11.8 20h.4");
    const battery = `<svg class="battery" viewBox="0 0 28 14"><rect x=".5" y=".5" width="24" height="13" rx="3" fill="none" stroke="currentColor" opacity=".65"/><rect x="2" y="2" width="19" height="10" rx="2" fill="currentColor"/><path d="M26 5q3 2 0 4" fill="currentColor"/></svg>`;
    const volume = glyph("M2 9h4l5-4v14l-5-4H2ZM15 8q4 4 0 8M18 5q7 7 0 14");
    const sketch = ({ kind, title }) => {
      const address = kind === "web" ? `<div class="address-bar">${glyph("M21 12H3m7-7-7 7 7 7")}${glyph("M20 10a8 8 0 1 0-1 7M20 4v6h-6")}<span>atlas.travel</span>•••</div>` : "";
      return `<div class="win pv-${kind}"><div class="win-bar"><i></i><i></i><i></i><b><span class="win-ic">${icon(kind)}</span>${title}</b></div>${address}<div class="win-body">${bodies[title]}</div></div>`;
    };

    const taskbar = $(".taskbar-host", desk);
    desk.classList.add("live");
    const paintDesktop = () => {
      const runningApps = new Set(tasks.map((task) => task.kind));
      const now = new Date();
      const time = now.toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });
      const items = ["explorer", "web", "store", "photos", "mail", "notes", "music"];
      taskbar.innerHTML = `<div class="taskbar">
        <div class="widgets"><span></span>21°C<br>Sunny</div>
        <div class="tb-apps"><span class="start"></span><span class="tb-search">${search}<span>Search</span></span><span class="task-view"></span>
        ${items.map((kind) => `<span class="${shown?.kind === kind ? "on" : runningApps.has(kind) ? "running" : "pinned"}">${icon(kind)}</span>`).join("")}</div>
        <div class="tb-tray">${glyph("M6 15l6-6 6 6")}${wifi}${volume}${battery}<span class="tb-clock">${time}<br>${now.toLocaleDateString()}</span></div></div>`;
    };
    const filter = document.createElement("div");
    filter.className = "sw-filter";
    filter.innerHTML = `${search}<input type="text" aria-label="Filter windows" autocomplete="off" spellcheck="false" tabindex="-1"><button type="button" tabindex="-1" aria-label="Clear search">×</button>`;
    const input = $("input", filter);
    const rows = () => {
      const query = input.value.trim().toLowerCase();
      return tasks.filter((task, i) =>
        [task.title, nameOf(task), String(i + 1)].some((text) => text.toLowerCase().includes(query))
      );
    };

    // Leave the desktop visible until the first switch.
    let shown = null;
    const paintFront = () => {
      if (tasks[0] === shown) return;
      shown = tasks[0];
      front.innerHTML = sketch(shown);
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
      moveHighlight($(".sw-list", panel), selected, index);
      selected = index;
      const task = rows()[index];
      $$(".row", panel).forEach((button, i) => button.setAttribute("aria-current", String(i === index)));
      $(".sw-well", panel).innerHTML = sketch(task);
      if (reveal) {
        revealRow();
        status.textContent = `${nameOf(task)}, ${task.title}`;
      }
    };
    const renderRows = () => {
      const list = rows();
      const items = list.map((task, i) => {
        return `<li><button class="row" type="button" tabindex="-1" data-row="${i}" aria-current="${i === selected}" aria-label="${nameOf(task)}, ${task.title}"><span class="ic">${icon(task.kind)}</span><span class="t">${task.title}</span></button></li>`;
      }).join("");
      const windows = $(".sw-list", panel);
      moveHighlight(windows, selected, selected);
      windows.innerHTML = items || '<li class="empty-results">No matching windows</li>';
      const chosen = list[selected];
      $(".sw-well", panel).innerHTML = chosen ? sketch(chosen) : "";
      revealRow();
    };
    panel.innerHTML = '<div class="sw-body"><ol class="sw-list" aria-label="Windows"></ol><div class="sw-well" aria-hidden="true"></div></div>';
    panel.append(filter);
    $(".sw-list", panel).addEventListener("scroll", updateScroll);
    const render = () => {
      filter.hidden = true;
      renderRows();
    };
    const focusPanel = () => panel.focus({ preventScroll: true });
    const searchWindows = () => {
      selected = 0;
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
    const choose = (index) => {
      const task = rows()[index];
      if (!task) return;
      tasks.splice(tasks.indexOf(task), 1);
      tasks.unshift(task);
      open = false;
      releaseKeys();
      input.value = "";
      desk.classList.add("closed", "switched");
      reopen.hidden = false;
      // The panel keeps its list while it fades out; it is redrawn when it opens again.
      paintFront();
      paintDesktop();
      status.textContent = `Switched to ${task.title} in ${nameOf(task)}.`;
      // Focus stays with the demo, so the next key brings the switcher back.
      focusPanel();
    };
    // Start on the previously used window.
    const show = () => {
      open = true;
      input.value = "";
      selected = 1;
      desk.classList.remove("closed", "switched");
      reopen.hidden = true;
      render();
      focusPanel();
    };
    const step = (key, reverse) => {
      const direction = reverse ? -1 : 1;
      const n = rows().length;
      if (!n) return;
      const next = key === "Home" ? 0 : key === "End" ? n - 1 : (selected + direction + n) % n;
      selectRow(next);
    };

    // Space stands in for Alt because Windows handles Alt+Tab before the browser.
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
      if (commit) choose(selected);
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
      if (!focused && !reopenKey && e.target !== document.body) return;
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
      const nativeTab = tab && e.altKey;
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
      const navigation = tab || key.startsWith("Arrow") || key === "Home" || key === "End";
      const typing = key.length === 1 && (!digit || input.value);
      if (!navigation && !digit && !typing && key !== "Enter") return;
      e.preventDefault();
      if (e.repeat && !navigation) return;
      const wasOpen = open;
      if (!open) show();
      if (!editing) focusPanel();
      light(key, true);
      if (nativeTab) held = "Alt";
      if (navigation) {
        cycling = !!held;
        const reverse = key === "ArrowLeft" || key === "ArrowUp" || (tab && e.shiftKey);
        if (wasOpen) step(key, reverse);
        else if (reverse) {
          selected = 0;
          step(key, true);
        }
      } else if (typing) {
        input.value += key;
        searchWindows();
      } else if (digit) choose(Number(key) - 1);
      else if (wasOpen) choose(selected);
    });
    desk.addEventListener("click", (event) => {
      if (open && !event.composedPath().includes(panel) && event.target !== reopen) cancel();
    });
    panel.addEventListener("click", (e) => {
      const row = e.target.closest("[data-row]");
      if (row) choose(Number(row.dataset.row));
    });
    // Pointing at a row selects it, as hovering does in the real panel.
    panel.addEventListener("pointermove", (e) => {
      const row = e.target.closest("[data-row]");
      if (!row || e.pointerType !== "mouse" || Number(row.dataset.row) === selected) return;
      selectRow(Number(row.dataset.row), false);
    });
    reopen.addEventListener("click", () => show());
    $$('a[href="#demo"]').forEach((link) => link.addEventListener("click", (event) => {
      if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      show();
    }));
    paintDesktop();
    render();
    new ResizeObserver(updateScroll).observe(panel);
  }
})();
