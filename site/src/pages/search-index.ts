import { getCollection } from 'astro:content';
import { titleOf } from '../lib/nav';

const entries = await getCollection('docs', ({ data }) => !data.draft);

const plain = (markdown: string) =>
  markdown
    .replace(/```[\s\S]*?```/g, ' ')
    .replace(/`[^`]*`/g, ' ')
    .replace(/!?\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/^#{1,6}\s+/gm, ' ')
    .replace(/[*_>|-]/g, ' ')
    .replace(/\s+/g, ' ')
    .trim();

const index = entries.map((entry) => {
  const body = entry.body ?? '';
  return {
    title: entry.data.title ?? titleOf(entry.id),
    url: `/docs/${entry.id}`,
    group: entry.data.group,
    description: entry.data.description ?? '',
    headings: [...body.matchAll(/^#{2,3}\s+(.+)$/gm)].map((match) => match[1].trim()),
    text: plain(body).slice(0, 2500),
    snippet: entry.data.description ?? '',
  };
});

export async function GET() {
  return new Response(JSON.stringify(index), {
    headers: { 'content-type': 'application/json; charset=utf-8' },
  });
}
