import { userContract, contractKey } from './contract-registry.js';
const KEY='baobab.contracts.v1';
const LIMIT=256;
export function loadContracts(storage=globalThis.localStorage) {
  const raw=storage.getItem(KEY);
  if(raw===null)return [];
  if(raw.length>262144)throw new Error('Contract storage exceeds limit');
  const entries=JSON.parse(raw);
  if(!Array.isArray(entries)||entries.length>LIMIT)throw new Error('Invalid contract storage');
  return entries.map(userContract);
}
export function saveContract(entry,storage=globalThis.localStorage) {
  const item=userContract(entry), key=contractKey(item.chainId,item.address);
  const entries=loadContracts(storage).filter(e=>contractKey(e.chainId,e.address)!==key);
  if(entries.length>=LIMIT)throw new Error('Contract address book full');
  entries.push(item);
  storage.setItem(KEY,JSON.stringify(entries));
  return entries;
}
export function removeContract(chainId,address,storage=globalThis.localStorage) {
  const key=contractKey(chainId,address);
  const entries=loadContracts(storage).filter(e=>contractKey(e.chainId,e.address)!==key);
  storage.setItem(KEY,JSON.stringify(entries));
  return entries;
}
