// Logo sources for the honeycomb.
//
// simple-icons ships a single monochrome path plus the brand colour — ideal for
// tessellating. devicon covers the brands simple-icons dropped (C#, Java, React
// Native); its SVG files are read at build time with their real viewBox, because
// joining their paths into one string produces a blob (they are 128×128, not 24×24).
// Everything else has no official mark and gets a monogram in the same hexagon.
import fs from 'node:fs';
import path from 'node:path';
import * as si from 'simple-icons';

export interface Logo {
  key: string;
  title: string;
  color: string;
  /** SVG path data plus the fill the source assigned to it (undefined = brand colour). */
  paths?: { d: string; fill?: string }[];
  /** viewBox of the source icons; 0 0 24 24 for simple-icons, 0 0 128 128 for devicon. */
  viewBox?: [number, number, number, number];
  monogram?: string;
  href?: string;
}

const DEVICON_DIR = path.resolve(process.cwd(), 'node_modules/devicon/icons');

function fromSimpleIcons(name: keyof typeof si, fallbackColor?: string): Partial<Logo> | undefined {
  const icon = si[name] as { path: string; hex: string } | undefined;
  if (!icon?.path) return undefined;
  return {
    paths: [{ d: icon.path }],
    viewBox: [0, 0, 24, 24],
    color: `#${fallbackColor ?? icon.hex}`,
  };
}

function fromDevicon(name: string, color: string): Partial<Logo> | undefined {
  const file = path.join(DEVICON_DIR, name, `${name}-original.svg`);
  if (!fs.existsSync(file)) return undefined;
  const svg = fs.readFileSync(file, 'utf8');
  // Each path keeps the fill the designer gave it: forcing one colour turns logos
  // built from a shape plus a cut-out (C#, React Native) into a solid blob.
  const paths = [...svg.matchAll(/<path([^>]*)>/g)]
    .map((match) => {
      const attrs = match[1];
      const d = attrs.match(/\sd="([^"]+)"/)?.[1];
      const fill = attrs.match(/\sfill="([^"]+)"/)?.[1];
      // Angular and Solid paint with linearGradient (fill="url(#a)"). Only the paths are
      // kept, so that gradient reference would point at a <defs> block that is not in the
      // page and the shape would render invisible. Use the brand colour instead.
      const solid = fill && fill.startsWith('url(') ? color : fill;
      return d ? { d, fill: solid } : undefined;
    })
    .filter((entry): entry is { d: string; fill?: string } => Boolean(entry));
  if (!paths.length) return undefined;
  const viewBoxMatch = svg.match(/viewBox="([-\d.\s]+)"/);
  const box = viewBoxMatch
    ? (viewBoxMatch[1].trim().split(/\s+/).map(Number) as [number, number, number, number])
    : ([0, 0, 24, 24] as [number, number, number, number]);
  return { paths, viewBox: box, color };
}

function make(
  key: string,
  title: string,
  sources: (() => Partial<Logo> | undefined)[],
  monogram?: string,
  href?: string,
  monogramColor = '#8b8f96',
): Logo {
  for (const source of sources) {
    const found = source();
    if (found?.paths?.length) {
      return {
        key,
        title,
        color: found.color ?? '#8b8f96',
        paths: found.paths,
        viewBox: found.viewBox ?? [0, 0, 24, 24],
        href,
      };
    }
  }
  // No official mark exists for these; a tinted monogram still keeps the wall coloured
  // instead of leaving grey holes in it.
  return { key, title, color: monogramColor, monogram: monogram ?? title.slice(0, 2), href };
}

// --- the nine adapter languages -------------------------------------------------------
export const languages: Logo[] = [
  make('python', 'Python', [() => fromSimpleIcons('siPython')]),
  make('javascript', 'JavaScript', [() => fromSimpleIcons('siJavascript')]),
  make('c', 'C', [() => fromSimpleIcons('siC', '5C6BC0')]),
  make('csharp', 'C#', [() => fromDevicon('csharp', '#68217A')], 'C#'),
  make('java', 'Java', [() => fromDevicon('java', '#0074BD')], 'Jv'),
  make('go', 'Go', [() => fromSimpleIcons('siGo')]),
  make('php', 'PHP', [() => fromSimpleIcons('siPhp')]),
  make('ruby', 'Ruby', [() => fromSimpleIcons('siRuby')]),
  make('lua', 'Lua', [() => fromSimpleIcons('siLua', '2C2D72')]),
];

// --- the 21 compiler targets ----------------------------------------------------------
export const targets: Logo[] = [
  make('react', 'React', [() => fromSimpleIcons('siReact')], undefined, '/targets#react'),
  make('preact', 'Preact', [() => fromSimpleIcons('siPreact')], undefined, '/targets#preact'),
  make('svelte', 'Svelte', [() => fromSimpleIcons('siSvelte')], undefined, '/targets#svelte'),
  make('vue', 'Vue', [() => fromSimpleIcons('siVuedotjs')], undefined, '/targets#vue'),
  make('angular', 'Angular', [() => fromDevicon('angular', '#DD0031')], undefined, '/targets#angular'),
  make('solid', 'Solid', [() => fromDevicon('solidjs', '#2C4F7C')], undefined, '/targets#solid'),
  make('qwik', 'Qwik', [() => fromSimpleIcons('siQwik')], undefined, '/targets#qwik'),
  make('stencil', 'Stencil', [() => fromSimpleIcons('siStencil')], undefined, '/targets#stencil'),
  make('lit', 'Lit', [() => fromSimpleIcons('siLit')], undefined, '/targets#lit'),
  make('alpine', 'Alpine.js', [() => fromSimpleIcons('siAlpinedotjs')], undefined, '/targets#alpine'),
  make('marko', 'Marko', [() => fromSimpleIcons('siMarko')], undefined, '/targets#marko'),
  // React, React Native and RSC share the React atom and therefore the same brand blue;
  // identical tiles are indistinguishable on the wall, so the two relatives get a monogram.
  make('reactNative', 'React Native', [], 'RN', '/targets#reactnative', '#61DAFB'),
  make('rsc', 'React Server Components', [], 'RSC', '/targets#rsc', '#61DAFB'),
  make('html', 'HTML', [() => fromSimpleIcons('siHtml5')], undefined, '/targets#html'),
  make('customElement', 'Custom Element', [], 'cE', '/targets#customelement', '#3B82F6'),
  make('webcomponent', 'Web Component', [], 'WC', '/targets#webcomponent', '#7C3AED'),
  make('liquid', 'Liquid', [() => fromSimpleIcons('siShopify')], 'Lq', '/targets#liquid'),
  make('taro', 'Taro', [], 'Ta', '/targets#taro', '#0EA5E9'),
  make('mitosis', 'Mitosis', [], 'Mi', '/targets#mitosis', '#FF6B35'),
  make('template', 'Template', [], 'Tp', '/targets#template', '#64748B'),
  make('swift', 'SwiftUI', [() => fromSimpleIcons('siSwift')], undefined, '/targets#swift'),
];
