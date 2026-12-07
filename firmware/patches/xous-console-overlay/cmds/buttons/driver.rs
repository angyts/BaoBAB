use bao1x_api::{
    IoGpio, IoSetup, IoxDir, IoxDriveStrength, IoxEnable, IoxFunction, IoxHal, IoxPort, IoxValue,
};

const ROWS: [(IoxPort, u8); 2] = [(IoxPort::PB, 5), (IoxPort::PB, 1)];
const COLS: [(IoxPort, u8); 5] = [
    (IoxPort::PC, 12),
    (IoxPort::PC, 9),
    (IoxPort::PC, 7),
    (IoxPort::PC, 1),
    (IoxPort::PB, 14),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum Button {
    Right = 1,
    Down = 2,
    Up = 4,
    Select = 8,
    Left = 16,
    UpperLeft = 32,
    UpperRight = 64,
    LowerLeft = 128,
    LowerRight = 256,
}

pub const BUTTONS: [Button; 9] = [
    Button::Right,
    Button::Down,
    Button::Up,
    Button::Select,
    Button::Left,
    Button::UpperLeft,
    Button::UpperRight,
    Button::LowerLeft,
    Button::LowerRight,
];

pub struct ButtonMatrix {
    io: IoxHal,
}

impl ButtonMatrix {
    fn input(io: &IoxHal, port: IoxPort, pin: u8, pullup: bool) {
        io.set_gpio_pin_dir(port, pin, IoxDir::Input);
        io.setup_pin(
            port,
            pin,
            Some(IoxDir::Input),
            Some(IoxFunction::Gpio),
            Some(IoxEnable::Enable),
            Some(if pullup { IoxEnable::Enable } else { IoxEnable::Disable }),
            Some(IoxEnable::Disable),
            Some(IoxDriveStrength::Drive2mA),
        );
    }

    pub fn new() -> Self {
        let io = IoxHal::new();
        for (port, pin) in ROWS {
            Self::input(&io, port, pin, false);
            io.set_gpio_pin_value(port, pin, IoxValue::Low);
        }
        for (port, pin) in COLS {
            Self::input(&io, port, pin, true);
        }
        Self { io }
    }

    pub fn scan_raw(&self, timer: &ticktimer::Ticktimer) -> u16 {
        let mut state = 0u16;
        for (row_index, (port, pin)) in ROWS.iter().copied().enumerate() {
            for (row_port, row_pin) in ROWS {
                self.io.set_gpio_pin_dir(row_port, row_pin, IoxDir::Input);
            }
            self.io.set_gpio_pin_value(port, pin, IoxValue::Low);
            self.io.set_gpio_pin_dir(port, pin, IoxDir::Output);
            let _ = timer.sleep_ms(1);

            let pb = self.io.get_gpio_bank_value(IoxPort::PB);
            let pc = self.io.get_gpio_bank_value(IoxPort::PC);
            for (column_index, (column_port, column_pin)) in COLS.iter().copied().enumerate() {
                let bank = match column_port {
                    IoxPort::PB => pb,
                    _ => pc,
                };
                if bank & (1u32 << column_pin) == 0 {
                    state |= 1u16 << (row_index * 5 + column_index);
                }
            }
            self.io.set_gpio_pin_dir(port, pin, IoxDir::Input);
        }
        state
    }

    pub fn ambiguous(raw: u16) -> bool {
        let row1 = raw & 0x1f;
        let row2 = (raw >> 5) & 0x1f;
        row2 & 0x10 != 0 || (row1 & row2).count_ones() >= 2
    }

    pub fn release(&self) {
        for (port, pin) in ROWS {
            Self::input(&self.io, port, pin, false);
        }
        for (port, pin) in COLS {
            Self::input(&self.io, port, pin, false);
        }
    }
}

impl Drop for ButtonMatrix {
    fn drop(&mut self) {
        self.release();
    }
}

pub struct Debouncer {
    stable: u16,
    candidate: u16,
    since_ms: u64,
}

impl Debouncer {
    pub fn new() -> Self {
        Self { stable: 0, candidate: 0, since_ms: 0 }
    }

    pub fn update(&mut self, raw: u16, now_ms: u64) -> Option<u16> {
        if raw != self.candidate {
            self.candidate = raw;
            self.since_ms = now_ms;
        }
        if self.candidate != self.stable && now_ms.saturating_sub(self.since_ms) >= 20 {
            self.stable = self.candidate;
            Some(self.stable)
        } else {
            None
        }
    }
}
