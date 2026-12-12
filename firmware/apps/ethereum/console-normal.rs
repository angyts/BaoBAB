// Restricted BaoBAB product console. Replaces pinned upstream cmds.rs.
// Upstream integration interface retained; hardware command modules are not compiled.
use std::sync::{Arc, atomic::AtomicBool};
use xous::MessageEnvelope;

pub struct CmdEnv {
    names: xous_names::XousNames,
    timer: ticktimer::Ticktimer,
}

impl CmdEnv {
    pub fn new(_xns: &xous_names::XousNames, _echo: Arc<AtomicBool>) -> Self {
        Self {
            names: xous_names::XousNames::new().expect("Names unavailable"),
            timer: ticktimer::Ticktimer::new().expect("Ticktimer unavailable"),
        }
    }

    pub fn dispatch(&mut self, line: Option<&mut String>, _callback: Option<&MessageEnvelope>)
        -> Result<Option<String>, xous::Error>
    {
        let Some(line) = line else { return Ok(None); };
        let line = line.trim();
        let reply = match line {
            "?" => "? | version | eth app status | eth wallet status | eth wallet address | eth sign ...".into(),
            "version" => format!("Xous version: {}", self.timer.get_version()),
            "eth app status" => self.query(21),
            "eth wallet status" => self.query(11),
            "eth wallet address" => self.query(13),
            _ if line.starts_with("eth sign ") => self.sign(&line[9..]),
            _ => "ERR unsupported command".into(),
        };
        Ok(Some(reply))
    }

    fn query(&self, op: usize) -> String {
        let Ok(cid) = self.names.request_connection("_BaoBAB Ethereum_") else {
            return "ERR Ethereum unavailable".into();
        };
        match (op, xous::send_message(cid, xous::Message::new_blocking_scalar(op, 0, 0, 0, 0))) {
            (21, Ok(xous::Result::Scalar1(80))) => "BAOBAB/1 APP INACTIVE",
            (21, Ok(xous::Result::Scalar1(81))) => "BAOBAB/1 APP ETHEREUM",
            (11, Ok(xous::Result::Scalar1(50))) => "Blank candidate",
            (11, Ok(xous::Result::Scalar1(51))) => "Uninitialized",
            (11, Ok(xous::Result::Scalar1(52))) => "Record present",
            (11, Ok(xous::Result::Scalar1(53))) => "Interrupted provisioning",
            (11, Ok(xous::Result::Scalar1(54))) => "Corrupted or unknown record",
            (11, Ok(xous::Result::Scalar1(55))) => "Storage unavailable",
            (11, Ok(xous::Result::Scalar1(56))) => "Unsupported version",
            (13, Ok(xous::Result::Scalar1(62))) => "Wallet address verified",
            _ => "ERR Ethereum IPC",
        }.into()
    }

    fn sign(&self, request: &str) -> String {
        let failed = || String::from("BAOBAB/1 TX_FAILED");
        let Some((hex, checksum)) = request.split_once(':') else { return failed(); };
        if checksum.len() != 8 || !checksum.bytes().all(|b| b.is_ascii_hexdigit())
            || !matches!(hex.len(), 184 | 256 | 288 | 376)
            || !hex.bytes().all(|b| b.is_ascii_hexdigit()) { return failed(); }
        let Ok(checksum) = u32::from_str_radix(checksum, 16) else { return failed(); };
        let len = hex.len() / 2;
        let mut wire = [0u8; 192];
        for i in 0..len {
            let Ok(byte) = u8::from_str_radix(&hex[i*2..i*2+2], 16) else { return failed(); };
            wire[i] = byte;
        }
        let Ok(cid) = self.names.request_connection("_BaoBAB Ethereum_") else { return failed(); };
        let send = |op, a, b, c, d| xous::send_message(cid, xous::Message::new_blocking_scalar(op,a,b,c,d));
        if !matches!(send(18, if len == 92 { 0 } else { len }, 0, 0, 0), Ok(xous::Result::Scalar1(72))) {
            return failed();
        }
        for (i, chunk) in wire[..((len+11)/12)*12].chunks_exact(12).enumerate() {
            let word = |j: usize| u32::from_be_bytes([chunk[j],chunk[j+1],chunk[j+2],chunk[j+3]]) as usize;
            if !matches!(send(19,i*12,word(0),word(4),word(8)), Ok(xous::Result::Scalar1(72))) {
                return failed();
            }
        }
        if matches!(send(20,checksum as usize,1,0,0), Ok(xous::Result::Scalar1(74))) {
            "BAOBAB/1 TX_OK".into()
        } else { failed() }
    }
}
