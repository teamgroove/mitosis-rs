// Docs site for mitosis-rs. Static Astro 5 + femto (classless CSS, semantic
// HTML): femto, its orange theme, the responsive-spacings option, then site.css.
import { defineConfig } from 'astro/config';
import { fileURLToPath } from 'node:url';
import sitemap from '@astrojs/sitemap';
import react from '@astrojs/react';
import svelte from '@astrojs/svelte';
import vue from '@astrojs/vue';
import solid from '@astrojs/solid-js';

// The documentation is published as a GitHub Pages project site:
//   https://<owner>.github.io/<repo>/   ->  base '/<repo>'
// Every internal link goes through withBase(), so the same sources also serve from a
// domain root - set SITE_URL and SITE_BASE to build for another home, e.g.
//   SITE_URL=https://example.org SITE_BASE=/ npm run build
const site = process.env.SITE_URL ?? 'https://teamgroove.github.io/mitosis-rs';
const base = process.env.SITE_BASE ?? '/mitosis-rs';

/**
 * Markdown tables land as direct children of the prose column. A seven-column
 * benchmark table is wider than that column on every viewport below ~1400px, and
 * a table cannot be narrowed by `max-width` the way a paragraph can - it simply
 * grows past its box and paints over the table-of-contents gutter. Wrapping each
 * table in its own scroll box is the only fix that holds at every width: the
 * table may be as wide as its content needs, the box clips and scrolls instead.
 */
function rehypeTableScroll() {
  const walk = (node) => {
    if (!Array.isArray(node.children)) return;
    node.children = node.children.map((child) => {
      if (child.type === 'element' && child.tagName === 'table') {
        return {
          type: 'element',
          tagName: 'div',
          properties: { className: ['table-scroll'] },
          children: [child],
        };
      }
      walk(child);
      return child;
    });
  };
  return (tree) => walk(tree);
}

export default defineConfig({
  site,
  base,
  trailingSlash: 'ignore',
  integrations: [
    sitemap(),
    // React and Solid both consume .jsx; each integration only sees its own
    // generated directory under src/generated/.
    react({ include: ['**/react/**'] }),
    svelte(),
    vue(),
    solid({ include: ['**/solid/**'] }),
  ],
  build: { format: 'directory' },
  // The client router swaps pages without a document load; prefetching the link under the
  // pointer (or in the viewport) means the swap usually has nothing to wait for.
  prefetch: { prefetchAll: true, defaultStrategy: 'hover' },
  // The dev server annotates every element with data-astro-source-file/-loc - absolute
  // paths on this machine. That is fine on localhost and wrong on a public tunnel, so
  // the toolbar (which is the only consumer) stays off. Dev-only either way; the build
  // never emits these attributes.
  devToolbar: { enabled: false },
  markdown: {
    // Dual themes; the CSS picks one via prefers-color-scheme or the data-theme attribute.
    shikiConfig: {
      themes: { light: 'github-light', dark: 'github-dark' },
      wrap: false,
    },
    headingIds: true,
    rehypePlugins: [rehypeTableScroll],
  },
  vite: {
    resolve: {
      alias: [
        {
          // babel-preset-solid pulls in @babel/helper-module-imports, which
          // imports Node's `assert` builtin. Browser/SSR bundles need a shim.
          find: /^assert$/,
          replacement: fileURLToPath(new URL('./src/lib/assert-browser.js', import.meta.url)),
        },
        {
          // The .lite.tsx source fixture imports the JS Mitosis runtime, which this
          // project does not ship; Vite's dependency scanner still crawls the file.
          // The stub throws if it is ever really used - see src/lib/mitosis-stub.js.
          find: /^@builder\.io\/mitosis$/,
          replacement: fileURLToPath(new URL('./src/lib/mitosis-stub.js', import.meta.url)),
        },
      ],
    },
    build: {
      // Keep light-dark() intact so data-theme works: femto's minimum browsers.
      cssTarget: ['chrome125', 'edge125', 'firefox128', 'safari17.5', 'ios17.5'],
    },
    server: {
      // src/content/docs is a symlink to ../../docs, which lives outside this project.
      fs: { allow: ['..'] },
      allowedHosts: ['.opentunnel.xyz', 'localhost', '127.0.0.1'],
    },
    preview: {
      allowedHosts: ['.opentunnel.xyz', 'localhost', '127.0.0.1'],
    },
  },
});
