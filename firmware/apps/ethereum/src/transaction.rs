//! Bounded EIP-1559 native-value transfer encoding. No arbitrary hash signing.
use sha3::{Digest, Keccak256};
use zeroize::Zeroizing;
use bip32::{DerivationPath, XPrv};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transfer {
    pub chain_id: u64,
    pub nonce: u64,
    pub priority_fee: u128,
    pub max_fee: u128,
    pub gas_limit: u64,
    pub to: [u8;20],
    pub value: u128,
}
fn bytes(out: &mut Vec<u8>, data: &[u8]) {
    if data.len()==1 && data[0]<128 { out.push(data[0]); }
    else { assert!(data.len()<56); out.push(0x80+data.len() as u8); out.extend_from_slice(data); }
}
fn number(out: &mut Vec<u8>, n: u128) {
    let b=n.to_be_bytes();
    let i=b.iter().position(|&v|v!=0).unwrap_or(b.len());
    bytes(out,&b[i..]);
}
fn envelope(body: &[u8]) -> Vec<u8> {
    let mut out=vec![2];
    if body.len()<56 { out.push(0xc0+body.len() as u8); }
    else { assert!(body.len()<256); out.extend_from_slice(&[0xf8,body.len() as u8]); }
    out.extend_from_slice(body); out
}
impl Transfer {
    pub fn maximum_fee(&self)->Option<u128> {
        if self.chain_id==0 || self.to==[0;20] || self.value==0 || self.gas_limit<21000 || self.priority_fee>self.max_fee || self.max_fee==0 { return None; }
        let fee=self.max_fee.checked_mul(self.gas_limit as u128)?;
        self.value.checked_add(fee)?;
        Some(fee)
    }
    fn fields(&self)->Option<Vec<u8>> {
        self.maximum_fee()?;
        let mut b=Vec::with_capacity(128);
        for n in [self.chain_id as u128,self.nonce as u128,self.priority_fee,self.max_fee,self.gas_limit as u128] { number(&mut b,n); }
        bytes(&mut b,&self.to); number(&mut b,self.value);
        b.extend_from_slice(&[0x80,0xc0]); // empty calldata and access list
        Some(b)
    }
    pub fn unsigned(&self)->Option<Vec<u8>> { Some(envelope(&self.fields()?)) }
    // Caller MUST enforce fresh physical approval of this immutable transfer.
    pub(crate) fn sign(&self, entropy:&[u8;32])->Option<Vec<u8>> {
        let mut body=self.fields()?;
        let hash=Keccak256::digest(envelope(&body));
        let words=crate::wallet_crypto::mnemonic(entropy).ok()?;
        let seed=Zeroizing::new(words.to_seed_normalized(""));
        let path:DerivationPath="m/44'/60'/0'/0/0".parse().ok()?;
        let child=XPrv::derive_from_path(&seed[..],&path).ok()?;
        let (sig,id)=child.private_key().sign_prehash_recoverable(&hash).ok()?;
        if id.to_byte()>1 { return None; }
        number(&mut body,id.to_byte() as u128);
        let sig=sig.to_bytes();
        for part in sig.chunks_exact(32) {
            let i=part.iter().position(|&v|v!=0).unwrap_or(32);
            bytes(&mut body,&part[i..]);
        }
        Some(envelope(&body))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture()->Transfer { Transfer{chain_id:11155111,nonce:0,priority_fee:1,max_fee:2,gas_limit:21000,to:[0x11;20],value:1} }
    #[test] fn unsigned_vector() {
        let mut expected=vec![2,0xe2,0x83,0xaa,0x36,0xa7,0x80,1,2,0x82,0x52,0x08,0x94];
        expected.extend_from_slice(&[0x11;20]); expected.extend_from_slice(&[1,0x80,0xc0]);
        assert_eq!(fixture().unsigned().unwrap(),expected);
    }
    #[test] fn rejects_overflow_and_invalid_fees() {
        let mut t=fixture(); t.max_fee=u128::MAX; assert!(t.unsigned().is_none());
        t.max_fee=1;t.priority_fee=2;assert!(t.unsigned().is_none());
    }
}

 // Fixed-width transport fields, big endian. No host-provided hash or calldata.
 pub const WIRE_LEN: usize = 92;
 impl Transfer {
     pub fn decode_wire(b: &[u8]) -> Option<Self> {
         if b.len()!=WIRE_LEN { return None; }
         let t=Self {
             chain_id:u64::from_be_bytes(b[0..8].try_into().ok()?),
             nonce:u64::from_be_bytes(b[8..16].try_into().ok()?),
             priority_fee:u128::from_be_bytes(b[16..32].try_into().ok()?),
             max_fee:u128::from_be_bytes(b[32..48].try_into().ok()?),
             gas_limit:u64::from_be_bytes(b[48..56].try_into().ok()?),
             to:b[56..76].try_into().ok()?,
             value:u128::from_be_bytes(b[76..92].try_into().ok()?),
         };
         t.maximum_fee()?; Some(t)
     }
 }
