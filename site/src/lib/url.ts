// Internal links have to survive a deployment under a path prefix.
//
// Astro does not rewrite absolute `href="/docs"` for a `base`. A GitHub Pages build lives
// at https://<owner>.github.io/<repo>/, so every absolute path would point at the domain
// root and every link - plus the playground's compiler URL and its import map - would 404.
// Everything internal therefore goes through withBase().
//
// BASE is '' when no base is configured (custom domain at the root) and '/mitosis-rs' when
// it is, so withBase('/docs') yields '/docs' or '/mitosis-rs/docs'.

export const BASE = import.meta.env.BASE_URL.replace(/\/+$/, '');

export function withBase(path: string): string {
  if (!path.startsWith('/')) return path;
  return BASE + path || '/';
}

// The pathname as the router sees it, without the deployment prefix - for marking the
// current nav item.
export function currentPath(pathname: string): string {
  const stripped = BASE && pathname.startsWith(BASE) ? pathname.slice(BASE.length) : pathname;
  return stripped || '/';
}
