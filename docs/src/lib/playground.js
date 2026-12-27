// Browser editor: compiles the textarea content on every input with the
// WASM compiler (jco transpile output from /playground/compiler/) and shows
// the outputs inline. Ported from mitosis-astro-demo/src/lib/playground.js;
// the preview runs in a plain DOM stage, never in an iframe.

const CODE_TARGETS = ['react', 'svelte', 'vue', 'solid', 'preact', 'alpine', 'html', 'webcomponent', 'lit', 'stencil', 'angular'];
const ALL_TARGETS = [...CODE_TARGETS, 'html'];
// The compiler lives under the deployment prefix: read it from the element the page
// rendered (withBase), so a GitHub Pages build under /<repo>/ still finds it.
const COMPILER_URL =
  document.getElementById('pg-app')?.dataset.compilerUrl ||
  '/playground/compiler/mitosis_rs_component.js';

const postprocess = (_target, code) => code;

function describeError(err) {
  if (err && typeof err === 'object') {
    if (typeof err.payload === 'string' && err.payload) return err.payload;
    if (typeof err.message === 'string' && err.message) return err.message;
  }
  return String(err);
}

function escapeHtml(value) {
  return value.replace(/[&<>"']/g, (ch) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[ch]);
}

export async function initPlayground() {
  const root = document.getElementById('pg-app');
  if (!root || root.dataset.pgInit === 'true') return;
  root.dataset.pgInit = 'true';

  const sourceEl = root.querySelector('#pg-source');
  const previewEl = root.querySelector('#pg-preview');
  const previewBadge = root.querySelector('#pg-preview-status');
  const statusEl = root.querySelector('#pg-status');
  const errorEl = root.querySelector('#pg-error');
  const runsEl = root.querySelector('#pg-runs');

  const outputs = Object.fromEntries(
    [...root.querySelectorAll('[data-output]')].map((el) => [el.dataset.output, el]),
  );

  let compileFn = null;
  let loadMs = 0;
  let runs = 0;

  // Render the compiled HTML output into a regular element. Scripts inserted
  // through innerHTML never execute, so they are re-created one by one after
  // the markup and styles are in place.
  function renderPreview(fragment) {
    if (!previewEl) return;
    previewEl.innerHTML = fragment;
    previewEl.querySelectorAll('script').forEach((old) => {
      const script = document.createElement('script');
      for (const attr of old.attributes) script.setAttribute(attr.name, attr.value);
      script.textContent = old.textContent;
      old.replaceWith(script);
    });
    previewEl.dataset.state = 'ok';
    if (previewBadge) {
      const text = previewEl.textContent.replace(/\s+/g, ' ').trim().slice(0, 40);
      previewBadge.dataset.state = 'ok';
      previewBadge.textContent = `Preview running in page · ${text}`;
    }
  }

  function compileAll() {
    if (!compileFn) return;
    const source = sourceEl.value;
    const started = performance.now();
    const results = {};
    let firstError = null;

    for (const target of ALL_TARGETS) {
      try {
        const raw = compileFn(source, 'src/components/counter.lite.tsx', target);
        results[target] = { raw, text: postprocess(target, raw) };
      } catch (err) {
        const message = describeError(err);
        results[target] = { error: message };
        if (!firstError) firstError = `${target}: ${message}`;
      }
    }
    const elapsed = performance.now() - started;

    for (const target of CODE_TARGETS) {
      const el = outputs[target];
      if (!el) continue;
      const result = results[target];
      if (result.error) {
        el.textContent = `// Compile error: ${result.error}`;
        el.dataset.state = 'error';
      } else {
        el.textContent = result.text;
        el.dataset.state = 'ok';
      }
    }

    if (results.html.error) {
      renderPreview(
        `<p style="color:#b91c1c;font-family:ui-monospace,monospace">Compile error: ${escapeHtml(results.html.error)}</p>`,
      );
      if (previewEl) previewEl.dataset.state = 'error';
      if (previewBadge) {
        previewBadge.dataset.state = 'error';
        previewBadge.textContent = `Preview error: ${results.html.error}`;
      }
    } else {
      renderPreview(results.html.text);
    }

    runs += 1;
    root.dataset.compiles = String(runs);
    if (runsEl) runsEl.textContent = String(runs);

    if (firstError) {
      errorEl.hidden = false;
      errorEl.textContent = `Compiler reports an error: ${firstError}`;
      statusEl.dataset.state = 'error';
      statusEl.textContent = `WASM compiler · error after ${elapsed.toFixed(1)} ms`;
    } else {
      errorEl.hidden = true;
      errorEl.textContent = '';
      statusEl.dataset.state = 'ready';
      statusEl.textContent = `WASM in the browser · ${elapsed.toFixed(1)} ms for ${ALL_TARGETS.length} targets · loaded in ${loadMs.toFixed(0)} ms`;
    }
  }

  async function loadCompiler() {
    statusEl.dataset.state = 'loading';
    statusEl.textContent = 'Loading WASM compiler …';
    try {
      const started = performance.now();
      const url = new URL(COMPILER_URL, window.location.origin).href;
      const mod = await import(/* @vite-ignore */ url);
      const iface = mod.compile ?? mod['mitosis:compiler/compile'];
      if (!iface || typeof iface.compile !== 'function') {
        throw new Error('Module does not export a compile function');
      }
      compileFn = iface.compile;
      loadMs = performance.now() - started;
      root.dataset.compiler = 'ready';
      compileAll();
    } catch (err) {
      const message = describeError(err);
      root.dataset.compiler = 'error';
      statusEl.dataset.state = 'error';
      statusEl.textContent = `Could not load the compiler: ${message}`;
      errorEl.hidden = false;
      errorEl.textContent = `Load error (${err?.name ?? 'Error'}): ${message}`;
      console.error('[playground] could not load the WASM compiler', err);
      for (const target of CODE_TARGETS) {
        if (outputs[target]) {
          outputs[target].textContent = `// Compiler not loaded: ${message}`;
          outputs[target].dataset.state = 'error';
        }
      }
    }
  }

  sourceEl.addEventListener('input', compileAll);
  loadCompiler();
}
