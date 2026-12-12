// Small, versioned line protocol. Log prefixes may precede the marker.
export function parseCompanionLine(line) {
  const text = String(line);
  const helloMarker = 'BAOBAB/1 HELLO OK';
  const helloAt = text.indexOf(helloMarker);
  if (helloAt >= 0) {
    const version = text.slice(helloAt + helloMarker.length).trim().split(' ')[0] || '1';
    return { type: 'hello', version };
  }
  return null;
}
