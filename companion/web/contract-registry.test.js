import test from 'node:test';
import assert from 'node:assert/strict';
import {createRegistry,userContract,contractKey,BUILTIN_CONTRACTS} from './contract-registry.js';
const usdc=BUILTIN_CONTRACTS[0];
const custom={...usdc,address:'0x1111111111111111111111111111111111111111'};
test('issuer identity cannot be overwritten by user or curated metadata',()=>{
 const r=createRegistry({user:[{...usdc,symbol:'FAKE'}],curated:[{...usdc,symbol:'OTHER'}]});
 assert.equal(r.lookup(usdc.chainId,usdc.address).symbol,'USDC');
 assert.equal(r.lookup(usdc.chainId,usdc.address).source,'issuer');
});
test('identity is chain and address scoped, not symbol scoped',()=>{
 const r=createRegistry({user:[custom]});
 assert.equal(r.lookup(1,usdc.address),null);
 assert.equal(r.lookup(custom.chainId,custom.address).source,'user');
 assert.equal(r.lookup(usdc.chainId,usdc.address.toLowerCase()).source,'issuer');
});
test('user cannot claim issuer provenance',()=>{
 assert.equal(userContract({...custom,source:'issuer'}).source,'user');
});
test('reject malformed entries',()=>{
 for(const patch of [{chainId:0},{address:'0x0'},{decimals:256},{symbol:''},{name:'bad\u202e'}]){
  assert.throws(()=>userContract({...custom,...patch}));
 }
 assert.throws(()=>contractKey(1,'0x'+'0'.repeat(40)));
});
