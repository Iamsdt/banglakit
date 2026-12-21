// @ts-check
import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';

// One-line script that runs before first paint: it reads ?lang=rust|python from the URL,
// stores it under the key Starlight uses for <Tabs syncKey="lang">, and exposes the
// current choice as <html data-lang="..."> for the header switcher.
const langBootstrap = `(function(){var d=document.documentElement;try{var k='starlight-synced-tabs__lang';var q=new URLSearchParams(location.search).get('lang');if(q){q=q.toLowerCase();if(q==='rust'||q==='python'){localStorage.setItem(k,q==='rust'?'Rust':'Python');}}d.dataset.lang=localStorage.getItem(k)==='Rust'?'rust':'python';}catch(e){d.dataset.lang='python';}})();`;

// GitHub Pages serves the site under /banglakit/. `npm run dev` serves it at the root
// (http://localhost:4321/) so local URLs need no prefix. All internal links are relative,
// so both work. Override with DOCS_BASE=/ (or any path) if you host it elsewhere.
const isDev = process.argv.includes('dev');
const base = process.env.DOCS_BASE ?? (isDev ? '/' : '/banglakit');

export default defineConfig({
  site: 'https://iamsdt.github.io',
  base,
  integrations: [
    starlight({
      title: 'banglakit',
      description:
        'Fast, transparent Bengali (Bangla) text toolkit: normalization, PII detection, numbers to words for TTS, Avro transliteration and tokenization. Rust core, Python API.',
      favicon: '/favicon.svg',
      social: [
        { icon: 'github', label: 'GitHub', href: 'https://github.com/Iamsdt/banglakit' },
      ],
      editLink: {
        baseUrl: 'https://github.com/Iamsdt/banglakit/edit/main/website/',
      },
      customCss: ['./src/styles/fonts.css', './src/styles/custom.css'],
      components: {
        SiteTitle: './src/components/SiteTitle.astro',
        ThemeSelect: './src/components/ThemeSelect.astro',
      },
      head: [{ tag: 'script', content: langBootstrap }],
      tableOfContents: { minHeadingLevel: 2, maxHeadingLevel: 3 },
      expressiveCode: {
        styleOverrides: {
          codeFontFamily:
            "'JetBrains Mono', 'Noto Sans Bengali', ui-monospace, SFMono-Regular, Menlo, monospace",
          borderRadius: '0.6rem',
        },
      },
      sidebar: [
        { label: 'Getting started', items: [{ autogenerate: { directory: 'getting-started' } }] },
        { label: 'Guides', items: [{ autogenerate: { directory: 'guides' } }] },
        { label: 'Concepts', items: [{ autogenerate: { directory: 'concepts' } }] },
        {
          label: 'Reference',
          items: [
            { label: 'Python API', items: [{ autogenerate: { directory: 'reference/python' } }] },
            { label: 'Rust API', slug: 'reference/rust' },
          ],
        },
        { label: 'Project', items: [{ autogenerate: { directory: 'project' } }] },
      ],
    }),
  ],
});
