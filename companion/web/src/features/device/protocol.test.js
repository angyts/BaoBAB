import test from 'node:test';
import assert from 'node:assert/strict';
import { parseCompanionLine } from './protocol.js';

test('parses version negotiation with a logger prefix', () => {
  assert.deepEqual(parseCompanionLine('INFO:device: BAOBAB/1 HELLO OK 1'), { type: 'hello', version: '1' });
});
test('ignores obsolete audio events and unrelated serial output', () => {
  assert.equal(parseCompanionLine('BAOBAB/1 EVENT AUDIO_PLAY 42 birdsong'), null);
  assert.equal(parseCompanionLine('BAOBAB/1 EVENT AUDIO_EXPIRED 42'), null);
  assert.equal(parseCompanionLine('[console] ver xous'), null);
});
