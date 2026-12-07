import test from 'node:test';
import assert from 'node:assert/strict';
import { parseCompanionLine, formatAudioResult } from './protocol.js';

test('parses version negotiation with a logger prefix', () => {
  assert.deepEqual(parseCompanionLine('INFO:device: BAOBAB/1 HELLO OK 1'), { type: 'hello', version: '1' });
});
test('parses birdsong request', () => {
  assert.deepEqual(parseCompanionLine('INFO:device: BAOBAB/1 EVENT AUDIO_PLAY req_42 birdsong'), { type: 'audio-play', id: 'req_42' });
});
test('parses expired audio request', () => {\n  assert.deepEqual(parseCompanionLine('WARN:device: BAOBAB/1 EVENT AUDIO_EXPIRED 42'), { type: 'audio-expired', id: '42' });\n});\ntest('ignores unrelated serial output', () => {
  assert.equal(parseCompanionLine('[console] ver xous'), null);
});
test('formats allowed results and rejects invalid fields', () => {
  assert.equal(formatAudioResult('42', 'PASS'), 'app audio-result 42 PASS');
  assert.throws(() => formatAudioResult('bad id', 'PASS'));
  assert.throws(() => formatAudioResult('id', 'MAYBE'));
});
