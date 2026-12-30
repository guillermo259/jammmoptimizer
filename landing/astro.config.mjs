// @ts-check
import { defineConfig } from 'astro/config';
import sitemap from '@astrojs/sitemap';

// Ajusta `site` y `base` al dominio de producción antes de publicar:
// el canonical, las etiquetas OG y el sitemap dependen de ellos.
export default defineConfig({
  site: 'https://guillermo259.github.io',
  base: '/jammmoptimizer',
  trailingSlash: 'always',
  integrations: [sitemap()],
  prefetch: { prefetchAll: true, defaultStrategy: 'hover' },
  build: { inlineStylesheets: 'auto' },
});
