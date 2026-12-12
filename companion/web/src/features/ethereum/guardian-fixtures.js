import { encodeFunctionData, parseAbi, maxUint256 } from 'viem';
import { BUILTIN_CONTRACTS } from './contract-registry.js';
import { inspectCall } from './guardian.js';
const abi=parseAbi(['function transfer(address,uint256) returns (bool)','function approve(address,uint256) returns (bool)']);
const chainId=11155111;
const token=BUILTIN_CONTRACTS[0].address;
const recipient='0x'+'11'.repeat(20);
const unknown='0x'+'22'.repeat(20);
const call=(functionName,amount)=>encodeFunctionData({abi,functionName,args:[recipient,amount]});
export function guardianExamples(){
 const fixtures=[
  {title:'Recognized USDC transfer',to:token,data:call('transfer',1000000n)},
  {title:'Unrecognized contract claiming USDC',to:unknown,data:call('transfer',1000000n)},
  {title:'Unlimited token approval',to:token,data:call('approve',maxUint256)},
  {title:'Unknown function / blind signing',to:unknown,data:'0x12345678'},
 ];
 return fixtures.map(({title,...tx})=>({title,report:inspectCall({chainId,...tx},BUILTIN_CONTRACTS),mode:'illustrative-only'}));
}
