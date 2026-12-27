// Progressive enhancement for the docs site: theme, copy buttons, heading anchors,
// TOC scrollspy, mobile menu. No framework, no dependencies.

const THEME_KEY = 'theme';

function applyTheme(theme) {
  if (theme === 'light' || theme === 'dark') {
    document.documentElement.dataset.theme = theme;
    localStorage.setItem(THEME_KEY, theme);
  } else {
    delete document.documentElement.dataset.theme;
    localStorage.removeItem(THEME_KEY);
  }
  document.querySelectorAll('[data-theme-toggle]').forEach((button) => {
    const current = document.documentElement.dataset.theme;
    button.setAttribute('aria-label', current === 'dark' ? 'Switch to light theme' : 'Switch to dark theme');
  });
}

function initTheme() {
  document.querySelectorAll('[data-theme-toggle]').forEach((button) => {
    if (button.dataset.themeBound === 'true') return;
    button.dataset.themeBound = 'true';
    button.addEventListener('click', () => {
      const current = document.documentElement.dataset.theme;
      const systemDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
      const effective = current ?? (systemDark ? 'dark' : 'light');
      applyTheme(effective === 'dark' ? 'light' : 'dark');
    });
  });
  applyTheme(document.documentElement.dataset.theme);
}

function initCopyButtons() {
  document.querySelectorAll('.prose pre, .terminal pre, .hero-code pre').forEach((pre) => {
    if (pre.dataset.copyBound === 'true') return;
    pre.dataset.copyBound = 'true';
    const button = document.createElement('button');
    button.className = 'copy-button';
    button.type = 'button';
    button.textContent = 'copy';
    button.addEventListener('click', async () => {
      const code = pre.querySelector('code')?.innerText ?? pre.innerText;
      try {
        await navigator.clipboard.writeText(code);
        button.textContent = 'copied';
        button.dataset.copied = 'true';
        setTimeout(() => {
          button.textContent = 'copy';
          delete button.dataset.copied;
        }, 1600);
      } catch {
        button.textContent = 'failed';
        setTimeout(() => (button.textContent = 'copy'), 1600);
      }
    });
    pre.appendChild(button);
  });
}

function initHeadingAnchors() {
  document.querySelectorAll('.prose h2[id], .prose h3[id]').forEach((heading) => {
    if (heading.querySelector('a.anchor')) return;
    const link = document.createElement('a');
    link.className = 'anchor';
    link.href = `#${heading.id}`;
    link.textContent = '#';
    link.setAttribute('aria-label', `Link to ${heading.textContent}`);
    heading.appendChild(link);
  });
}

function initMobileNav() {
  const toggle = document.querySelector('[data-menu-toggle]');
  if (!toggle || toggle.dataset.menuBound === 'true') return;
  toggle.dataset.menuBound = 'true';
  // The burger must work on every page: the header navigation collapses into a panel,
  // and on docs pages the sidebar opens with it. Toggling only `.sidebar` left the
  // button dead on the landing page, which has no sidebar at all.
  const panels = [document.querySelector('.nav-links'), document.querySelector('.sidebar')].filter(Boolean);
  if (!panels.length) return;
  toggle.addEventListener('click', () => {
    const open = !toggle.getAttribute('aria-expanded') || toggle.getAttribute('aria-expanded') === 'false';
    panels.forEach((panel) => panel.classList.toggle('is-open', open));
    toggle.setAttribute('aria-expanded', String(open));
  });
}

let tocScrollHandler = null;

function initTocScrollspy() {
  // The scroll listener lives on `document`, which survives a soft navigation - rebinding
  // it on every page would stack listeners that all mark links of pages you already left.
  if (tocScrollHandler) document.removeEventListener('scroll', tocScrollHandler);
  tocScrollHandler = null;

  const links = [...document.querySelectorAll('.toc a[href^="#"]')];
  if (!links.length) return;
  const targets = links
    .map((link) => ({ link, el: document.getElementById(decodeURIComponent(link.hash.slice(1))) }))
    .filter((row) => row.el);
  if (!targets.length) return;

  const OFFSET = 96;
  let ticking = false;

  const update = () => {
    ticking = false;
    let current = targets[0];
    for (const row of targets) {
      if (row.el.getBoundingClientRect().top - OFFSET <= 0) current = row;
    }
    links.forEach((link) => link.classList.toggle('is-active', link === current.link));
  };

  const onScroll = () => {
    if (ticking) return;
    ticking = true;
    requestAnimationFrame(update);
  };

  document.addEventListener('scroll', onScroll, { passive: true });
  tocScrollHandler = onScroll;
  update();
}

// Everything here builds DOM or binds listeners, so it has to run again after the client
// router swaps a page into the same document - otherwise the copy buttons, the heading
// anchors and the scrollspy work exactly once, on the first page you open. Each initialiser
// is idempotent (it marks the nodes it touched), so running twice on the first load is
// harmless.
const start = () => {
  initTheme();
  initCopyButtons();
  initHeadingAnchors();
  initMobileNav();
  initTocScrollspy();
};

start();
document.addEventListener('astro:page-load', start);
