# BaoBAB MPU-6050 MicroPython diagnostic
# Run at the Baochip MicroPython REPL after wiring and electrical preflight.
# No indentation / no compound statements: friendly to serial REPL paste.
# This wakes the sensor but does not change full-scale ranges or enable self-test.

import time
import struct
from machine import I2C

i2c = I2C(0, freq=100000)
addr = 0x68

print("BaoBAB MPU-6050 diagnostic")
who = i2c.readfrom_mem(addr, 0x75, 1)[0]
print("WHO_AM_I:", hex(who), "PASS" if who == 0x68 else "FAIL")
if who != 0x68:
    raise RuntimeError("Unexpected WHO_AM_I; stop diagnostics")

print("PWR_MGMT_1 before:", hex(i2c.readfrom_mem(addr, 0x6B, 1)[0]))
print("PWR_MGMT_2:", hex(i2c.readfrom_mem(addr, 0x6C, 1)[0]))
print("CONFIG:", hex(i2c.readfrom_mem(addr, 0x1A, 1)[0]))
print("SMPLRT_DIV:", hex(i2c.readfrom_mem(addr, 0x19, 1)[0]))
print("GYRO_CONFIG:", hex(i2c.readfrom_mem(addr, 0x1B, 1)[0]))
print("ACCEL_CONFIG:", hex(i2c.readfrom_mem(addr, 0x1C, 1)[0]))
print("USER_CTRL:", hex(i2c.readfrom_mem(addr, 0x6A, 1)[0]))

i2c.writeto_mem(addr, 0x6B, bytes([0x01]))
time.sleep_ms(100)
pwr = i2c.readfrom_mem(addr, 0x6B, 1)[0]
print("PWR_MGMT_1 after wake:", hex(pwr))

raw = i2c.readfrom_mem(addr, 0x3B, 14)
ax, ay, az, tr, gx, gy, gz = struct.unpack(">hhhhhhh", raw)
print("RAW ACCEL:", ax, ay, az)
print("RAW TEMP:", tr)
print("RAW GYRO:", gx, gy, gz)
print("TEMP C:", tr / 340.0 + 36.53)

gyro_cfg = i2c.readfrom_mem(addr, 0x1B, 1)[0]
accel_cfg = i2c.readfrom_mem(addr, 0x1C, 1)[0]
print("ACCEL_CONFIG readback:", hex(accel_cfg))
print("GYRO_CONFIG readback:", hex(gyro_cfg))
print("ACCEL g (valid only when AFS_SEL=0):", ax / 16384.0, ay / 16384.0, az / 16384.0)
print("GYRO dps (valid only when FS_SEL=0):", gx / 131.0, gy / 131.0, gz / 131.0)

samples = [i2c.readfrom_mem(addr, 0x3B, 14) for _ in range(10)]
print("SAMPLE BURSTS:", len(samples))
print("FIRST:", [hex(v) for v in samples[0]])
print("LAST:", [hex(v) for v in samples[-1]])
print("DIAGNOSTIC COMPLETE")
