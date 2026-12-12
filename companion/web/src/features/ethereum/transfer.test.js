import test from 'node:test';
import assert from 'node:assert/strict';
import { privateKeyToAccount } from 'viem/accounts';
import { serializeTransaction, keccak256 } from 'viem';
import { encodeWire, verifySigned } from './transfer.js';
// Public development key, never fund.
const account=privateKeyToAccount('0x'+'01'.padStart(64,'0'));
const tx={type:'eip1559',chainId:11155111,nonce:0,gas:21000n,to:'0x'+'11'.repeat(20),value:1n,maxFeePerGas:2n,maxPriorityFeePerGas:1n};
test('wire layout and independent unsigned vector',()=>{
 assert.equal(encodeWire(tx).length,184);
 assert.equal(serializeTransaction(tx),'0x02e283aa36a780010282520894'+'11'.repeat(20)+'0180c0');
 assert.throws(()=>encodeWire({...tx,value:1n<<128n}));
});
test('signed transfer matches immutable request and signer',async()=>{
 const raw=await account.signTransaction(tx);
 const prepared={tx,from:account.address};
 assert.equal(await verifySigned(prepared,raw),keccak256(raw));
 for(const patch of [{value:2n},{chainId:1},{nonce:1},{gas:22000n},{maxFeePerGas:3n},{maxPriorityFeePerGas:2n},{to:'0x'+'22'.repeat(20)}]){
   await assert.rejects(verifySigned({...prepared,tx:{...tx,...patch}},raw));
 }
 await assert.rejects(verifySigned({...prepared,from:'0x'+'33'.repeat(20)},raw));
});

test('rejects signed calldata and access lists even with correct signer',async()=>{
 const prepared={tx,from:account.address};
 for(const patch of [{data:'0x1234'},{accessList:[{address:tx.to,storageKeys:[]}]}]){
   const raw=await account.signTransaction({...tx,...patch});
   await assert.rejects(verifySigned(prepared,raw));
 }
});
test('rejects malformed and non-EIP-1559 envelopes',async()=>{
 const prepared={tx,from:account.address};
 for(const raw of ['0x','0x02','0x02zz','0x01abcd','0x02'+'ff'.repeat(300)]){
   await assert.rejects(verifySigned(prepared,raw));
 }
});

const recipient='22'.repeat(20);
const units=1000000n;
const data='0xa9059cbb'+'0'.repeat(24)+recipient+units.toString(16).padStart(64,'0');
const tokenTx={...tx,value:0n,gas:65000n,data};
test('token wire matches firmware layout',()=>{
 const wire=encodeWire(tokenTx);
 assert.equal(wire.length,256);
 assert.equal(wire.slice(184,224),recipient);
 assert.equal(BigInt('0x'+wire.slice(224)),units);
 assert.throws(()=>encodeWire({...tokenTx,data:data+'00'}));
 assert.throws(()=>encodeWire({...tokenTx,value:1n}));
 assert.throws(()=>encodeWire({...tokenTx,data:data.replace('a9059cbb','deadbeef')}));
 assert.equal(encodeWire({...tokenTx,data:data.replace('a9059cbb','095ea7b3')}).length,288);
});
test('token signature binds exact calldata',async()=>{
 const raw=await account.signTransaction(tokenTx);
 const prepared={tx:tokenTx,from:account.address};
 assert.equal(await verifySigned(prepared,raw),keccak256(raw));
 for(const altered of [data.replace(recipient,'33'.repeat(20)),data.slice(0,-1)+'1',data.replace('a9059cbb','095ea7b3')]){
   await assert.rejects(verifySigned(prepared,await account.signTransaction({...tokenTx,data:altered})));
 }
});

test('approval wire preserves full uint256 allowance',()=>{
 const data='0x095ea7b3'+'0'.repeat(24)+'22'.repeat(20)+'ff'.repeat(32);
 const wire=encodeWire({...tx,value:0n,data});
 assert.equal(wire.length,288);
 assert.equal(wire.slice(184),'22'.repeat(20)+'ff'.repeat(32));
});
test('bounded swap wire and signature verification',async()=>{
 const {swapCall}=await import('./uniswap.js');
 const q={tokenIn:'0x'+'11'.repeat(20),tokenOut:'0x'+'22'.repeat(20),amountIn:1000000n,quotes:[{fee:100,amountOut:2000n,minimumOut:1980n}]};
 const call=swapCall(q,account.address);
 const swapTx={...tx,...call,gas:150000n};
 const wire=encodeWire(swapTx);
 assert.equal(wire.length,376);
 assert.equal(wire.slice(184,224),'11'.repeat(20));
 assert.equal(wire.slice(304,312),'00000064');
 const raw=await account.signTransaction(swapTx);
 assert.equal(await verifySigned({tx:swapTx,from:account.address},raw),keccak256(raw));
 await assert.rejects(verifySigned({tx:swapTx,from:account.address},await account.signTransaction({...swapTx,data:swapCall({...q,amountIn:1000001n},account.address).data})));
});
