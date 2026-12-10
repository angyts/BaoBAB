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
