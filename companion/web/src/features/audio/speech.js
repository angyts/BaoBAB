export function speakReview(draft) {
  const synth=globalThis.speechSynthesis;
  const voice=synth?.getVoices().find(v=>v.localService && /^en(?:-|$)/i.test(v.lang));
  if (!voice) return false;
  synth.cancel();
  const utterance=new SpeechSynthesisUtterance(draft.speech);
  utterance.voice=voice; synth.speak(utterance); return true;
}

export function speakRecipient(address) {
  const synth=globalThis.speechSynthesis;
  const voice=synth?.getVoices().find(v=>v.localService && /^en(?:-|$)/i.test(v.lang));
  if (!voice) return false;
  const chars=address.slice(2).toLowerCase().match(/.{1,4}/g);
  synth.cancel();
  const utterance=new SpeechSynthesisUtterance('Recipient address. Zero X. '+chars.map(g=>g.split('').join(' ')).join('. '));
  utterance.voice=voice; utterance.rate=0.8; synth.speak(utterance);
  return true;
}
export function cancelSpeech() { globalThis.speechSynthesis?.cancel(); }
