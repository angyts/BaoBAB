import { getAddress } from 'viem';

export const BUILTIN_CONTRACTS = Object.freeze([
  Object.freeze({chainId:11155111,address:'0x1c7D4B196Cb0C7B01d743Fbc6116a902379C7238',name:'USD Coin (testnet)',symbol:'USDC',decimals:6,kind:'erc20',source:'issuer',reference:'https://developers.circle.com/stablecoins/usdc-contract-addresses'}),
]);
export function contractKey(chainId,address) {
  if (!Number.isSafeInteger(chainId)||chainId<=0) throw new Error('Invalid chain ID');
  const canonical=getAddress(address);
  if (/^0x0{40}$/i.test(canonical)) throw new Error('Zero contract address');
  return chainId+':'+canonical.toLowerCase();
}
function normalize(entry,source) {
  contractKey(entry.chainId,entry.address);
  const kind=entry.kind??'erc20';
  if (!['erc20','dex','bridge','lending','other'].includes(kind)) throw new Error('Invalid contract kind');
  const clean=(s,max)=>{if(typeof s!=='string'||!s.trim()||s.length>max||/[\u0000-\u001f\u007f-\u009f\u202a-\u202e\u2066-\u2069]/u.test(s))throw new Error('Invalid metadata');return s.trim();};
  const out={chainId:entry.chainId,address:getAddress(entry.address),name:clean(entry.name,100),kind,source};
  if(kind==='erc20'){
    if(!Number.isInteger(entry.decimals)||entry.decimals<0||entry.decimals>255)throw new Error('Invalid decimals');
    out.symbol=clean(entry.symbol,32);out.decimals=entry.decimals;
  }
  return Object.freeze(out);
}
// Curated entries must be supplied by a pinned, validated list importer.
// User entries never inherit issuer or curated provenance.
export function createRegistry({curated=[],user=[]}={}) {
  const entries=new Map();
  for(const [list,source] of [[user,'user'],[curated,'curated'],[BUILTIN_CONTRACTS,'issuer']]){
    for(const entry of list){
      const item=normalize(entry,source);
      entries.set(contractKey(item.chainId,item.address),item);
    }
  }
  return Object.freeze({
    lookup:(chainId,address)=>entries.get(contractKey(chainId,address))??null,
    list:(chainId)=>Array.from(entries.values()).filter(e=>e.chainId===chainId),
  });
}
export function userContract(entry){return normalize(entry,'user');}
