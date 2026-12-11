# Audio bring-up: MicroPython independent experiments — 2026-12-12 SGT

Status: both amplifiers silent; root cause unknown. Builder reports both installed, separate speakers, SD pins soldered to VIN. Preserve wiring. No production audio qualification.

## Hardware
PAM8302A purple breakout: PB13 physical 16 through measured 4.5k series resistor, 220 ohm shunt at A+, A- common ground, planned 3V3 VIN. Divider nominal unloaded swing 154 mV, current 0.7 mA. Exact breakout coupling, joints and supply under load unverified. Speaker candidates DC resistance 7.6, 8.0, unknown, 8.8 ohms; second selected. MAX98357A: PC8 DIN, PC10 LRCLK, PC11 BCLK, SD_MODE tied VIN. Never ground either differential speaker output or join amplifier outputs. PB1 is button row, not audio. PB13 formerly UART2 RX; Xous ownership audit pending.

## Environment
Builder flashed ~/Downloads/firmware.uf2 using local xous-core/bao1x-boot/uf2send.py, then entered MicroPython. Image identity/address/hash not verified. CPU machine.freq() = 350000000. Native and Viper test functions returned 123. machine exports PWM, Pin, SPI, SoftSPI, mem32, disable_irq/enable_irq; no I2S or ADC. math import failed. PWM(Pin(Pin.cpu.PB13)) raised ValueError: PWM(PB13) is not wired up. This is a port limitation, not proof of silicon routing. Preserve matching Xous recovery images; verify addresses and hashes before restoring; no boot0/boot1/fuse changes.

## Experiments and results
- PB13 interpreted GPIO square waves 100,220,440,880,1500,2000 Hz: silent. Slow 200 ms high/low pulses x10: no clicks. Continuous nominal 880 Hz while adjusting potentiometer: silent. Native/direct-register variants and bounded interrupt-suppressed I2S were proposed and builder reported nothing; individual execution logs not supplied for those variants.
- Native PC11 GPIO toggle benchmark 100000 cycles: 506014 us, 197622 Hz software average.
- Viper direct Port C register toggle 100000 cycles: 27367 us, 3654035 Hz software average. No electrical waveform measurement.
- 16-bit stereo slot precomputed waveform, 18 frames, +/-1024 square PCM, 576 bit cells; delay loops 10/20/40/80/120/160 yielded BCLK 504175/290524/157812/82314/55677/42065 Hz, LRCLK 15755/9078/4931/2572/1739/1314 Hz. Silent.
- 32-bit slots, 36 frames, +/-4096 PCM left aligned, 2304 bit cells; delay 2/3/4/5/6/7/8 yielded BCLK 1218496/1044504/895315/797647/707604/645173/592865 Hz; LRCLK 19039/16320/13989/12463/11056/10080/9263 Hz. No audible success reported. These are throughput estimates, not proof of supported discrete rates, duty cycle, setup/hold or uninterrupted clocks. Earlier 16-bit generator used previous frame LSB at both channel boundaries; for the chosen even samples this happens to be zero, but do not reuse as general serializer. Correct I2S requires WS transition one bit before next MSB and previous channel LSB at boundary.

## Register evidence
Local xous-core generated bao1x.rs: IOX base 0x5012f000; register offsets are words. PA/PB/PC enum 0/1/2. PB OUT 0x5012f134, PC OUT 0x5012f138; PB IN 0x5012f17c, PC IN 0x5012f180. PC mask 0x0d00, PB13 mask 0x2000. Direct writes used snapshot of unrelated bits; require exclusive bank access, never use raw MMIO in ordinary Xous apps.
Independent GPIO input register readback: each PB13/PC8/PC10/PC11 commanded 0,1,0 and sampled matching values: 12/12 PASS. Does not establish remote terminal continuity or analogue voltage.
Electrical audit after Pin.OUT LOW: all GPIO AF0, OE=1, pullup=0, slow slew=0, drive=2mA; Schmitt PB13=1, PC8/10/11=0; PIOSEL=0. No obvious configuration issue. Do not increase drive against possible short.
Word offsets: AF bank*2+pin//8 (2 bits per pin within group); OUT 76+bank, OE 82+bank, PU 88+bank, IN 94+bank, PIOSEL 128, Schmitt 140+bank, slew 146+bank, drive 152+bank (2 bits per pin). Drive codes 0/1/2/3 = 2/4/8/12mA.

## ADC investigation (read source only)
libs/bao1x-hal/src/udma/adc.rs and generated bao1x.rs: UDMA ADC base 0x50114000, 10-bit, driver bandgap conversion 1.208V/1023, ADC clock 0.2–1.6MHz, external PA04–PA07 and internal temperature. Requires clock gating setup and valid DMA-accessible IFRAM buffer. No machine.ADC. External pads not on standard expansion header; alternative accessibility unverified. Do not access ATSAMA5D27 ADC address 0xfc030000 or guess DMA memory. No ADC experiment executed. Future BaoMeter research only; reference voltage is not an absolute maximum input rating.

## Reproduction snippets (experimental, not qualified)
MicroPython paste mode Ctrl+E then Ctrl+D. Only run with powered compatible amplifiers, exclusive pins, safe gain and verified coupling.
```python
from machine import Pin, mem32
import micropython, time
p = Pin(Pin.cpu.PB13, Pin.OUT, value=0)
try:
    for f in (100,220,440,880,1500,2000):
        for i in range(f):
            p.value(1)
            time.sleep_us(500000//f)
            p.value(0)
            time.sleep_us(500000//f)
        time.sleep_ms(300)
finally:
    p.value(0)
    p.init(Pin.IN)
```
```python
from machine import Pin, mem32
import time
for name,pin,addr,bit in (
    ("PWM",Pin.cpu.PB13,0x5012F17C,13),
    ("DIN",Pin.cpu.PC8,0x5012F180,8),
    ("LRCLK",Pin.cpu.PC10,0x5012F180,10),
    ("BCLK",Pin.cpu.PC11,0x5012F180,11)):
    p=Pin(pin,Pin.OUT,value=0)
    try:
        for level in (0,1,0):
            p.value(level)
            time.sleep_ms(10)
            actual=(mem32[addr]>>bit)&1
            print(name,level,actual,actual==level)
    finally:
        p.value(0)
        p.init(Pin.IN)
```
```python
from machine import Pin, mem32
from array import array
import micropython,time
pins=[Pin(x,Pin.OUT,value=0) for x in (Pin.cpu.PC8,Pin.cpu.PC10,Pin.cpu.PC11)]
ADDR=0x5012F138
base=mem32[ADDR]&0xF2FF
wave=array("I")
for sample in [4096]*18+[-4096]*18:
    sample=(sample&0xffff)<<16
    for channel in range(2):
        for bit in range(32):
            data=0 if bit==0 else (sample>>(32-bit))&1
            wave.append(base|(channel<<10)|(data<<8))
@micropython.viper
def transmit(buf,n:int,delay:int,repeats:int):
    gpio=ptr32(0x5012F138)
    data=ptr32(buf)
    for r in range(repeats):
        for i in range(n):
            state=data[i]
            gpio[0]=state
            for j in range(delay):
                pass
            gpio[0]=state|0x0800
            for j in range(delay):
                pass
try:
    for d in (2,3,4,5,6,7,8):
        t=time.ticks_us()
        transmit(wave,len(wave),d,200)
        us=time.ticks_diff(time.ticks_us(),t)
        hz=len(wave)*200*1000000//us
        print(d,hz,hz//64)
        mem32[ADDR]=base
        time.sleep_ms(300)
finally:
    mem32[ADDR]=base
```

## Handoff
No audible output; no evidence either chip is defective. ESD, supply, ground, coupling, wiring and I2S timing remain hypotheses. Independent known-good analogue source and verified supply on PAM8302A are highest-value next checks; isolate GPIO source before connecting external audio. Check VIN/SD and divider at actual terminals if willing to measure. Do not parallel 3V3 and 5V or drive unpowered inputs. No more speculative driver rewrites before electrical baseline. Restore working wallet firmware only after checking matching loader/kernel/apps and UF2 ranges. No firmware changes in this documentation checkpoint.
