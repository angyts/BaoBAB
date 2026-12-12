import {parseAbi, BaseError, ContractFunctionRevertedError} from 'viem';
export const HONEYPOT_FIXTURE='0x54F3fc502307c1B87267D8c6859C6e7100258e18';
const abi=parseAbi(['function simulateBuy(uint256 amount) pure returns (uint256)','function simulateSell(uint256 amount) pure returns (uint256)','error SellRestricted()']);
export async function probeHoneypot(client){
 if(await client.getChainId()!==11155111)throw new Error('Sepolia required');
 const blockNumber=await client.getBlockNumber();
 const probe=async functionName=>{
  try{
   const result=await client.readContract({address:HONEYPOT_FIXTURE,abi,functionName,args:[1000000000000000000n],blockNumber});
   return {status:'success',amount:result.toString()};
  }catch(e){
   const revert=e instanceof BaseError?e.walk(x=>x instanceof ContractFunctionRevertedError):null;
   if(revert instanceof ContractFunctionRevertedError)return {status:'reverted',reason:revert.data?.errorName??'Unknown revert'};
   return {status:'inconclusive'};
  }
 };
 const [buy,sell]=await Promise.all([probe('simulateBuy'),probe('simulateSell')]);
 if(await client.getChainId()!==11155111)throw new Error('RPC chain changed');
 return {buy,sell,blockNumber,restricted:buy.status==='success'&&sell.status==='reverted'&&sell.reason==='SellRestricted',mode:'educational-fixture'};
}
