// Browser editor: compiles the textarea content on every input with the
// WASM compiler (jco transpile output from ./compiler/) and shows the outputs.
// Ported from mitosis-astro-demo/src/lib/playground.js for the static bundle
// under /playground/.

const CODE_TARGETS = ['react', 'svelte', 'vue', 'solid', 'preact', 'alpine', 'html', 'webcomponent', 'lit', 'stencil', 'angular'];
const ALL_TARGETS = [...CODE_TARGETS, 'html'];

const postprocess = (_target, code) => code;

function describeError(err) {
  if (err && typeof err === 'object') {
    if (typeof err.payload === 'string' && err.payload) return err.payload;
    if (typeof err.message === 'string' && err.message) return err.message;
  }
  return String(err);
}

function previewDocument(fragment) {
  // Self-check: after loading, the preview reports whether its JavaScript ran and
  // what the rendered text looks like. Without this message it is impossible to tell from outside
  // whether the script was blocked or the component simply does not react.
  const probe = `<script>
window.addEventListener('load', function () {
  try {
    parent.postMessage({ typ: 'mitosis-preview', ok: true, text: document.body.innerText.slice(0, 200) }, '*');
  } catch (e) {
    parent.postMessage({ typ: 'mitosis-preview', ok: false, grund: String(e) }, '*');
  }
});
window.addEventListener('error', function (e) {
  try {
    parent.postMessage({ typ: 'mitosis-preview', ok: false, grund: e.message }, '*');
  } catch (_) {}
});
</script>`;
  return `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<style>
  :root { color-scheme: light; }
  body { margin: 0; padding: 14px; font: 14px/1.5 ui-sans-serif, system-ui, -apple-system, "Segoe UI", sans-serif; color: #0f172a; background: #ffffff; }
  button { font: inherit; font-weight: 600; padding: 5px 12px; margin-right: 8px; border-radius: 8px; border: 1px solid #94a3b8; background: #f1f5f9; cursor: pointer; }
  button:hover { background: #e2e8f0; }
  .count { display: inline-block; min-width: 1.4em; padding: 2px 7px; border-radius: 999px; background: #0f172a; color: #ffffff; font-weight: 700; text-align: center; }
  ul { margin: 8px 0 0; padding-left: 20px; }
  li { margin: 2px 0; }
</style>
</head>
<body>${fragment}${probe}</body>
</html>`;
}

function escapeHtml(value) {
  return value.replace(/[&<>"']/g, (ch) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[ch]);
}

export async function initPlayground() {
  const root = document.getElementById('playground');
  if (!root) return;

  const sourceEl = root.querySelector('#pg-source');
  const previewEl = root.querySelector('#pg-preview');
  const statusEl = root.querySelector('#pg-status');
  const errorEl = root.querySelector('#pg-error');
  const runsEl = root.querySelector('#pg-runs');

  // Message from the sandboxed preview iframe: proves that JavaScript runs there.
  window.addEventListener('message', (e) => {
    const d = e.data;
    if (!d || d.typ !== 'mitosis-preview') return;
    const badge = root.querySelector('#pg-preview-status');
    if (!badge) return;
    badge.dataset.state = d.ok ? 'ok' : 'error';
    badge.textContent = d.ok
      ? `Preview running · ${d.text.replace(/\s+/g, ' ').trim().slice(0, 40)}`
      : `Preview blocked: ${d.grund}`;
  });

  const outputs = Object.fromEntries(
    [...root.querySelectorAll('[data-output]')].map((el) => [el.dataset.output, el]),
  );

  let compileFn = null;
  let loadMs = 0;
  let runs = 0;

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
      previewEl.srcdoc = previewDocument(
        `<p style="color:#b91c1c;font-family:ui-monospace,monospace">Compile error: ${escapeHtml(results.html.error)}</p>`,
      );
      previewEl.dataset.state = 'error';
    } else {
      previewEl.srcdoc = previewDocument(results.html.text);
      previewEl.dataset.state = 'ok';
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
      const url = new URL('./compiler/mitosis_rs_component.js', import.meta.url).href;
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

initPlayground();
