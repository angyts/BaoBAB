# Load after qualification_20261204.py in the same REPL namespace.
# Reconstructed from hardware-tested snippets; combined file not rerun.
# No automatic refresh on load. Use dummy secrets only.
previous = bytearray(4000)

def activate_precise(mode):
    wait_idle()
    cmd(0x22, bytes([mode]))
    start = time.ticks_us()
    cmd(0x20)
    while not busy.value():
        if time.ticks_diff(time.ticks_us(), start)>2000000:
            raise RuntimeError("No BUSY assertion")
    asserted = time.ticks_us()
    while busy.value():
        if time.ticks_diff(time.ticks_us(), asserted)>30000000:
            raise RuntimeError("BUSY timeout")
    released = time.ticks_us()
    print("Mode",hex(mode),"assert us",time.ticks_diff(asserted,start),"BUSY us",time.ticks_diff(released,asserted))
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
    print("Region bytes",len(data))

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
    wait_idle()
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
    x=left*8
    return x,top,min(122,(right+1)*8)-x,bottom-top+1

def auto_base():
    full(base=True)
    previous[:]=buf

def auto_refresh():
    start=time.ticks_us()
    region=dirty_region()
    print("Diff us",time.ticks_diff(time.ticks_us(),start))
    if region is None:
        print("No changes; refresh skipped")
        return
    print("Dirty region",region)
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

def read_plane(plane):
    cmd(0x41,bytes([plane]))
    window()
    return read_reg(0x27,4001)[1:]

def ram_exhaustive():
    patterns=(("Zeros",bytes(4000)),("Ones",bytes([255])*4000),("Alternating",bytes([170,85])*2000),("Sequence",bytes(range(256))*15+bytes(range(160))))
    passed=0
    try:
        for plane,command in ((0,0x24),(1,0x26)):
            for name,pattern in patterns:
                window()
                cmd(command,pattern)
                start=time.ticks_ms()
                actual=read_plane(plane)
                errors=sum(1 for i in range(4000) if actual[i]!=pattern[i])
                print(hex(command),name,"Errors",errors,"ms",time.ticks_diff(time.ticks_ms(),start))
                passed+=int(errors==0)
        print("Passed",passed,"/ 8")
    finally:
        for command in (0x24,0x26):
            window()
            cmd(command,buf)
        cmd(0x41,bytes([0]))
        window()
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

def secure_clean_test():
    # Experimental only; not a security boundary or production API.
    # Tested with 180 s between full refreshes, not a confirmed panel requirement.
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
    # Original REPL also cleared land framebuffer if allocated.
    if "land" in globals():
        land.fill(0)
    assert all(b==0 for b in buf)
    assert all(b==0 for b in previous)
    sleep()
    print("SECURE CLEAN TEST PASS; visual inspection required")
