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
    pub token: Option<TokenTransfer>,
    pub approval: Option<Approval>,
    pub swap: Option<Swap>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenTransfer { pub recipient: [u8;20], pub amount: u128 }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Approval { pub spender: [u8;20], pub amount: [u8;32] }
impl Approval { pub fn unlimited(&self)->bool {self.amount==[255;32]} }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Swap {pub token_in:[u8;20],pub token_out:[u8;20],pub recipient:[u8;20],pub fee:u32,pub amount_in:u128,pub minimum_out:u128}
pub const SEPOLIA_ROUTER:[u8;20]=[0x3b,0xfa,0x47,0x69,0xfb,0x09,0xee,0xfc,0x5a,0x80,0xd6,0xe8,0x7c,0x3b,0x9c,0x65,0x0f,0x7a,0xe4,0x8e];
pub const SEPOLIA_USDC: [u8;20] = [0x1c,0x7d,0x4b,0x19,0x6c,0xb0,0xc7,0xb0,0x1d,0x74,0x3f,0xbc,0x61,0x16,0xa9,0x02,0x37,0x9c,0x72,0x38];
fn bytes(out: &mut Vec<u8>, data: &[u8]) {
    if data.len()==1 && data[0]<128 { out.push(data[0]); }
    else { if data.len()<56 {out.push(0x80+data.len() as u8);} else {if data.len()<256 {out.extend_from_slice(&[0xb8,data.len() as u8]);}else{assert!(data.len()<65536);out.push(0xb9);out.extend_from_slice(&(data.len() as u16).to_be_bytes());}} out.extend_from_slice(data); }
}
fn number(out: &mut Vec<u8>, n: u128) {
    let b=n.to_be_bytes();
    let i=b.iter().position(|&v|v!=0).unwrap_or(b.len());
    bytes(out,&b[i..]);
}
fn envelope(body: &[u8]) -> Vec<u8> {
    let mut out=vec![2];
    if body.len()<56 { out.push(0xc0+body.len() as u8); }
    else if body.len()<256 { out.extend_from_slice(&[0xf8,body.len() as u8]); } else { assert!(body.len()<65536); out.push(0xf9); out.extend_from_slice(&(body.len() as u16).to_be_bytes()); }
    out.extend_from_slice(body); out
}
impl Transfer {
    pub fn maximum_fee(&self)->Option<u128> {
        if self.chain_id==0 || self.to==[0;20] || self.gas_limit<21000 || self.priority_fee>self.max_fee || self.max_fee==0 { return None; }
        if let Some(s)=&self.swap {
            if self.token.is_some() || self.approval.is_some() || self.value!=0 || self.chain_id!=11155111 || self.to!=SEPOLIA_ROUTER || s.token_in==s.token_out || [s.token_in,s.token_out,s.recipient].contains(&[0;20]) || !matches!(s.fee,100|500|3000|10000) || s.amount_in==0 || s.minimum_out==0 {return None;}
        }
        if let Some(a)=&self.approval {
            if self.token.is_some() || self.value!=0 || a.spender==[0;20] {return None;}
        }
        match &self.token {
            None if self.value==0 && self.approval.is_none() && self.swap.is_none() => return None,
            // Token identity is a review policy, not an encoder allowlist.
            Some(t) if self.value!=0 || t.amount==0 || t.recipient==[0;20] => return None,
            _ => {}
        }
        let fee=self.max_fee.checked_mul(self.gas_limit as u128)?;
        self.value.checked_add(fee)?;
        Some(fee)
    }
    fn fields(&self)->Option<Vec<u8>> {
        self.maximum_fee()?;
        let mut b=Vec::with_capacity(128);
        for n in [self.chain_id as u128,self.nonce as u128,self.priority_fee,self.max_fee,self.gas_limit as u128] { number(&mut b,n); }
        bytes(&mut b,&self.to); number(&mut b,self.value);
        if let Some(s)=&self.swap {
            let mut data=[0u8;228];
            data[..4].copy_from_slice(&[0x04,0xe4,0x5a,0xaf]);
            data[16..36].copy_from_slice(&s.token_in);
            data[48..68].copy_from_slice(&s.token_out);
            data[96..100].copy_from_slice(&s.fee.to_be_bytes());
            data[112..132].copy_from_slice(&s.recipient);
            data[148..164].copy_from_slice(&s.amount_in.to_be_bytes());
            data[180..196].copy_from_slice(&s.minimum_out.to_be_bytes());
            bytes(&mut b,&data);
        } else if let Some(a)=&self.approval {
            let mut data=[0u8;68];
            data[..4].copy_from_slice(&[0x09,0x5e,0xa7,0xb3]);
            data[16..36].copy_from_slice(&a.spender);
            data[36..68].copy_from_slice(&a.amount);
            bytes(&mut b,&data);
        } else if let Some(t)=&self.token {
            let mut data=[0u8;68];
            data[..4].copy_from_slice(&[0xa9,0x05,0x9c,0xbb]);
            data[16..36].copy_from_slice(&t.recipient);
            data[52..68].copy_from_slice(&t.amount.to_be_bytes());
            bytes(&mut b,&data);
        } else { b.push(0x80); }
        b.push(0xc0); // empty access list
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
    fn fixture()->Transfer { Transfer{chain_id:11155111,nonce:0,priority_fee:1,max_fee:2,gas_limit:21000,to:[0x11;20],value:1,token:None,approval:None,swap:None} }
    #[test] fn unsigned_vector() {
        let mut expected=vec![2,0xe2,0x83,0xaa,0x36,0xa7,0x80,1,2,0x82,0x52,0x08,0x94];
        expected.extend_from_slice(&[0x11;20]); expected.extend_from_slice(&[1,0x80,0xc0]);
        assert_eq!(fixture().unsigned().unwrap(),expected);
    }
    #[test] fn wire_roundtrip_and_signature_recovery() {
        let t=fixture();
        let mut wire=Vec::new();
        wire.extend_from_slice(&t.chain_id.to_be_bytes());
        wire.extend_from_slice(&t.nonce.to_be_bytes());
        wire.extend_from_slice(&t.priority_fee.to_be_bytes());
        wire.extend_from_slice(&t.max_fee.to_be_bytes());
        wire.extend_from_slice(&t.gas_limit.to_be_bytes());
        wire.extend_from_slice(&t.to);
        wire.extend_from_slice(&t.value.to_be_bytes());
        assert_eq!(Transfer::decode_wire(&wire),Some(t.clone()));
        assert!(Transfer::decode_wire(&wire[..91]).is_none());
        // Public fixture only. Recover the signer from the actual signed envelope.
        let root=[0u8;32];
        let raw=t.sign(&root).unwrap();
        let fields=t.fields().unwrap();
        assert_eq!(&raw[..2], &[2,0xf8]);
        assert_eq!(raw[2] as usize,raw.len()-3);
        assert_eq!(&raw[3..3+fields.len()],fields.as_slice());
        let mut tail=&raw[3+fields.len()..];
        let parity=match tail[0] {0x80=>0,1=>1,_=>panic!("invalid parity")};
        tail=&tail[1..];
        fn scalar(tail:&mut &[u8])->[u8;32] {
            let prefix=tail[0];
            let mut out=[0;32];
            if prefix<128 {out[31]=prefix; *tail=&tail[1..];}
            else {let n=(prefix-128) as usize; assert!((1..=32).contains(&n));out[32-n..].copy_from_slice(&tail[1..1+n]);*tail=&tail[1+n..];}
            out
        }
        let r=scalar(&mut tail); let s=scalar(&mut tail);
        assert!(tail.is_empty());
        let sig=k256::ecdsa::Signature::from_scalars(r,s).unwrap();
        assert!(sig.normalize_s().is_none());
        let hash=Keccak256::digest(t.unsigned().unwrap());
        let key=k256::ecdsa::VerifyingKey::recover_from_prehash(&hash,&sig,k256::ecdsa::RecoveryId::from_byte(parity).unwrap()).unwrap();
        let public=key.to_encoded_point(false);
        let recovered=Keccak256::digest(&public.as_bytes()[1..]);
        let expected=crate::wallet_crypto::address(&crate::wallet_crypto::mnemonic(&root).unwrap()).unwrap();
        assert_eq!(&recovered[12..],&expected[..]);
    }
    #[test] fn token_wire_and_canonical_calldata() {
        let mut wire=vec![0u8;TOKEN_WIRE_LEN];
        wire[..8].copy_from_slice(&11155111u64.to_be_bytes());
        wire[16..32].copy_from_slice(&1u128.to_be_bytes());
        wire[32..48].copy_from_slice(&2u128.to_be_bytes());
        wire[48..56].copy_from_slice(&65000u64.to_be_bytes());
        wire[56..76].copy_from_slice(&SEPOLIA_USDC);
        wire[92..112].fill(0x22);
        wire[112..128].copy_from_slice(&1000000u128.to_be_bytes());
        let t=Transfer::decode_wire(&wire).unwrap();
        let mut expected=vec![0xb8,68,0xa9,0x05,0x9c,0xbb];
        expected.extend_from_slice(&[0;12]);
        expected.extend_from_slice(&[0x22;20]);
        expected.extend_from_slice(&[0;16]);
        expected.extend_from_slice(&1000000u128.to_be_bytes());
        expected.push(0xc0);
        assert!(t.fields().unwrap().ends_with(&expected));
        assert!(t.sign(&[0;32]).is_some());
        assert!(Transfer::decode_wire(&wire[..127]).is_none());
        wire[91]=1;
        assert!(Transfer::decode_wire(&wire).is_none());
        wire[91]=0;
        wire[112..128].fill(0);
        assert!(Transfer::decode_wire(&wire).is_none());
    }
    #[test] fn approval_full_width_and_revocation() {
        let mut t=fixture();
        t.value=0;
        t.approval=Some(Approval{spender:[0x22;20],amount:[255;32]});
        assert!(t.approval.as_ref().unwrap().unlimited());
        let mut expected=vec![0xb8,68,0x09,0x5e,0xa7,0xb3];
        expected.extend_from_slice(&[0;12]);
        expected.extend_from_slice(&[0x22;20]);
        expected.extend_from_slice(&[255;32]);
        expected.push(0xc0);
        assert!(t.fields().unwrap().ends_with(&expected));
        t.approval.as_mut().unwrap().amount=[0;32];
        assert!(!t.approval.as_ref().unwrap().unlimited());
        assert!(t.unsigned().is_some());
        t.value=1;
        assert!(t.unsigned().is_none());
    }
    #[test] fn swap_canonical_fields_and_router_policy() {
        let mut t=fixture();
        t.value=0;t.to=SEPOLIA_ROUTER;t.gas_limit=150000;
        t.swap=Some(Swap{token_in:[0x11;20],token_out:[0x22;20],recipient:[0x33;20],fee:100,amount_in:1000000,minimum_out:1980});
        let mut expected=vec![0xb8,228,0x04,0xe4,0x5a,0xaf];
        for a in [[0x11;20],[0x22;20]] {expected.extend_from_slice(&[0;12]);expected.extend_from_slice(&a);}
        expected.extend_from_slice(&[0;28]);expected.extend_from_slice(&100u32.to_be_bytes());
        expected.extend_from_slice(&[0;12]);expected.extend_from_slice(&[0x33;20]);
        for n in [1000000u128,1980] {expected.extend_from_slice(&[0;16]);expected.extend_from_slice(&n.to_be_bytes());}
        expected.extend_from_slice(&[0;32]);expected.push(0xc0);
        assert!(t.fields().unwrap().ends_with(&expected));
        assert!(t.sign(&[0;32]).is_some());
        t.to=[0x44;20];assert!(t.unsigned().is_none());
        t.to=SEPOLIA_ROUTER;t.swap.as_mut().unwrap().minimum_out=0;
        assert!(t.unsigned().is_none());
    }
    #[test] fn rejects_overflow_and_invalid_fees() {
        let mut t=fixture(); t.max_fee=u128::MAX; assert!(t.unsigned().is_none());
        t.max_fee=1;t.priority_fee=2;assert!(t.unsigned().is_none());
    }
}

 // Fixed-width transport fields, big endian. No host-provided hash or calldata.
 pub const WIRE_LEN: usize = 92;
 pub const TOKEN_WIRE_LEN: usize = 128;
 pub const APPROVAL_WIRE_LEN: usize = 144;
 pub const SWAP_WIRE_LEN:usize=188;
 impl Transfer {
     pub fn decode_wire(b: &[u8]) -> Option<Self> {
         if !matches!(b.len(),WIRE_LEN|TOKEN_WIRE_LEN|APPROVAL_WIRE_LEN|SWAP_WIRE_LEN) { return None; }
         let t=Self {
             chain_id:u64::from_be_bytes(b[0..8].try_into().ok()?),
             nonce:u64::from_be_bytes(b[8..16].try_into().ok()?),
             priority_fee:u128::from_be_bytes(b[16..32].try_into().ok()?),
             max_fee:u128::from_be_bytes(b[32..48].try_into().ok()?),
             gas_limit:u64::from_be_bytes(b[48..56].try_into().ok()?),
             to:b[56..76].try_into().ok()?,
             value:u128::from_be_bytes(b[76..92].try_into().ok()?),
             swap:if b.len()==SWAP_WIRE_LEN {Some(Swap{token_in:b[92..112].try_into().ok()?,token_out:b[112..132].try_into().ok()?,recipient:b[132..152].try_into().ok()?,fee:u32::from_be_bytes(b[152..156].try_into().ok()?),amount_in:u128::from_be_bytes(b[156..172].try_into().ok()?),minimum_out:u128::from_be_bytes(b[172..188].try_into().ok()?)})}else{None},
             approval:if b.len()==APPROVAL_WIRE_LEN {Some(Approval{spender:b[92..112].try_into().ok()?,amount:b[112..144].try_into().ok()?})}else{None},
             token:if b.len()==TOKEN_WIRE_LEN {Some(TokenTransfer{recipient:b[92..112].try_into().ok()?,amount:u128::from_be_bytes(b[112..128].try_into().ok()?)})}else{None},
         };
         t.maximum_fee()?; Some(t)
     }
 }
