// Progressive enhancement for the docs site: theme, copy buttons, heading anchors,
// search dialog, TOC scrollspy, mobile menu. No framework, no dependencies.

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
  const sidebar = document.querySelector('.sidebar');
  if (!toggle || !sidebar) return;
  toggle.addEventListener('click', () => {
    const open = sidebar.classList.toggle('is-open');
    toggle.setAttribute('aria-expanded', String(open));
  });
}

function initTocScrollspy() {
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
  update();
}

function initSearch() {
  const dialog = document.querySelector('[data-search-dialog]');
  if (!dialog) return;
  const input = dialog.querySelector('input');
  const list = dialog.querySelector('.search-results');
  const empty = dialog.querySelector('.search-empty');
  let index = null;
  let results = [];
  let active = -1;

  const load = async () => {
    if (index) return index;
    const response = await fetch('/search-index');
    index = await response.json();
    return index;
  };

  const escape = (value) => value.replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);

  const highlight = (text, query) => {
    if (!query) return escape(text);
    const at = text.toLowerCase().indexOf(query.toLowerCase());
    if (at < 0) return escape(text);
    return (
      escape(text.slice(0, at)) +
      '<mark>' +
      escape(text.slice(at, at + query.length)) +
      '</mark>' +
      escape(text.slice(at + query.length))
    );
  };

  const render = (query) => {
    list.innerHTML = '';
    empty.hidden = results.length > 0;
    results.forEach((entry, i) => {
      const li = document.createElement('li');
      const link = document.createElement('a');
      link.href = entry.url;
      if (i === active) link.className = 'is-active';
      link.innerHTML =
        `<span class="match-title">${highlight(entry.title, query)}</span>` +
        `<span class="match-path">${escape(entry.group)} · ${escape(entry.snippet ?? '')}</span>`;
      list.append(li);
      li.append(link);
    });
  };

  const search = async (query) => {
    const data = await load();
    const q = query.trim().toLowerCase();
    if (!q) {
      results = data.slice(0, 8);
    } else {
      results = data
        .map((entry) => {
          const haystack = `${entry.title} ${entry.headings.join(' ')} ${entry.text}`.toLowerCase();
          let score = 0;
          if (entry.title.toLowerCase().includes(q)) score += 12;
          if (entry.headings.some((h) => h.toLowerCase().includes(q))) score += 6;
          if (haystack.includes(q)) score += 3;
          const words = q.split(/\s+/).filter(Boolean);
          score += words.filter((word) => haystack.includes(word)).length;
          return { entry, score };
        })
        .filter((row) => row.score > 0)
        .sort((a, b) => b.score - a.score)
        .slice(0, 10)
        .map((row) => row.entry);
    }
    active = results.length ? 0 : -1;
    render(query);
  };

  const open = async () => {
    dialog.hidden = false;
    input.value = '';
    active = -1;
    await search('');
    input.focus();
    document.body.style.overflow = 'hidden';
  };

  const close = () => {
    dialog.hidden = true;
    document.body.style.overflow = '';
  };

  document.querySelectorAll('[data-search-open]').forEach((button) => {
    button.addEventListener('click', open);
  });

  dialog.addEventListener('click', (event) => {
    if (event.target === dialog) close();
  });

  input.addEventListener('input', () => search(input.value));

  dialog.addEventListener('keydown', (event) => {
    if (event.key === 'Escape') {
      close();
      return;
    }
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      if (!results.length) return;
      active = (active + (event.key === 'ArrowDown' ? 1 : results.length - 1)) % results.length;
      render(input.value);
      list.querySelectorAll('a')[active]?.focus();
      return;
    }
    if (event.key === 'Enter' && results[active]) {
      window.location.href = results[active].url;
    }
  });

  document.addEventListener('keydown', (event) => {
    const typing = /^(INPUT|TEXTAREA|SELECT)$/.test(document.activeElement?.tagName ?? '');
    if ((event.key === 'k' && (event.metaKey || event.ctrlKey)) || (event.key === '/' && !typing)) {
      event.preventDefault();
      open();
    }
  });
}

const start = () => {
  initTheme();
  initCopyButtons();
  initHeadingAnchors();
  initMobileNav();
  initTocScrollspy();
  initSearch();
};

if (document.readyState === 'loading') {
  document.addEventListener('DOMContentLoaded', start);
} else {
  start();
}
