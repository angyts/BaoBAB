import {parseAbi,getAddress,encodeFunctionData,maxUint256} from 'viem';
export const V3_SEPOLIA=Object.freeze({
 chainId:11155111,
 router:'0x3bFA4769FB09eefC5a80d6E87c3B9C650f7Ae48E',
 quoter:'0xEd1f6473345F45b75F8179591dd5bA1888cf2FB3',
 factory:'0x0227628f3F023bb0B980b67D528571c95c6DaC1c'
});
const abi=parseAbi(['function quoteExactInputSingle((address tokenIn,address tokenOut,uint256 amountIn,uint24 fee,uint160 sqrtPriceLimitX96) params) returns (uint256 amountOut,uint160 sqrtPriceX96After,uint32 initializedTicksCrossed,uint256 gasEstimate)']);
export function minimumOutput(amountOut,bps=100){
 if(typeof amountOut!=='bigint'||amountOut<=0n||!Number.isInteger(bps)||bps<0||bps>500)throw new Error('Invalid quote or slippage');
 const minimum=amountOut*BigInt(10000-bps)/10000n;
 if(minimum===0n)throw new Error('Minimum output rounds to zero');
 return minimum;
}
export async function quotePools(client,tokenIn,tokenOut,amountIn,bps=100){
 tokenIn=getAddress(tokenIn);tokenOut=getAddress(tokenOut);
 if(tokenIn===tokenOut||typeof amountIn!=='bigint'||amountIn<=0n)throw new Error('Invalid swap');
 if(await client.getChainId()!==V3_SEPOLIA.chainId)throw new Error('Sepolia required');
 const blockNumber=await client.getBlockNumber();
 const results=await Promise.allSettled([100,500,3000,10000].map(async fee=>{
  const {result}=await client.simulateContract({address:V3_SEPOLIA.quoter,abi,functionName:'quoteExactInputSingle',args:[{tokenIn,tokenOut,amountIn,fee,sqrtPriceLimitX96:0n}],blockNumber});
  const [amountOut,,,gasEstimate]=result;
  return {fee,amountOut,gasEstimate,minimumOut:minimumOutput(amountOut,bps)};
 }));
 if(await client.getChainId()!==V3_SEPOLIA.chainId)throw new Error('RPC chain changed');
 const quotes=results.filter(r=>r.status==='fulfilled').map(r=>r.value).sort((a,b)=>a.amountOut>b.amountOut?-1:a.amountOut<b.amountOut?1:0);
 if(!quotes.length)throw new Error('No usable quote');
 return {blockNumber,tokenIn,tokenOut,amountIn,quotes,failed:results.length-quotes.length};
}

const allowanceAbi=parseAbi(['function allowance(address owner,address spender) view returns (uint256)']);
export async function readSwapAllowance(client,token,owner){
 if(await client.getChainId()!==V3_SEPOLIA.chainId)throw new Error('Sepolia required');
 return client.readContract({address:getAddress(token),abi:allowanceAbi,functionName:'allowance',args:[getAddress(owner),getAddress(V3_SEPOLIA.router)]});
}

const approvalAbi=parseAbi(['function approve(address spender,uint256 amount) returns (bool)']);
export function swapApproval(token,amount){
 if(typeof amount!=='bigint'||amount<=0n||amount>maxUint256)throw new Error('Invalid approval amount');
 return Object.freeze({chainId:V3_SEPOLIA.chainId,to:getAddress(token),value:0n,data:encodeFunctionData({abi:approvalAbi,functionName:'approve',args:[getAddress(V3_SEPOLIA.router),amount]})});
}
const routerAbi=parseAbi(['function exactInputSingle((address tokenIn,address tokenOut,uint24 fee,address recipient,uint256 amountIn,uint256 amountOutMinimum,uint160 sqrtPriceLimitX96) params) payable returns (uint256 amountOut)']);
export function swapCall(quote,recipient){
 const best=quote.quotes[0];
 if(!best||![100,500,3000,10000].includes(best.fee)||quote.amountIn<=0n||best.minimumOut<=0n||best.minimumOut>best.amountOut)throw new Error('Invalid swap quote');
 const tokenIn=getAddress(quote.tokenIn),tokenOut=getAddress(quote.tokenOut);
 recipient=getAddress(recipient);
 if(tokenIn===tokenOut||[tokenIn,tokenOut,recipient].some(a=>/^0x0{40}$/i.test(a)))throw new Error('Invalid swap addresses');
 return Object.freeze({chainId:V3_SEPOLIA.chainId,to:getAddress(V3_SEPOLIA.router),value:0n,data:encodeFunctionData({abi:routerAbi,functionName:'exactInputSingle',args:[{tokenIn,tokenOut,fee:best.fee,recipient,amountIn:quote.amountIn,amountOutMinimum:best.minimumOut,sqrtPriceLimitX96:0n}]})});
}
