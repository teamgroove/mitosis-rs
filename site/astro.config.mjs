// Docs site for mitosis-rs. Static Astro 5 + femto (classless CSS, semantic
// HTML): femto, its orange theme, the responsive-spacings option, then site.css.
import { defineConfig } from 'astro/config';
import { fileURLToPath } from 'node:url';
import sitemap from '@astrojs/sitemap';
import react from '@astrojs/react';
import svelte from '@astrojs/svelte';
import vue from '@astrojs/vue';
import solid from '@astrojs/solid-js';

// The site is built for two homes:
//   root        -> https://mitosis-docs.apps.aicore.run (SITE_URL unset)
//   subpath     -> https://<owner>.github.io/<repo>/  (SITE_URL + SITE_BASE set by the
//                  Pages workflow). Every internal link goes through withBase(), so the
//                  same sources serve both without edits.
const site = process.env.SITE_URL ?? 'https://mitosis-docs.apps.aicore.run';
const base = process.env.SITE_BASE ?? '/';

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
  markdown: {
    // Dual themes; the CSS picks one via prefers-color-scheme or the data-theme attribute.
    shikiConfig: {
      themes: { light: 'github-light', dark: 'github-dark' },
      wrap: false,
    },
    headingIds: true,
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
