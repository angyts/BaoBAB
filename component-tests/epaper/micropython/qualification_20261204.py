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
