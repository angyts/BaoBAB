/* BaoBAB native SDK adapter. Vendor protocol included unchanged. */
#include "bao.h"
#include "hardware/bio.h"
#include "tusb.h"
#include "dcd_corigine_udc.h"
#include "DEV_Config.h"
static const uint ports[]={GPIO_PORT_B,GPIO_PORT_B,GPIO_PORT_C,GPIO_PORT_B,GPIO_PORT_C,GPIO_PORT_C};
static const uint pins[]={3,2,3,4,2,0};
static bool failed;
static uint64_t busy_start;
static bool waiting;
static bool dc;
static bool reset_low;
static uint64_t reset_started, reset_duration, spi_started, spi_duration;
static unsigned bytes_sent, busy_high, busy_low;
static void number(uint64_t n){char b[24];unsigned i=0;do{b[i++]=(char)(48+n%10);n/=10;}while(n);while(i){tud_cdc_write(&b[--i],1);}tud_cdc_write_flush();}
static bool activation, seen;
static uint64_t activated;
static void usb_poll(void){dcd_corigine_poll_pending_events(0);tud_task();}
static void say(const char *s){uint32_t n=0; while(s[n]!='\0') ++n; tud_cdc_write(s,n);tud_cdc_write_flush();usb_poll();}
static void put(unsigned p,bool v){gpio_put(ports[p],pins[p],v);}
static bool get(unsigned p){return gpio_get(ports[p],pins[p]);}
void DEV_Digital_Write(UWORD p,UBYTE v){if(!failed){put(p,v!=0);if(p==0){if(!v){reset_started=millis();reset_low=true;}else if(reset_low){reset_duration=millis()-reset_started;reset_low=false;}}if(p==1)dc=v!=0;if(p==2 && v && activation){activated=millis();seen=get(3);}}}
UBYTE DEV_Digital_Read(UWORD p){
 if(failed)return 0;
 bool h=get(p);if(h)busy_high++;else busy_low++;uint64_t now=millis();
 if(activation){if(h)seen=true;if(seen&&!h){activation=false;waiting=false;say("BUSY cycle observed\r\n");return 0;}if((!seen&&now-activated>=2000)||now-activated>=30000){failed=true;say("Activation BUSY failure\r\n");return 0;}return 1;}
 if(!h){waiting=false;return 0;}if(!waiting){waiting=true;busy_start=now;}if(now-busy_start>=30000){failed=true;say("BUSY timeout\r\n");return 0;}return 1;
}
/* Mode 0, MSB first: vendor DEV_SPI_SendData bit order, CS owned by V4. */
void DEV_SPI_WriteByte(UBYTE v){if(failed)return;UBYTE original=v;spi_started=millis();for(unsigned i=0;i<8;i++){put(5,0);put(4,(v&0x80)!=0);put(5,1);v<<=1;}put(5,0);spi_duration+=millis()-spi_started;bytes_sent++;if(!dc&&original==0x20){activation=true;seen=false;activated=millis();} }
void DEV_Delay_ms(UDOUBLE ms){if(failed)return;if(reset_low){delay_ms(ms);return;}while(ms--){delay_ms(1);usb_poll();}}
#include "EPD_2in13_V4.c"
static void setup(void){
 /* SDK bio_unmap_pin clears PIOSEL and restores GPIO AF.
    PC0/2/3 correspond to BIO16/18/19 in SDK and board documentation.
    Do not touch unrelated BIO channels or increase pad current. */
 for(unsigned p=0;p<6;p++)gpio_set_dir(ports[p],pins[p],false);
 bio_unmap_pin(16);bio_unmap_pin(18);bio_unmap_pin(19);
 static const unsigned order[]={2,0,1,4,5,3};
 for(unsigned i=0;i<6;i++){
  unsigned p=order[i];gpio_init(ports[p],pins[p]);
  if(p==3){gpio_set_schmitt(ports[p],pins[p],true);continue;}
  put(p,p==0||p==2);gpio_set_dir(ports[p],pins[p],true);
 }
}
static void release(void){put(2,1);put(5,0);put(4,0);put(1,0);put(0,0);for(unsigned p=0;p<6;p++)gpio_set_dir(ports[p],pins[p],false);}
static bool preflight(void){
 static const char *names[]={"RST","DC","CS","BUSY","MOSI PC2","SCK"};
 bool ok=true;
 for(unsigned p=1;p<6;p++){
  if(p==2||p==3)continue;
  put(p,0);delay_ms(2);bool lo=get(p);
  put(p,1);delay_ms(2);bool hi=get(p);
  put(p,0);
  say(names[p]);say(lo?" LOW=FAIL":" LOW=PASS");say(hi?" HIGH=PASS\r\n":" HIGH=FAIL\r\n");
  if(lo||!hi)ok=false;
 }
 say(get(3)?"BUSY idle HIGH\r\n":"BUSY idle LOW\r\n");
 return ok;
}
static uint8_t image[4000];
static void command(char c){
 if(c=='?'){say("PC2 native V4 diagnostics v4: g GPIO, b black, w white, t full, f fast, p partial, d DC hold, m MOSI hold, k SCK hold, c CS hold, r reset probe, s BUSY sample, ? help\r\n");return;}
 if(c=='d'||c=='m'||c=='k'||c=='c'){
 setup();unsigned p=c=='d'?1:c=='m'?4:c=='k'?5:2;
 say("Holding LOW 5 seconds, then HIGH 5 seconds; measure now\r\n");
 put(p,0);for(unsigned i=0;i<5000;i++){delay_ms(1);usb_poll();}
 put(p,1);say("HIGH now\r\n");for(unsigned i=0;i<5000;i++){delay_ms(1);usb_poll();}
 release();say("Released\r\n");return;
 }
 if(c=='r'||c=='s'){
 setup();unsigned hi=0,lo=0;uint64_t start=millis();
 if(c=='r'){put(0,0);delay_ms(2);put(0,1);say("Reset pulse elapsed ms: ");number(millis()-start);say("\r\n");}
 for(unsigned i=0;i<2000;i++){if(get(3))hi++;else lo++;delay_ms(1);usb_poll();}
 say("BUSY HIGH samples: ");number(hi);say(" LOW samples: ");number(lo);say("\r\n");release();return;
 }
 if(c!='g'&&c!='b'&&c!='w'&&c!='t'&&c!='f'&&c!='p')return;
 failed=false;waiting=false;activation=false;seen=false;reset_low=false;reset_duration=0;spi_duration=0;bytes_sent=0;busy_high=0;busy_low=0;setup();
 if(!preflight()){say("GPIO FAIL; no refresh\r\n");release();return;}say("GPIO PASS\r\n");
 if(c=='g'){release();return;}
 for(unsigned i=0;i<4000;i++)image[i]=((i/256+i%16/2)&1)?0xff:0;
 if(c=='f'){EPD_2in13_V4_Init_Fast();if(!failed)EPD_2in13_V4_Display_Fast(image);}
 else {EPD_2in13_V4_Init();if(!failed&&(c=='w'||c=='t')){say("white\r\n");EPD_2in13_V4_Clear();DEV_Delay_ms(2000);}if(!failed&&(c=='b'||c=='t')){say("black\r\n");EPD_2in13_V4_Clear_Black();DEV_Delay_ms(2000);}if(!failed&&c=='t'){say("pattern\r\n");EPD_2in13_V4_Display(image);}if(!failed&&c=='p'){EPD_2in13_V4_Display_Base(image);for(unsigned i=0;i<160;i++)image[i]=0xff;if(!failed)EPD_2in13_V4_Display_Partial(image);}}
 if(!failed){EPD_2in13_V4_Sleep();DEV_Delay_ms(2000);}
 say("RESET low ms (software): ");number(reset_duration);say("\r\nSPI bytes: ");number(bytes_sent);say(" summed byte ms (coarse): ");number(spi_duration);say("\r\nBUSY HIGH polls: ");number(busy_high);say(" LOW polls: ");number(busy_low);say("\r\n");release();say(failed?"FAILED; disconnect display power\r\n":"Sequence ended; verify visible refresh\r\n");
}
