// Browser-side EIP-1559 preparation and verification using viem.
import { createPublicClient, http, parseEther, parseUnits, encodeFunctionData, parseAbi, getAddress, parseTransaction, recoverTransactionAddress, keccak256 } from 'viem';
export async function prepareTransfer(network, endpoint, sender, draft, nonceOverride='') {
  const url = new URL(endpoint);
  if (url.protocol !== 'https:' && !(url.protocol === 'http:' && ['localhost','127.0.0.1','[::1]'].includes(url.hostname))) throw new Error('Invalid RPC URL');
  if (url.username || url.password) throw new Error('RPC credentials unsupported');
  const client = createPublicClient({ transport: http(url.href, {timeout:15000,retryCount:0}) });
  if (await client.getChainId() !== network.chainId || draft.chainId !== network.chainId) throw new Error('Chain mismatch');
  const from=getAddress(sender), recipient=getAddress(draft.address);
  const token=draft.token;
  let to=recipient,value=0n,data='0x';
  if(draft.swap){
    const call=draft.swap;
    if(call.chainId!==11155111||network.chainId!==11155111||getAddress(call.to)!==getAddress('0x3bFA4769FB09eefC5a80d6E87c3B9C650f7Ae48E')||call.value!==0n)throw new Error('Unsupported swap');
    to=getAddress(call.to);data=call.data;
    await client.call({account:from,to,data,value:0n});
  }else if(draft.approval){
    if(!token||token.chainId!==network.chainId)throw new Error('Token chain mismatch');
    to=getAddress(token.address);
    const units=BigInt(draft.approval.amount);
    if(units<0n||units>=1n<<256n||[to,recipient].some(a=>/^0x0{40}$/i.test(a)))throw new Error('Invalid approval');
    const abi=parseAbi(['function approve(address,uint256) returns (bool)']);
    data=encodeFunctionData({abi,functionName:'approve',args:[recipient,units]});
    const simulation=await client.simulateContract({account:from,address:to,abi,functionName:'approve',args:[recipient,units]});
    if(simulation.result!==true)throw new Error('Approval simulation failed');
  }else if(token){
    if(token.chainId!==network.chainId)throw new Error('Token chain mismatch');
    to=getAddress(token.address);
    if(!Number.isInteger(token.decimals)||token.decimals<0||token.decimals>255)throw new Error('Invalid token decimals');
    if(!/^\d+(\.\d+)?$/.test(draft.amount)||(draft.amount.split('.')[1]||'').length>token.decimals)throw new Error('Invalid token amount precision');
    const units=parseUnits(draft.amount,token.decimals);
    if(units<=0n||units>=1n<<128n)throw new Error('Token amount exceeds device limits');
    if(/^0x0{40}$/i.test(to)||/^0x0{40}$/i.test(recipient))throw new Error('Zero address');
    const abi=parseAbi(['function transfer(address,uint256) returns (bool)','function balanceOf(address) view returns (uint256)','function decimals() view returns (uint8)']);
    if(await client.readContract({address:to,abi,functionName:'decimals'})!==token.decimals)throw new Error('Token decimals mismatch');
    if(await client.readContract({address:to,abi,functionName:'balanceOf',args:[from]})<units)throw new Error('Insufficient token balance');
    data=encodeFunctionData({abi,functionName:'transfer',args:[recipient,units]});
    const simulation=await client.simulateContract({account:from,address:to,abi,functionName:'transfer',args:[recipient,units]});
    if(simulation.result!==true)throw new Error('Token transfer simulation did not return true');
  }else value=parseEther(draft.amount);
  const pendingNonce=await client.getTransactionCount({address:from,blockTag:'pending'});
  if(nonceOverride!=='' && (!/^\d+$/.test(nonceOverride)||!Number.isSafeInteger(Number(nonceOverride)))) throw new Error('Invalid manual nonce');
  const nonce=nonceOverride===''?pendingNonce:Number(nonceOverride);
  const gas=await client.estimateGas({account:from,to,value,data});
  const fees=await client.estimateFeesPerGas({type:'eip1559'});
  const tx=Object.freeze({chainId:network.chainId,nonce,gas,to,value,...(token||draft.swap?{data}:{}),maxFeePerGas:fees.maxFeePerGas,maxPriorityFeePerGas:fees.maxPriorityFeePerGas});
  if ((!token&&!draft.swap&&value<=0n) || gas<21000n || tx.maxPriorityFeePerGas>tx.maxFeePerGas || tx.maxFeePerGas<=0n) throw new Error('Invalid transfer');
  if (await client.getBalance({address:from}) < value+gas*tx.maxFeePerGas) throw new Error('Insufficient balance including maximum fee');
  return {client,from,tx,wire:encodeWire(tx)};
}
export function encodeWire(tx) {
  const n=(v,size)=>{const b=BigInt(v);if(b<0n || b>=1n<<BigInt(size*8)) throw new Error('Field exceeds device limits');return b.toString(16).padStart(size*2,'0');};
  const base=n(tx.chainId,8)+n(tx.nonce,8)+n(tx.maxPriorityFeePerGas,16)+n(tx.maxFeePerGas,16)+n(tx.gas,8)+getAddress(tx.to).slice(2)+n(tx.value,16);
  const data=tx.data??'0x';
  if(data==='0x')return base;
  if(data.slice(0,10).toLowerCase()==='0x04e45aaf'){
    if(tx.chainId!==11155111||getAddress(tx.to)!==getAddress('0x3bFA4769FB09eefC5a80d6E87c3B9C650f7Ae48E')||tx.value!==0n||!/^0x[0-9a-f]{456}$/i.test(data))throw new Error('Invalid swap calldata');
    const words=Array.from({length:7},(_,i)=>data.slice(10+i*64,74+i*64));
    for(const i of [0,1,3])if(!/^0{24}[0-9a-f]{40}$/i.test(words[i])||BigInt('0x'+words[i])===0n)throw new Error('Invalid swap address');
    if(words[0].toLowerCase()===words[1].toLowerCase()||!/^0{56}[0-9a-f]{8}$/i.test(words[2])||![100,500,3000,10000].includes(Number('0x'+words[2]))||!/^0{64}$/.test(words[6]))throw new Error('Unsupported swap parameters');
    for(const i of [4,5])if(!/^0{32}[0-9a-f]{32}$/i.test(words[i])||BigInt('0x'+words[i])===0n)throw new Error('Invalid swap amount');
    return base+words[0].slice(24)+words[1].slice(24)+words[3].slice(24)+words[2].slice(56)+words[4].slice(32)+words[5].slice(32);
  }
  if(tx.value===0n && /^0x095ea7b30{24}[0-9a-f]{104}$/i.test(data))return base+data.slice(34,74)+data.slice(74,138);
  if(tx.value!==0n||!/^0xa9059cbb0{24}[0-9a-f]{40}0{32}[0-9a-f]{32}$/i.test(data))throw new Error('Unsupported token calldata');
  return base+data.slice(34,74)+data.slice(106,138);
}
export async function verifySigned(prepared,raw) {
  if (!/^0x02[0-9a-fA-F]+$/.test(raw) || raw.length>900 || raw.length%2) throw new Error('Invalid signed envelope');
  const actual=parseTransaction(raw), expected=prepared.tx;
  if(actual.type!=='eip1559' || (actual.data??'0x').toLowerCase()!==(expected.data??'0x').toLowerCase() || (actual.accessList??[]).length) throw new Error('Unexpected transaction type or payload');
  // viem may omit RLP zero-valued nonce; normalize only that canonical default.
  if (BigInt(actual.nonce ?? 0) !== BigInt(expected.nonce)) throw new Error('Signed field mismatch: nonce');
  for(const key of ['chainId','gas','value','maxFeePerGas','maxPriorityFeePerGas']) if((key==='value'?(actual[key]??0n):actual[key])!==expected[key]) throw new Error('Signed field mismatch: '+key);
  if(getAddress(actual.to)!==expected.to || getAddress(await recoverTransactionAddress({serializedTransaction:raw}))!==prepared.from) throw new Error('Recipient or signer mismatch');
  return keccak256(raw);
}
export async function broadcastTransfer(prepared,raw) {
  const expectedHash=await verifySigned(prepared,raw);
  if(await prepared.client.getChainId()!==prepared.tx.chainId) throw new Error('RPC chain changed');
  const hash=await prepared.client.sendRawTransaction({serializedTransaction:raw});
  if(hash.toLowerCase()!==expectedHash.toLowerCase()) throw new Error('RPC returned unexpected hash; check transaction status before retrying');
  return hash;
}
