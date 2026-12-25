// Docs site for mitosis-rs. Static, no framework, no Tailwind: the whole design
// lives in src/styles/global.css with custom properties.
import { defineConfig } from 'astro/config';
import sitemap from '@astrojs/sitemap';

export default defineConfig({
  // Provisional: change this one line when the docs get their domain.
  site: 'https://mitosis-docs.apps.aicore.run',
  trailingSlash: 'ignore',
  integrations: [sitemap()],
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
