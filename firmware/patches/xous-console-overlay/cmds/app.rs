use core::fmt::Write;
use String;
use xous::Message;
use xous_names::XousNames;

use crate::{CommonEnv, ShellCmdApi};

const WELCOME_CONTROL_SERVER: &str = "_BaoBaB Welcome Control_";
const CONTROL_STATUS: usize = 1;
const CONTROL_ACTIVATE: usize = 2;
const CONTROL_PAGE: usize = 4;
const CONTROL_BUTTON_TEST: usize = 5;
const CONTROL_ANIMATION_TEST: usize = 6;
const CONTROL_DISPLAY_TESTS: usize = 7;
const CONTROL_RAM_TEST: usize = 8;
const CONTROL_TEST_MENU: usize = 9;
const CONTROL_FAST_TEST: usize = 10;
const CONTROL_FF_TEST: usize = 11;
const CONTROL_SECURE_CLEAN: usize = 12;
const CONTROL_GHOST_TEST: usize = 13;
const CONTROL_BIO_TEST: usize = 14;
const CONTROL_GPIO_TEST: usize = 15;
const CONTROL_DISPLAY_SLEEP: usize = 17;
const CONTROL_INTEGRITY: usize = 18;
const CONTROL_USB_ECHO: usize = 19;
const CONTROL_MMU: usize = 20;
const CONTROL_MMU_FINISH: usize = 21;
const CONTROL_AUDIO_START: usize = 22;
const CONTROL_AUDIO_RESULT: usize = 23;

pub struct AppCmd;
static PCM: std::sync::Mutex<([i16;4000], usize, usize)> = std::sync::Mutex::new(([0;4000],0,0));

impl AppCmd {
    fn request(opcode: usize, arg1: usize) -> Result<(usize, usize), xous::Error> {
        let xns = XousNames::new()?;
        let cid = xns.request_connection_blocking(WELCOME_CONTROL_SERVER)?;
        match xous::send_message(cid, Message::new_blocking_scalar(opcode, arg1, 0, 0, 0))? {
            xous::Result::Scalar2(first, second) => Ok((first, second)),
            _ => Err(xous::Error::InternalError),
        }
    }

    fn request2(opcode: usize, arg1: usize, arg2: usize) -> Result<(usize, usize), xous::Error> {
        let xns = XousNames::new()?;
        let cid = xns.request_connection_blocking(WELCOME_CONTROL_SERVER)?;
        match xous::send_message(cid, Message::new_blocking_scalar(opcode, arg1, arg2, 0, 0))? {
            xous::Result::Scalar2(first, second) => Ok((first, second)),
            _ => Err(xous::Error::InternalError),
        }
    }

    fn state_name(state: usize) -> &'static str {
        match state {
            0 => "uninitialized",
            1 => "ready",
            2 => "refreshing",
            3 => "sleeping",
            4 => "fault",
            _ => "unknown",
        }
    }
}

impl<'a> ShellCmdApi<'a> for AppCmd {
    cmd_api!(app);

    fn process(&mut self, args: String, _env: &mut CommonEnv) -> Result<Option<String>, xous::Error> {
        let mut ret = String::new();
        let mut tokens = args.split(' ');
        let sub = tokens.next().unwrap_or("");
        let name = tokens.next().unwrap_or("");

        match (sub, name) {
            ("list", "") => { write!(ret, "Resident apps: welcome").unwrap(); }
            ("status", "welcome") => {
                let (state, diag) = Self::request(CONTROL_STATUS, 0)?;
                write!(ret, "welcome: {}; PB4_BUSY={}; TX_FIFO={}; RX_FIFO={}; last_error={}",
                    Self::state_name(state), diag & 1, (diag >> 8) & 0xff,
                    (diag >> 16) & 0xff, (diag >> 24) & 0xff).unwrap();
            }
            ("pcm", action) => {
                let mut state = PCM.lock().map_err(|_| xous::Error::InternalError)?;
                match action {
                    "begin" => {
                        state.0.fill(0); state.1=0; state.2=0;
                        if let Some(n)=tokens.next().and_then(|s| s.parse::<usize>().ok()).filter(|n| *n>0 && *n<=4000) {
                            state.1=n; write!(ret,"BBPCM BEGIN OK").unwrap();
                        } else { write!(ret,"BBPCM ERROR length").unwrap(); }
                    }
                    "data" => {
                        let offset=tokens.next().and_then(|s| s.parse::<usize>().ok());
                        let hex=tokens.next().unwrap_or("").as_bytes();
                        let mut values=[0i16;16];
                        let n=hex.len()/4;
                        let valid=offset==Some(state.2) && n>0 && n<=16 && hex.len()==n*4 && state.2+n<=state.1 &&
                            hex.chunks_exact(4).zip(values.iter_mut()).all(|(b,v)| {
                                if let Some(x)=core::str::from_utf8(b).ok().and_then(|s|u16::from_str_radix(s,16).ok()) {
                                    *v=x as i16; i32::from(*v).abs()<=512
                                } else { false }
                            });
                        if valid { let start=state.2; state.0[start..start+n].copy_from_slice(&values[..n]); state.2+=n; write!(ret,"BBPCM DATA OK {}",start).unwrap(); }
                        else { state.0.fill(0); state.1=0; state.2=0; write!(ret,"BBPCM ERROR data").unwrap(); }
                    }
                    "end" => {
                        if state.1>0 && state.1==state.2 { write!(ret,"BBPCM END OK samples={} playback=disabled",state.2).unwrap(); }
                        else { write!(ret,"BBPCM ERROR incomplete").unwrap(); }
                        state.0.fill(0); state.1=0; state.2=0;
                    }
                    "abort" => { state.0.fill(0); state.1=0; state.2=0; write!(ret,"BBPCM ABORT OK").unwrap(); }
                    _ => { write!(ret,"BBPCM ERROR command").unwrap(); }
                }
            }
            ("test", "mmu") => {
                let page = xous::map_memory(None, None, 4096, xous::MemoryFlags::R | xous::MemoryFlags::W)?;
                let ptr = page.as_mut_ptr() as *mut u32;
                // SAFETY: exclusively owned anonymous test page.
                unsafe { ptr.write_volatile(0x12345678); }
                let address = page.as_ptr() as usize;
                let response = Self::request(CONTROL_MMU, address);
                let intact = unsafe { ptr.read_volatile() == 0x12345678 };
                let final_check = if matches!(response, Ok((1, _))) {
                    unsafe { ptr.write_volatile(0x87654321); }
                    Self::request(CONTROL_MMU_FINISH, address)
                } else { Ok((0, address)) };
                let final_intact = unsafe { ptr.read_volatile() == if matches!(response, Ok((1, _))) { 0x87654321 } else { 0x12345678 } };
                xous::unmap_memory(page)?;
                let (matched, returned) = response?;
                let (verified, final_address) = final_check?;
                let status = if !intact || !final_intact || matched == 2 || verified == 2 { "FAIL" } else if matched == 1 && verified == 1 && returned == address && final_address == address { "PASS" } else { "INCONCLUSIVE" };
                write!(ret, "MMU same virtual address {:08x}: {}", address, status).unwrap();
            }
            ("test", "usb") => {
                let challenge = tokens.next().and_then(|s| u32::from_str_radix(s, 16).ok());
                if let Some(challenge) = challenge {
                    let (echo, marker) = Self::request(CONTROL_USB_ECHO, challenge as usize)?;
                    write!(ret, "USB echo {:08x} IPC={} host comparison required", echo, echo == challenge as usize && marker == 0x4242).unwrap();
                } else {
                    write!(ret, "usage: app test usb <hex-u32>").unwrap();
                }
            }
            ("test", "audio") => {
                let (request_id, timeout_ms) = Self::request(CONTROL_AUDIO_START, 0)?;
                if request_id == 0 { write!(ret, "audio test busy; an earlier request is still pending").unwrap(); }
                else { write!(ret, "client birdsong requested id={}; keep browser companion connected and confirm playback there (timeout={}ms)", request_id, timeout_ms).unwrap(); }
            }
            ("audio-result", request_id) => {
                let id = request_id.parse::<u32>().ok();
                let status = match tokens.next().unwrap_or("") { "PASS" => Some(1), "FAIL" => Some(2), "INCONCLUSIVE" => Some(3), _ => None };
                if let (Some(id), Some(status)) = (id, status) {
                    let (accepted, _) = Self::request2(CONTROL_AUDIO_RESULT, id as usize, status)?;
                    write!(ret, "client audio result id={} accepted={}", id, accepted == 1).unwrap();
                } else { write!(ret, "usage: app audio-result <request-id> PASS|FAIL|INCONCLUSIVE").unwrap(); }
            }
            ("test", "integrity") => {
                let (pass, packed) = Self::request(CONTROL_INTEGRITY, 0)?;
                write!(ret, "integrity: pass={} fail={} unavailable={}", pass, packed & 0xff, (packed >> 8) & 0xff).unwrap();
            }
            ("sleep", "display") => {
                let (state, result) = Self::request(CONTROL_DISPLAY_SLEEP, 0)?;
                write!(ret, "display sleep returned {}; result={}", Self::state_name(state), result).unwrap();
            }
            ("start", "welcome") => {
                let (state, diag) = Self::request(CONTROL_ACTIVATE, 0)?;
                write!(ret, "welcome activation returned {}; PB4_BUSY={}; TX_FIFO={}; RX_FIFO={}; last_error={}",
                    Self::state_name(state), diag & 1, (diag >> 8) & 0xff,
                    (diag >> 16) & 0xff, (diag >> 24) & 0xff).unwrap();
            }
            ("page", "next") => {
                let (state, _) = Self::request(CONTROL_PAGE, 0)?;
                write!(ret, "welcome page advanced; state={}", Self::state_name(state)).unwrap();
            }
            ("page", "prev") | ("page", "previous") => {
                let (state, _) = Self::request(CONTROL_PAGE, 1)?;
                write!(ret, "welcome page reversed; state={}", Self::state_name(state)).unwrap();
            }
            ("test", "menu") => {
                let (state, result) = Self::request(CONTROL_TEST_MENU, 0)?;
                write!(ret, "physical Select confirmation returned {}; result={}", Self::state_name(state), result).unwrap();
            }
            ("test", "display") => {
                let (state, result) = Self::request(CONTROL_DISPLAY_TESTS, 0)?;
                write!(ret, "display test returned {}; result={}", Self::state_name(state), result).unwrap();
            }
            ("test", "ghost") => {
                let (state, result) = Self::request(CONTROL_GHOST_TEST, 0)?;
                write!(ret, "ghosting test returned {}; result={}", Self::state_name(state), result).unwrap();
            }
            ("clean", "display") => {
                let (state, result) = Self::request(CONTROL_SECURE_CLEAN, 0)?;
                write!(ret, "secure_clean returned {}; result={}", Self::state_name(state), result).unwrap();
            }
            ("test", "ff") => {
                let (state, result) = Self::request(CONTROL_FF_TEST, 0)?;
                write!(ret, "FF partial test returned {}; result={}", Self::state_name(state), result).unwrap();
            }
            ("test", "fast") => {
                let (state, result) = Self::request(CONTROL_FAST_TEST, 0)?;
                write!(ret, "B1/91/C7 fast test returned {}; result={}", Self::state_name(state), result).unwrap();
            }
            ("test", "ram") => {
                let (state, result) = Self::request(CONTROL_RAM_TEST, 0)?;
                write!(ret, "RAM test returned {}; result={}", Self::state_name(state), result).unwrap();
            }
            ("test", "buttons") => {
                let (state, result) = Self::request(CONTROL_BUTTON_TEST, 0)?;
                write!(ret, "button test returned {}; result={}", Self::state_name(state), result).unwrap();
            }
            ("test", "bio") => {
                let (state, result) = Self::request(CONTROL_BIO_TEST, 0)?;
                write!(ret, "BIO 500kHz qualification returned {}; result={}", Self::state_name(state), result).unwrap();
            }
            ("test", "gpio") => {
                let (state, result) = Self::request(CONTROL_GPIO_TEST, 0)?;
                write!(ret, "GPIO fallback selected {}; result={}", Self::state_name(state), result).unwrap();
            }
            ("test", "animation") => {
                let (state, result) = Self::request(CONTROL_ANIMATION_TEST, 0)?;
                write!(ret, "animation benchmark returned {}; result={}", Self::state_name(state), result).unwrap();
            }
            _ => { write!(ret, "app [list] [status welcome] [start welcome] [page next|prev] [sleep display] [clean display] [test audio|integrity|mmu|usb <hex-u32>|menu|display|bio|gpio|ff|fast|ghost|ram|buttons|animation] [audio-result <id> PASS|FAIL|INCONCLUSIVE]").unwrap(); }
        }
        Ok(Some(ret))
    }
}
