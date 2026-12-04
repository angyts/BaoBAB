# Reconstructed from successful REPL experiments, not rerun as a file.
# Import/load manually; no refresh on import. Observe panel cooldowns.
from machine import Pin, SoftSPI
import time
import framebuf
cs=Pin(Pin.cpu.PC3,Pin.OUT,value=1)
dc=Pin(Pin.cpu.PB2,Pin.OUT,value=0)
rst=Pin(Pin.cpu.PB3,Pin.OUT,value=1)
busy=Pin(Pin.cpu.PB4,Pin.IN)
spi=SoftSPI(baudrate=500000,polarity=0,phase=0,bits=8,firstbit=SoftSPI.MSB,sck=Pin(Pin.cpu.PC0),mosi=Pin(Pin.cpu.PC2),miso=Pin(Pin.cpu.PC1))
buf=bytearray(4000)
fb=framebuf.FrameBuffer(buf,122,250,framebuf.MONO_HLSB,128)
rotation=90

def write_data(data):
    dc.value(1)
    cs.value(0)
    try:
        spi.write(data)
    finally:
        cs.value(1)

def cmd(c,data=None):
    dc.value(0)
    cs.value(0)
    try:
        spi.write(bytes([c]))
    finally:
        cs.value(1)
    if data is not None:
        write_data(data)

def wait_idle(timeout=30000):
    start=time.ticks_ms()
    while busy.value():
        if time.ticks_diff(time.ticks_ms(),start)>=timeout:
            raise RuntimeError("BUSY timeout")
        time.sleep_ms(1)
    time.sleep_ms(10)

def reset():
    rst.value(1)
    time.sleep_ms(20)
    rst.value(0)
    time.sleep_ms(2)
    rst.value(1)
    time.sleep_ms(20)
    wait_idle()

def window():
    cmd(0x44,bytes([0,15]))
    cmd(0x45,bytes([0,0,249,0]))
    cursor()

def cursor():
    cmd(0x4e,bytes([0]))
    cmd(0x4f,bytes([0,0]))

def activate(mode,strict=True):
    wait_idle()
    cmd(0x22,bytes([mode]))
    start=time.ticks_us()
    cmd(0x20)
    limit=2000000 if strict else 20000
    while not busy.value() and time.ticks_diff(time.ticks_us(),start)<limit:
        pass
    seen=bool(busy.value())
    if strict and not seen:
        raise RuntimeError("BUSY never asserted")
    asserted=time.ticks_us()
    while busy.value():
        if time.ticks_diff(time.ticks_us(),asserted)>30000000:
            raise RuntimeError("BUSY timeout")
    end=time.ticks_us()
    print("Mode",hex(mode),"BUSY observed",seen,"activation us",time.ticks_diff(end,start))
    time.sleep_ms(10)

def init():
    reset()
    cmd(0x12)
    wait_idle()
    cmd(0x01,bytes([249,0,0]))
    cmd(0x11,bytes([3]))
    window()
    cmd(0x3c,bytes([5]))
    cmd(0x21,bytes([0,128]))
    cmd(0x18,bytes([128]))
    wait_idle()

def init_fast():
    reset()
    cmd(0x12)
    wait_idle()
    cmd(0x18,bytes([128]))
    cmd(0x11,bytes([3]))
    window()
    activate(0xb1,False)
    cmd(0x1a,bytes([100,0]))
    activate(0x91,False)

def full(base=False):
    start=time.ticks_us()
    window()
    cmd(0x24,buf)
    if base:
        window()
        cmd(0x26,buf)
    print("Transfer us",time.ticks_diff(time.ticks_us(),start))
    activate(0xf7)

def fast():
    window()
    cmd(0x24,buf)
    activate(0xc7)

def prepare_partial():
    wait_idle()
    cmd(0x3c,bytes([128]))
    cmd(0x01,bytes([249,0,0]))
    cmd(0x11,bytes([3]))
    window()

def partial():
    rst.value(0)
    time.sleep_ms(1)
    rst.value(1)
    prepare_partial()
    cmd(0x24,buf)
    activate(0xff)

def partial_no_reset():
    prepare_partial()
    cmd(0x24,buf)
    activate(0xff)

def partial_minimal():
    # Requires active base image and prepare_partial; not after sleep.
    wait_idle()
    start=time.ticks_us()
    cursor()
    cmd(0x24,buf)
    print("Transfer us",time.ticks_diff(time.ticks_us(),start))
    activate(0xff)

def sleep():
    wait_idle()
    cmd(0x10,bytes([1]))
    time.sleep_ms(2000)

def lrect(x,y,w,h,color):
    if rotation==90:
        fb.fill_rect(y,250-x-w,h,w,color)
    else:
        fb.fill_rect(122-y-h,x,h,w,color)

def ltext(text,x,y,scale=2):
    glyph=bytearray(8)
    gf=framebuf.FrameBuffer(glyph,8,8,framebuf.MONO_HLSB)
    for ch in text:
        gf.fill(0)
        gf.text(ch,0,0,1)
        for yy in range(8):
            for xx in range(8):
                if gf.pixel(xx,yy):
                    lrect(x+xx*scale,y+yy*scale,scale,scale,0)
        x+=8*scale

def lborder(x,y,w,h,color):
    lrect(x,y,w,1,color)
    lrect(x,y+h-1,w,1,color)
    lrect(x,y,1,h,color)
    lrect(x+w-1,y,1,h,color)

def home_fast(selected=0):
    fb.fill(1)
    ltext("BaoBAB",8,5,2)
    ltext("READY",200,10,1)
    lrect(0,26,250,1,0)
    for i,name in enumerate(("Wallet","OTP","Games","Setup")):
        x=4+(i%2)*124
        y=32+(i//2)*38
        ltext(name,x+8,y+9,2)
        if i==selected:
            lborder(x,y,118,34,0)
            lborder(x+1,y+1,116,32,0)
    lrect(0,109,250,1,0)
    ltext("SELECT AN APP",8,112,1)

def draw_qr(rows,scale=3):
    size=len(rows)*scale
    if size>122:
        raise ValueError("QR too large")
    fb.fill(1)
    for y,row in enumerate(rows):
        for x,bit in enumerate(row):
            if bit=="1":
                lrect(246-size+x*scale,(122-size)//2+y*scale,scale,scale,0)
    ltext("Bitcoin",4,12,2)
    ltext("QR TEST",4,45,1)
    ltext("SCAN ME",4,65,1)

def spi_bench():
    cs.value(1)
    try:
        for hz in (100000,250000,500000,1000000,2000000,4000000):
            spi.init(baudrate=hz)
            start=time.ticks_us()
            spi.write(buf)
            elapsed=time.ticks_diff(time.ticks_us(),start)
            print(hz,elapsed,32000000000//max(1,elapsed))
    finally:
        spi.init(baudrate=500000)
        cs.value(1)


# Second session: reconstructed from individually tested REPL snippets.
# Only use dummy secrets. No automatic refresh on load.
previous = bytearray(4000)
land = framebuf.FrameBuffer(bytearray(3904),250,122,framebuf.MONO_HLSB,256)

def activate_precise(mode):
    wait_idle()
    cmd(0x22,bytes([mode]))
    start=time.ticks_us()
    cmd(0x20)
    while not busy.value():
        if time.ticks_diff(time.ticks_us(),start)>2000000:
            raise RuntimeError("No BUSY assertion")
    asserted=time.ticks_us()
    while busy.value():
        if time.ticks_diff(time.ticks_us(),asserted)>30000000:
            raise RuntimeError("BUSY timeout")
    released=time.ticks_us()
    print("Mode",hex(mode),"assert us",time.ticks_diff(asserted,start),
          "BUSY us",time.ticks_diff(released,asserted))
    time.sleep_ms(10)

def gx_region_write(x,y,w,h):
    if w<=0 or h<=0 or x<0 or y<0 or x+w>122 or y+h>250:
        raise ValueError("Invalid region")
    x0=x//8
    x1=(x+w-1)//8
    y1=y+h-1
    cmd(0x11,bytes([3]))
    cmd(0x44,bytes([x0,x1]))
    cmd(0x45,bytes([y&255,y>>8,y1&255,y1>>8]))
    cmd(0x4e,bytes([x0]))
    cmd(0x4f,bytes([y&255,y>>8]))
    data=bytearray()
    for row in range(y,y+h):
        data.extend(buf[row*16+x0:row*16+x1+1])
    cmd(0x24,data)
    print("Region bytes:",len(data))

def gx_region(x,y,w,h):
    wait_idle()
    gx_region_write(x,y,w,h)
    activate_precise(0xfc)
    gx_region_write(x,y,w,h)

def gx_partial():
    gx_region(0,0,122,250)

def gx_poweroff():
    activate(0x83,strict=False)
    sleep()

def gx_fast_full():
    window()
    cmd(0x26,buf)
    window()
    cmd(0x24,buf)
    cmd(0x1a,bytes([100]))
    activate_precise(0xd7)

def dirty_region():
    left,right,top,bottom=16,-1,250,-1
    for y in range(250):
        for x in range(16):
            i=y*16+x
            if buf[i]!=previous[i]:
                left=min(left,x)
                right=max(right,x)
                top=min(top,y)
                bottom=max(bottom,y)
    if right<left:
        return None
    return (left*8,top,min(122,(right+1)*8)-left*8,bottom-top+1)

def auto_base():
    full(base=True)
    previous[:]=buf

def auto_refresh():
    # Requires active, valid base; never use after sleep or failure.
    start=time.ticks_us()
    region=dirty_region()
    print("Diff us:",time.ticks_diff(time.ticks_us(),start))
    if region is None:
        print("No changes; refresh skipped")
        return
    print("Dirty region:",region)
    gx_region(*region)
    previous[:]=buf

def gx_move(old_x,new_x):
    fb.fill_rect(old_x,80,24,24,1)
    fb.fill_rect(new_x,80,24,24,0)
    left=min(old_x,new_x)
    gx_region(left,80,max(old_x,new_x)+24-left,24)

def gx_move_odd(old_x,old_y,new_x,new_y):
    fb.fill_rect(old_x,old_y,17,19,1)
    fb.fill_rect(new_x,new_y,17,19,0)
    left,top=min(old_x,new_x),min(old_y,new_y)
    gx_region(left,top,max(old_x,new_x)+17-left,max(old_y,new_y)+19-top)

def ghost_pattern(n):
    fb.fill(1)
    ltext("GHOST TEST",8,8,2)
    ltext(str(n),210,8,2)
    for i in range(6):
        x=8+i*40
        if (i+n)%2==0:
            lrect(x,35,34,75,0)
        else:
            lborder(x,35,34,75,0)

def clipping_test():
    original=bytes(buf)
    try:
        fb.fill(1)
        for x,y in ((-10,-10),(112,-10),(-10,240),(112,240)):
            fb.fill_rect(x,y,20,20,0)
        assert sum(1 for y in range(250) for x in range(122) if fb.pixel(x,y)==0)==400
        assert len(buf)==4000
        print("CLIPPING PASS")
    finally:
        buf[:]=original

def read_reg(reg,count=1):
    if reg not in (0x1b,0x27,0x2d,0x2e,0x2f,0x35):
        raise ValueError("Unsupported read command")
    wait_idle()
    cs.value(1)
    sck.value(0)
    mosi.init(Pin.OUT,value=0)
    dc.value(0)
    cs.value(0)
    try:
        spi.write(bytes([reg]))
        mosi.init(Pin.IN)
        dc.value(1)
        time.sleep_us(10)
        result=bytearray(count)
        for i in range(count):
            value=0
            for bit in range(8):
                sck.value(1)
                time.sleep_us(5)
                value=(value<<1)|mosi.value()
                sck.value(0)
                time.sleep_us(5)
            result[i]=value
        return result
    finally:
        cs.value(1)
        sck.value(0)
        mosi.init(Pin.OUT,value=0)
        dc.value(0)

def read_plane(plane,count=4000):
    cmd(0x41,bytes([plane]))
    window()
    return read_reg(0x27,count+1)[1:]

def ram_read_test():
    pattern=bytes([0,255,170,85,18,52,129,126,1,2,4,8,16,32,64,128])
    window()
    cmd(0x24,pattern)
    actual=read_plane(0,len(pattern))
    print("Expected:",pattern.hex(),"Actual:",actual.hex())
    assert actual==pattern

def restore_ram():
    for command in (0x24,0x26):
        window()
        cmd(command,buf)
    cmd(0x41,bytes([0]))
    window()

def ram_exhaustive():
    patterns=(("Zeros",bytes(4000)),("Ones",bytes([255])*4000),
              ("Alternating",bytes([170,85])*2000),
              ("Sequence",bytes(range(256))*15+bytes(range(160))))
    passed=0
    try:
        for plane,command in ((0,0x24),(1,0x26)):
            for name,pattern in patterns:
                window()
                cmd(command,pattern)
                start=time.ticks_ms()
                actual=read_plane(plane)
                elapsed=time.ticks_diff(time.ticks_ms(),start)
                errors=sum(1 for i in range(4000) if actual[i]!=pattern[i])
                print("RAM",hex(command),name,"Errors",errors,"Read ms",elapsed)
                passed+=int(errors==0)
        print("Passed:",passed,"/ 8")
        assert passed==8
    finally:
        restore_ram()
        sleep()

def wipe_controller_ram():
    blank=bytes([255])*4000
    for plane,command in ((0,0x24),(1,0x26)):
        wait_idle()
        window()
        cmd(command,blank)
        if read_plane(plane)!=blank:
            raise RuntimeError("RAM WIPE FAILED")
        print("RAM",hex(command),"WIPE VERIFIED")
    cmd(0x41,bytes([0]))
    window()

def secure_clean():
    # Diagnostic only; not production zeroization. Start asleep or safely powered off.
    # 180 s is the tested conservative interval, not a qualified minimum.
    init()
    buf[:]=bytes(4000)
    full(base=True)
    sleep()
    time.sleep(180)
    init()
    buf[:]=bytes([255])*4000
    full(base=True)
    wipe_controller_ram()
    buf[:]=bytes(4000)
    previous[:]=bytes(4000)
    land.fill(0)
    assert all(b==0 for b in buf)
    assert all(b==0 for b in previous)
    sleep()
    print("SECURE CLEAN PASS")
