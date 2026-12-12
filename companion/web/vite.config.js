import { defineConfig } from 'vite';
import { parse, compileTemplate } from 'vue/compiler-sfc';

// The root SFC uses a conventional script and an HTML template only.
export default defineConfig({
  plugins: [{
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
