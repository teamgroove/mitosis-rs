import { getCollection, type CollectionEntry } from 'astro:content';
import { withBase } from './url';

export type DocEntry = CollectionEntry<'docs'>;

export interface NavItem {
  slug: string;
  title: string;
  description?: string;
  group: 'Guide' | 'Reference';
  order: number;
}

const FALLBACK_TITLES: Record<string, string> = {
  api: 'HTTP API',
  adapters: 'Language adapters',
  'adapter-tests': 'Adapter test matrix',
  build: 'Building and running',
  compat: 'Compatibility mode',
  gate: 'Parity gate',
};

export function titleOf(slug: string): string {
  if (FALLBACK_TITLES[slug]) return FALLBACK_TITLES[slug];
  return slug
    .split('-')
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join(' ');
}

export async function navItems(): Promise<NavItem[]> {
  const entries = await getCollection('docs', ({ data }) => !data.draft);
  return entries
    .map((entry) => ({
      slug: entry.id,
      title: entry.data.title ?? titleOf(entry.id),
      description: entry.data.description,
      group: entry.data.group,
      order: entry.data.order,
    }))
    .sort((a, b) => a.order - b.order || a.title.localeCompare(b.title));
}

export function groupNav(items: NavItem[]) {
  const groups: { name: NavItem['group']; items: NavItem[] }[] = [
    { name: 'Guide', items: [] },
    { name: 'Reference', items: [] },
  ];
  for (const item of items) groups.find((g) => g.name === item.group)?.items.push(item);
  return groups.filter((g) => g.items.length > 0);
}

export function docUrl(slug: string) {
  return withBase(`/docs/${slug}`);
}
