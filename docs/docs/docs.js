(() => {
  "use strict";
  const root = document.documentElement;
  /* The contents mark the topic at the top of the window. */
  const links = [...document.querySelectorAll(".toc a")];
  let frame = 0;
  const mark = () => {
    frame = 0;
    // At the very end, the last topic is current even when it is too short to reach the top.
    const atEnd = window.innerHeight + window.scrollY >= root.scrollHeight - 2;
    let current = atEnd ? links[links.length - 1] : links[0];
    if (!atEnd) {
      for (const link of links) {
        const section = document.getElementById(link.hash.slice(1));
        if (section && section.getBoundingClientRect().top <= 120) current = link;
      }
    }
    links.forEach((l) => (l === current ? l.setAttribute("aria-current", "location") : l.removeAttribute("aria-current")));
  };
  const queue = () => { if (!frame) frame = requestAnimationFrame(mark); };
  window.addEventListener("scroll", queue, { passive: true });
  window.addEventListener("resize", queue);
  mark();
})();
