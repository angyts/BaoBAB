import { getAddress, parseAbi } from 'viem';
import { userContract, contractKey } from './contract-registry.js';
const abi=parseAbi(['function name() view returns (string)','function symbol() view returns (string)','function decimals() view returns (uint8)','function balanceOf(address) view returns (uint256)']);
export async function discoverToken(client,chainId,address,owner) {
  contractKey(chainId,address);
  address=getAddress(address); owner=getAddress(owner);
  if(await client.getChainId()!==chainId)throw new Error('RPC chain mismatch');
  const blockNumber=await client.getBlockNumber();
  const code=await client.getCode({address,blockNumber});
  if(!code||code==='0x')throw new Error('No contract code at address');
  const read=(functionName,args=[])=>client.readContract({address,abi,functionName,args,blockNumber});
  const [name,symbol,decimals,balance]=await Promise.all([read('name'),read('symbol'),read('decimals'),read('balanceOf',[owner])]);
  if(await client.getChainId()!==chainId)throw new Error('RPC chain changed');
  if(typeof balance!=='bigint'||balance<0n)throw new Error('Invalid token balance');
  const metadata=userContract({chainId,address,name,symbol,decimals:Number(decimals),kind:'erc20'});
  return {metadata,balance,blockNumber,source:'unverified-onchain'};
}
