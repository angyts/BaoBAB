//! Qualified Dabao 2x5 nine-button matrix scanner.
//! Construct once in the Welcome owner process and reuse for navigation and
//! explicit tests. Exclusive ownership of PB1/PB5/PC1/PC7/PC9/PC12/PB14 is required.
use bao1x_api::{IoSetup, IoGpio, IoxDir, IoxDriveStrength, IoxEnable, IoxFunction, IoxHal, IoxPort, IoxValue};
use ticktimer::Ticktimer;
const ROWS: [(IoxPort,u8);2] = [(IoxPort::PB,5),(IoxPort::PB,1)];
const COLS: [(IoxPort,u8);5] = [(IoxPort::PC,12),(IoxPort::PC,9),(IoxPort::PC,7),(IoxPort::PC,1),(IoxPort::PB,14)];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(u16)]
pub enum Button { Right=1, Down=2, Up=4, Select=8, Left=16, UpperLeft=32, UpperRight=64, LowerLeft=128, LowerRight=256 }
pub const BUTTONS:[Button;9]=[Button::Right,Button::Down,Button::Up,Button::Select,Button::Left,Button::UpperLeft,Button::UpperRight,Button::LowerLeft,Button::LowerRight];
pub struct ButtonMatrix { io:IoxHal }
impl ButtonMatrix {
 fn input(io:&IoxHal,p:IoxPort,n:u8,pullup:bool) {
  io.set_gpio_pin_dir(p,n,IoxDir::Input);
  io.setup_pin(p,n,Some(IoxDir::Input),Some(IoxFunction::Gpio),Some(IoxEnable::Enable),Some(if pullup {IoxEnable::Enable}else{IoxEnable::Disable}),Some(IoxEnable::Disable),Some(IoxDriveStrength::Drive2mA));
 }
 pub fn new()->Self {
  let matrix=Self{io:IoxHal::new()};
  matrix.activate();
  matrix
 }
 /// Configure the matrix for scanning after a bounded test temporarily
 /// released the pins. This is called by the single Welcome owner.
 pub fn activate(&self) {
  for (p,n) in ROWS {
   Self::input(&self.io,p,n,false);
   self.io.set_gpio_pin_value(p,n,IoxValue::Low);
  }
  for (p,n) in COLS { Self::input(&self.io,p,n,true); }
 }
 pub fn scan_raw(&self,timer:&Ticktimer)->u16 {
  let mut state=0u16;
  for (ri,(p,n)) in ROWS.iter().copied().enumerate() {
   for (rp,rn) in ROWS { self.io.set_gpio_pin_dir(rp,rn,IoxDir::Input); }
   self.io.set_gpio_pin_value(p,n,IoxValue::Low);
   self.io.set_gpio_pin_dir(p,n,IoxDir::Output);
   let _=timer.sleep_ms(1);
   let pb=self.io.get_gpio_bank_value(IoxPort::PB);
   let pc=self.io.get_gpio_bank_value(IoxPort::PC);
   for (ci,(cp,cn)) in COLS.iter().copied().enumerate() {
    let bank=if matches!(cp,IoxPort::PB) {pb}else{pc};
    if bank&(1u32<<cn)==0 {state|=1u16<<(ri*5+ci);}
   }
   self.io.set_gpio_pin_dir(p,n,IoxDir::Input);
  }
  state
 }
 pub fn ambiguous(raw:u16)->bool {
  let r1=raw&0x1f; let r2=(raw>>5)&0x1f;
  r2&0x10!=0 || (r1&r2).count_ones()>=2
 }
 pub fn release(&self) {
  for (p,n) in ROWS {Self::input(&self.io,p,n,false);}
  for (p,n) in COLS {Self::input(&self.io,p,n,false);}
 }
}
impl Drop for ButtonMatrix {fn drop(&mut self){self.release();}}
pub struct Debouncer {stable:u16,candidate:u16,since_ms:u64}
impl Debouncer {
 pub const fn new()->Self {Self{stable:0,candidate:0,since_ms:0}}
 pub fn cancel(&mut self, now:u64) { self.stable=u16::MAX; self.candidate=u16::MAX; self.since_ms=now; }
 pub fn update(&mut self,raw:u16,now:u64)->Option<u16> {
  if raw!=self.candidate {self.candidate=raw;self.since_ms=now;}
  if self.candidate!=self.stable && now.saturating_sub(self.since_ms)>=20 {
   self.stable=self.candidate; Some(self.stable)
  } else {None}
 }
}
#[cfg(test)]
mod tests {
 use super::*;
 #[test] fn masks_are_unique(){let mut all=0u16;for b in BUTTONS{let m=b as u16;assert_eq!(all&m,0);all|=m;}assert_eq!(all,0x1ff);}
 #[test] fn absent_contact_and_ghosts_are_rejected(){assert!(ButtonMatrix::ambiguous(1<<9));assert!(ButtonMatrix::ambiguous((1<<0)|(1<<1)|(1<<5)|(1<<6)));assert!(!ButtonMatrix::ambiguous((1<<0)|(1<<6)));}
 #[test] fn debounce_requires_twenty_ms(){let mut d=Debouncer::new();assert_eq!(d.update(1,0),None);assert_eq!(d.update(1,19),None);assert_eq!(d.update(1,20),Some(1));assert_eq!(d.update(0,21),None);assert_eq!(d.update(0,41),Some(0));}
}
