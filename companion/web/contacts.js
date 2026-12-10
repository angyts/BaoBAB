// Local address book, scoped by chain. Labels are untrusted host metadata.
export const contactKey = 'baobab.contacts.v1';
export function contact(chainId,name,address) {
  name = name.trim(); address = address.trim();
  if (![1,11155111].includes(chainId) || !name || name.length>48 || /[\p{C}]/u.test(name) || !/^0x[0-9a-fA-F]{40}$/.test(address) || /^0x0{40}$/i.test(address)) throw new Error('Invalid contact');
  return {chainId,name,address};
}
export function findContact(list,chainId,address) {
  return list.find(c=>c.chainId===chainId && c.address.toLowerCase()===address.toLowerCase());
}
export function review(list,chainId,address,amount) {
  const recipient=contact(chainId,'Recipient',address);
  if (!/^(?:0|[1-9]\d{0,59})(?:\.\d{1,18})?$/.test(amount) || !/[1-9]/.test(amount)) throw new Error('Enter a positive ETH amount with up to 18 decimals');
  const known=findContact(list,chainId,recipient.address);
  const network=chainId===1?'Ethereum Mainnet':'Sepolia testnet';
  return Object.freeze({chainId,address:recipient.address,amount,name:known?.name??null, speech:known ? `You are preparing to send ${amount} ETH to ${known.name} on ${network}. Verify the address on your device.` : `You are preparing to send ${amount} ETH to someone not in your contact list on ${network}. Are you sure?`});
}
export function speakReview(draft) {
  const synth=globalThis.speechSynthesis;
  const voice=synth?.getVoices().find(v=>v.localService && /^en(?:-|$)/i.test(v.lang));
  if (!voice) return false;
  synth.cancel();
  const utterance=new SpeechSynthesisUtterance(draft.speech);
  utterance.voice=voice; synth.speak(utterance); return true;
}
