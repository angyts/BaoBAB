export function speakReview(draft) {
  const synth=globalThis.speechSynthesis;
  const voice=synth?.getVoices().find(v=>v.localService && /^en(?:-|$)/i.test(v.lang));
  if (!voice) return false;
  synth.cancel();
  const utterance=new SpeechSynthesisUtterance(draft.speech);
  utterance.voice=voice; synth.speak(utterance); return true;
}
