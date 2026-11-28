from pathlib import Path
import sys, shutil
src=Path(__file__).resolve().parent
sdk=Path(sys.argv[1]).resolve()
dest=sdk/"examples/usb_cdc"
main=dest/"main.c"
backup=dest/"main.c.baobab-original"
if not backup.exists(): shutil.copyfile(main,backup)
s=backup.read_text()
anchor="static void echo_task(void)"
if s.count(anchor)!=1: raise SystemExit("Unexpected SDK USB example")
start=s.index(anchor)
end=s.index("int main(void)",start)
s=s[:start]+'#include "native_adapter.h"\nstatic void echo_task(void){while(tud_cdc_available()){uint8_t c; if(tud_cdc_read(&c,1)==1)command((char)c);else break;}}\n'+s[end:]
for n in ["native_adapter.h","DEV_Config.h","Debug.h","EPD_2in13_V4.c","EPD_2in13_V4.h"]:
    # SDK builds only main.c; use .inc for included vendor source.
    target=n.replace(".c",".inc") if n=="EPD_2in13_V4.c" else n
    data=(src/n).read_text()
    if n=="native_adapter.h": data=data.replace("EPD_2in13_V4.c","EPD_2in13_V4.inc")
    (dest/target).write_text(data)
main.write_text(s)
print("Installed into SDK usb_cdc example; original main saved. Build only; no flash.")
