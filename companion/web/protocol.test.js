import test from 'node:test';
import assert from 'node:assert/strict';
import { parseCompanionLine, formatAudioResult } from './protocol.js';

test('parses version negotiation with a logger prefix', () => {
  assert.deepEqual(parseCompanionLine('INFO:device: BAOBAB/1 HELLO OK 1'), { type: 'hello', version: '1' });
});
test('parses birdsong request', () => {
  assert.deepEqual(parseCompanionLine('INFO:device: BAOBAB/1 EVENT AUDIO_PLAY req_42 birdsong'), { type: 'audio-play', id: 'req_42' });
});
test('ignores unrelated serial output', () => {
  assert.equal(parseCompanionLine('[console] ver xous'), null);
});
test('formats allowed results and rejects invalid fields', () => {
  assert.equal(formatAudioResult('req_42', 'PASS'), 'BAOBAB/1 AUDIO_RESULT req_42 PASS');
  assert.throws(() => formatAudioResult('bad id', 'PASS'));
  assert.throws(() => formatAudioResult('id', 'MAYBE'));
});
