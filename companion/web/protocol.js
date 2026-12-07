// Small, versioned line protocol. Log prefixes may precede the marker.
export function parseCompanionLine(line) {
  const text = String(line);
  let match = text.match(/BAOBAB\\/1 HELLO OK(?:\\s+([0-9.]+))?/);
  if (match) return { type: 'hello', version: match[1] || '1' };
  match = text.match(/BAOBAB\\/1 EVENT AUDIO_PLAY ([A-Za-z0-9_-]{1,32}) birdsong/);
  if (match) return { type: 'audio-play', id: match[1] };
  return null;
}

export function formatAudioResult(id, status) {
  if (!/^[A-Za-z0-9_-]{1,32}$/.test(id)) throw new TypeError('Invalid audio request ID');
  if (!['PASS', 'FAIL', 'INCONCLUSIVE'].includes(status)) throw new TypeError('Invalid audio result');
  return `BAOBAB/1 AUDIO_RESULT ${id} ${status}`;
}
