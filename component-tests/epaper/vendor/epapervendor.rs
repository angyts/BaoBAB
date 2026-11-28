use crate::{CommonEnv, ShellCmdApi};
use bao1x_api::{IoSetup,IoxHal,IoxPort,IoxDir,IoxFunction,IoxEnable,IoxDriveStrength,IoxValue};
use std::{cell::RefCell,time::{Duration,Instant}};
use core::sync::atomic::{AtomicU8, Ordering};
static MOSI: AtomicU8 = AtomicU8::new(1);
fn pin_for(p:usize)->(IoxPort,u8){if p==4 {(IoxPort::PC,MOSI.load(Ordering::Relaxed))}else{PINS[p]}}
thread_local! { static CTX: RefCell<Option<State>> = RefCell::new(None); }
struct State { io:IoxHal, failed:bool, busy:Option<Instant>, bytes:usize, dc:bool, activation:Option<Instant>, saw_busy:bool, reason:&'static str }
const PINS:[(IoxPort,u8);6]=[(IoxPort::PB,3),(IoxPort::PB,2),(IoxPort::PC,3),(IoxPort::PB,4),(IoxPort::PC,1),(IoxPort::PC,0)];
fn put(io:&IoxHal,p:usize,v:bool){let (port,pin)=pin_for(p);io.set_gpio_pin_value(port,pin,if v {IoxValue::High}else{IoxValue::Low});}
fn get(io:&IoxHal,p:usize)->bool{let (port,pin)=pin_for(p);io.get_gpio_pin_value(port,pin)==IoxValue::High}
fn setup(io:&IoxHal){
 for p in [2usize,0,1,4,5,3] {
 let (port,pin)=pin_for(p);
 io.setup_pin(port,pin,Some(IoxDir::Input),Some(IoxFunction::Gpio),Some(IoxEnable::Enable),Some(IoxEnable::Disable),Some(IoxEnable::Disable),Some(IoxDriveStrength::Drive2mA));
 if p!=3 {put(io,p,p==2||p==0);io.setup_pin(port,pin,Some(IoxDir::Output),None,None,None,None,None); }
 }
}
#[no_mangle] extern "C" fn DEV_Digital_Write(pin:u16,v:u8){CTX.with(|c|{if let Some(s)=c.borrow_mut().as_mut(){if !s.failed && (pin as usize)<3 {if pin==1{s.dc=v!=0;} put(&s.io,pin as usize,v!=0); if pin==2 && v!=0 && s.activation.is_some() && get(&s.io,3){s.saw_busy=true;} }}});}
#[no_mangle] extern "C" fn DEV_Digital_Read(_pin:u16)->u8{CTX.with(|c|{let mut b=c.borrow_mut();let s=b.as_mut().unwrap();if s.failed{return 0} let high=get(&s.io,3);if let Some(t)=s.activation {if high{s.saw_busy=true;} if !high && s.saw_busy {log::info!("VENDOR activation BUSY released after {:?}",t.elapsed());s.activation=None;s.busy=None;return 0} if !s.saw_busy && t.elapsed()>=Duration::from_secs(2){s.failed=true;s.reason="activation never asserted BUSY";return 0} if t.elapsed()>=Duration::from_secs(30){s.failed=true;s.reason="activation BUSY timeout";return 0} return 1} if !high{s.busy=None;return 0} let start=s.busy.get_or_insert_with(Instant::now);if start.elapsed()>=Duration::from_secs(30){s.failed=true;s.reason="BUSY stuck HIGH";return 0} 1})}
#[no_mangle] extern "C" fn DEV_SPI_WriteByte(v:u8){CTX.with(|c|{let mut b=c.borrow_mut();let s=b.as_mut().unwrap();if s.failed{return} let m=1u16<<MOSI.load(Ordering::Relaxed);for bit in (0..8).rev(){let data=if (v>>bit)&1!=0{m}else{0};s.io.set_gpio_bank_value(IoxPort::PC,data,m|1);s.io.set_gpio_bank_value(IoxPort::PC,1,1);s.io.set_gpio_bank_value(IoxPort::PC,0,1);}s.bytes+=1;if !s.dc && (v==0x20||v==0x12){log::info!("VENDOR command 0x{:02x}",v);if v==0x20{s.activation=Some(Instant::now());s.saw_busy=false;}}});}
#[no_mangle] extern "C" fn DEV_Delay_ms(ms:u32){if !failed(){std::thread::sleep(Duration::from_millis(ms as u64));}}
extern "C" {fn EPD_2in13_V4_Init();fn EPD_2in13_V4_Clear();fn EPD_2in13_V4_Clear_Black();fn EPD_2in13_V4_Display(p:*mut u8);fn EPD_2in13_V4_Init_Fast();fn EPD_2in13_V4_Display_Fast(p:*mut u8);fn EPD_2in13_V4_Display_Base(p:*mut u8);fn EPD_2in13_V4_Display_Partial(p:*mut u8);fn EPD_2in13_V4_Sleep();}
fn failed()->bool{CTX.with(|c|c.borrow().as_ref().map(|s|s.failed).unwrap_or(true))}
fn stage(name:&str,f:impl FnOnce())->bool{if failed(){return false} log::info!("VENDOR stage {}",name);f();!failed()}
pub struct EpaperVendorCmd;
impl<'a> ShellCmdApi<'a> for EpaperVendorCmd{
 cmd_api!(epapervendor);
 fn process(&mut self,args:String,_env:&mut CommonEnv)->Result<Option<String>,xous::Error>{
 let a:Vec<_>=args.split_whitespace().collect();
 if matches!(a.as_slice(),["mosi","pc1"]|["mosi","pc2"]){let io=IoxHal::new();for pin in [1u8,2]{io.setup_pin(IoxPort::PC,pin,Some(IoxDir::Input),Some(IoxFunction::Gpio),None,Some(IoxEnable::Disable),None,None);}let pin=if a[1]=="pc1"{1}else{2};MOSI.store(pin,Ordering::Relaxed);return Ok(Some(format!("Selected PC{} (Dabao physical pin {}). Both MOSI candidates released. Power off before moving DIN; selection resets to PC1 on reboot.",pin,13-pin)));}
 if a==["info"] {return Ok(Some("Vendor V4 C adapter v4 / GPIO SPI mode 0 / 4000 bytes / no PWR GPIO / experimental".into()))}
 if !matches!(a.as_slice(),["gpio"]|["busy"]|["white"]|["black"]|["test"]|["full"]|["fast"]|["partial"]|["hold","mosi","high"]|["hold","mosi","low"]){return Ok(Some("epapervendor info|mosi pc1|mosi pc2|gpio|busy|white|black|hold mosi high|hold mosi low|test|full|fast|partial".into()))}
 let io=IoxHal::new();setup(&io);
 if a[0]=="busy" {let mut high=0;for _ in 0..100 {if get(&io,3){high+=1;}std::thread::sleep(Duration::from_millis(10));}return Ok(Some(format!("BUSY samples HIGH={} LOW={}; no reset or SPI",high,100-high)));}
 if a[0]=="hold"{put(&io,4,a[2]=="high");return Ok(Some("MOSI held; CS inactive. Measure now; reset or run gpio to release.".into()))}
 let mut report=format!("MOSI selected PC{}\n",MOSI.load(Ordering::Relaxed));let mut ok=true;
 for p in [1usize,4,5] {for v in [false,true]{put(&io,p,v);std::thread::sleep(Duration::from_millis(2));let actual=get(&io,p);ok &= actual==v;report.push_str(&format!("{} requested {} read {}\n",["RST","DC","CS","BUSY","MOSI","SCK"][p],v,actual));}put(&io,p,false);}
 log::info!("VENDOR GPIO: {}",report);
 if a[0]=="gpio" || !ok {return Ok(Some(format!("{}GPIO match={}; no refresh",report,ok)))}
 CTX.with(|c|*c.borrow_mut()=Some(State{io,failed:false,busy:None,bytes:0,dc:false,activation:None,saw_busy:false,reason:"none"}));
 let mut image=[0u8;4000];for y in 0..250 {for x in 0..16 {image[y*16+x]=if (y/16+x/2)%2==0{0xff}else{0};}}
 unsafe {
 stage("init",||EPD_2in13_V4_Init());
 if a[0]=="fast"{stage("fast init",||EPD_2in13_V4_Init_Fast());stage("fast pattern",||EPD_2in13_V4_Display_Fast(image.as_mut_ptr()));}
 else if a[0]=="partial"{stage("base",||EPD_2in13_V4_Display_Base(image.as_mut_ptr()));image[0..160].fill(0xff);stage("partial",||EPD_2in13_V4_Display_Partial(image.as_mut_ptr()));}
 else if a[0]=="white"{stage("white",||EPD_2in13_V4_Clear());}
 else if a[0]=="black"{stage("black",||EPD_2in13_V4_Clear_Black());}
 else {stage("white",||EPD_2in13_V4_Clear());if !failed(){std::thread::sleep(Duration::from_secs(2));}stage("black",||EPD_2in13_V4_Clear_Black());if !failed(){std::thread::sleep(Duration::from_secs(2));}stage("pattern",||EPD_2in13_V4_Display(image.as_mut_ptr()));}
 stage("sleep",||EPD_2in13_V4_Sleep());
 if !failed(){std::thread::sleep(Duration::from_secs(2));}
 }
 let result=CTX.with(|c|{let s=c.borrow_mut().take().unwrap();put(&s.io,2,true);put(&s.io,5,false);put(&s.io,4,false);format!("Vendor sequence ended: bytes={}, failed={}, reason={}. {} Verify panel visually.",s.bytes,s.failed,s.reason,if s.failed{"Power off display; sleep not confirmed."}else{"Sleep command sent."})});
 Ok(Some(result))
 }
}
