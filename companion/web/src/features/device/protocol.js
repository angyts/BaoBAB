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
  const expiredMarker = 'BAOBAB/1 EVENT AUDIO_EXPIRED ';
  const expiredAt = text.indexOf(expiredMarker);
  if (expiredAt >= 0) {
    const id = text.slice(expiredAt + expiredMarker.length).trim().split(' ')[0];
    if (/^[0-9]{1,10}$/.test(id || '')) return { type: 'audio-expired', id };
  }
  const audioAt = text.indexOf(audioMarker);
  if (audioAt >= 0) {
    const fields = text.slice(audioAt + audioMarker.length).trim().split(' ');
    if (/^[0-9]{1,10}$/.test(fields[0] || '') && fields[1] === 'birdsong') {
      return { type: 'audio-play', id: fields[0] };
    }
  }
  return null;
}

export function formatAudioResult(id, status) {
  if (!/^[0-9]{1,10}$/.test(id)) throw new TypeError('Invalid audio request ID');
  if (!['PASS', 'FAIL', 'INCONCLUSIVE'].includes(status)) throw new TypeError('Invalid audio result');
  return `app audio-result ${id} ${status}`;
}
