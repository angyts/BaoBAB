import { defineConfig } from 'vite';
import { parse, compileTemplate } from 'vue/compiler-sfc';

// The root SFC uses a conventional script and an HTML template only.
// Custom HTTPS RPC endpoints remain supported. Inline styles are still used
// by the current panels; scripts must be same-origin and precompiled.
const productionCsp = [
  "default-src 'none'",
  "script-src 'self'",
  "style-src 'self' 'unsafe-inline'",
  "connect-src 'self' https: http://localhost:* http://127.0.0.1:* http://[::1]:*",
  "img-src 'self' data:",
  "font-src 'self'",
  "object-src 'none'",
  "base-uri 'none'",
  "form-action 'none'",
].join('; ');

export default defineConfig({
  preview: { headers: { 'Content-Security-Policy': productionCsp + "; frame-ancestors 'none'", 'Referrer-Policy': 'no-referrer', 'X-Content-Type-Options': 'nosniff' } },
  plugins: [{
    name: 'baobab-production-csp',
    apply: 'build',
    transformIndexHtml() {
      return [{ tag: 'meta', attrs: { 'http-equiv': 'Content-Security-Policy', content: productionCsp }, injectTo: 'head-prepend' }];
    }
  }, {
    name: 'baobab-sfc',
    enforce: 'pre',
    transform(source, id) {
      if (!id.endsWith('.vue')) return;
      const { descriptor, errors } = parse(source, { filename: id });
      if (errors.length) throw new Error(errors.join('\n'));
      if (!descriptor.script || !descriptor.template || descriptor.scriptSetup || descriptor.styles.length || descriptor.customBlocks.length) {
        throw new Error('Expected a plain script and template SFC: ' + id);
      }
      const compiled = compileTemplate({ source: descriptor.template.content, filename: id, id });
      if (compiled.errors.length) throw new Error(compiled.errors.join('\n'));
      const script = descriptor.script.content.replace(/export default\s*\{/, 'const component = {');
      return { code: script + '\n' + compiled.code + '\ncomponent.render = render;\nexport default component;', map: null };
    }
  }]
});
