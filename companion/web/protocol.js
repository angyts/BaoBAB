// Small, versioned line protocol. Log prefixes may precede the marker.
export function parseCompanionLine(line) {
  const text = String(line);
  const helloMarker = 'BAOBAB/1 HELLO OK';
  const helloAt = text.indexOf(helloMarker);
  if (helloAt >= 0) {
    const version = text.slice(helloAt + helloMarker.length).trim().split(' ')[0] || '1';
    return { type: 'hello', version };
  }
  const audioMarker = 'BAOBAB/1 EVENT AUDIO_PLAY ';
  const audioAt = text.indexOf(audioMarker);
  if (audioAt >= 0) {
    const fields = text.slice(audioAt + audioMarker.length).trim().split(' ');
    if (/^[A-Za-z0-9_-]{1,32}$/.test(fields[0] || '') && fields[1] === 'birdsong') {
      return { type: 'audio-play', id: fields[0] };
    }
  }
  return null;
}

export function formatAudioResult(id, status) {
  if (!/^[A-Za-z0-9_-]{1,32}$/.test(id)) throw new TypeError('Invalid audio request ID');
  if (!['PASS', 'FAIL', 'INCONCLUSIVE'].includes(status)) throw new TypeError('Invalid audio result');
  return `BAOBAB/1 AUDIO_RESULT ${id} ${status}`;
}
