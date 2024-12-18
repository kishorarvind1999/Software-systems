use crate::drawing::brightness::Brightness;
use crate::drawing::font::{Character, LETTERS, NUMBERS};
use cortex_m_semihosting::hprintln;
use tudelft_lm3s6965_pac::{GPIO_PORTC, SSI0};

pub struct Screen<'p> {
    ssi: &'p mut SSI0,
    gpio: &'p mut GPIO_PORTC,
    fb: [[u8; (Screen::WIDTH / 2) as usize]; Screen::HEIGHT as usize],
    pub steps: u32,
    pub x: u8,
    pub y: u8,
    pub page: bool,
    pub old_x: u8,
    pub old_y: u8,
}

impl<'p> Screen<'p> {
    pub const WIDTH: u8 = 128;
    pub const HEIGHT: u8 = 80;

    pub fn new(ssi: &'p mut SSI0, gpio: &'p mut GPIO_PORTC) -> Self {
        // 1. Ensure that the SSE bit in the SSICR1 register is disabled before making any configuration changes.
        ssi.cr1.write(|w| w.ssi_cr1_sse().clear_bit());

        // 2. Select whether the SSI is a master or slave:
        //     a. For master operations, set the SSICR1 register to 0x0000.0000.
        //     b. For slave mode (output enabled), set the SSICR1 register to 0x0000.0004.
        //     c. For slave mode (output disabled), set the SSICR1 register to 0x0000.000C.
        ssi.cr1.write(|w| w.ssi_cr1_ms().clear_bit());

        // 3. Configure the clock prescale divisor by writing the SSICPSR register.
        // SAFETY: according to the docs, 2 is a valid value for this register
        ssi.cpsr.write(|w| unsafe { w.ssi_cpsr_cpsdvsr().bits(2) });

        // 4. Write the SSICR0 register with the following configuration:
        //     ■ Serial clock rate (SCR)
        //     ■ Desired clock phase/polarity, if using Freescale SPI mode (SPH and SPO)
        //     ■ The protocol mode: Freescale SPI, TI SSF, MICROWIRE (FRF)
        //     ■ The data size (DSS)
        // SAFETY: according to the docs, 9 is a valid value for this register
        ssi.cr0.write(|w| unsafe { w.ssi_cr0_scr().bits(9) });

        // 5. Enable the SSI by setting the SSE bit in the SSICR1 register.
        ssi.cr1.write(|w| w.ssi_cr1_sse().set_bit());

        // 6. set the bitmask
        ssi.cr0.write(|w| w.ssi_cr0_dss().ssi_cr0_dss_16());

        // SAFETY: according to the docs, these are both valid values for these two registers
        gpio.den.write(|w| unsafe { w.bits(1) });
        gpio.dir.write(|w| unsafe { w.bits(0xff) });

        Self {
            ssi,
            gpio,
            fb: [[0; (Self::WIDTH / 2) as usize]; Self::HEIGHT as usize],
            steps: 0,
            x: 0,
            y: 0,
            page: false,
            old_x: 0,
            old_y: 0,
        }
    }

    fn write_ssi(&mut self, data: u16) {
        self.ssi.dr.write(|w| unsafe { w.ssi_dr_data().bits(data) });
        let _ = self.ssi.dr.read();
        while self.ssi.sr.read().ssi_sr_bsy().bit_is_set() {}
    }

    fn change_mode(&mut self, mode: Mode) {
        // SAFETY: these two values registers can have any 7 bit value.
        // the exact values correspond with the ones qemu expects here
        // which we checked by reading qemu's source code.
        match mode {
            Mode::Cmd => self.gpio.data.write(|w| unsafe { w.bits(0x00) }),
            Mode::Data => self.gpio.data.write(|w| unsafe { w.bits(0xa0) }),
        }
    }

    /// Assumes we are in command mode and min/max are in bounds
    fn set_col(&mut self, min_curr: u8, max: u8) {
        self.write_ssi(0x15);
        self.write_ssi(min_curr as u16);
        self.write_ssi(max as u16);
    }

    /// Assumes we are in command mode and min/max are in bounds
    fn set_row(&mut self, min_curr: u8, max: u8) {
        self.write_ssi(0x75);
        self.write_ssi(min_curr as u16);
        self.write_ssi(max as u16);
    }

    pub fn draw_pixel(&mut self, x: u8, y: u8, brightness: Brightness) {
        assert!(x < 128, "x larger than width");
        assert!(y < 64, "y larger than height");

        self.change_mode(Mode::Cmd);
        self.set_col(x / 2, Self::WIDTH - 1);
        self.set_row(y, Self::HEIGHT - 1);

        self.change_mode(Mode::Data);

        let current = &mut self.fb[y as usize][x as usize / 2];
        if x % 2 == 1 {
            *current &= 0xf0;
            *current |= Into::<u8>::into(brightness);
        } else {
            *current &= 0x0f;
            *current |= Into::<u8>::into(brightness) << 4;
        }

        let value = *current;
        self.write_ssi(value as u16);
    }

    pub fn clear(&mut self, brightness: Brightness) {
        self.change_mode(Mode::Cmd);
        self.set_row(0, Self::HEIGHT - 1);
        self.set_col(0, Self::WIDTH - 1);

        self.change_mode(Mode::Data);

        let brightness: u8 = brightness.into();
        let pix = brightness | (brightness << 4);

        for x in 0..(Self::WIDTH / 2) as usize {
            for y in 0..Self::HEIGHT as usize {
                self.write_ssi(pix as u16);
                self.fb[y][x] = pix;
            }
        }
    }

    pub fn draw_character(&mut self, x: u8, y: u8, character: Character) {
        for i in 0..16 {
            for j in 0..8 {
                if character[i][j] == true {
                    self.draw_pixel(j as u8 + x, i as u8 + y, Brightness::BLACK);
                } else {
                    self.draw_pixel(j as u8 + x, i as u8 + y, Brightness::WHITE);
                }
            }
        }
    }

    pub fn draw_character_shaded(&mut self, x: u8, y: u8, character: Character) {
        for i in 0..16 {
            for j in 0..8 {
                if character[i][j] == true {
                    self.draw_pixel(j as u8 + x, i as u8 + y, Brightness::BLACK);
                } else {
                    self.draw_pixel(j as u8 + x, i as u8 + y, Brightness::new(12));
                }
            }
        }
    }

    pub fn increment_steps(&mut self) {
        self.steps += 1;
        self.x += 1;
        if self.page {
            self.draw_steps();
        } else {
            self.draw_map();
        }
    }

    pub fn draw_steps(&mut self) {
        assert!(self.steps < 100000, "Max steps exceeded");
        self.clear(Brightness::WHITE);
        self.page = true;

        //draw 'STEPS' in a fixed position
        self.draw_character(40, 10, LETTERS[1]);
        self.draw_character(50, 10, LETTERS[2]);
        self.draw_character(60, 10, LETTERS[3]);
        self.draw_character(70, 10, LETTERS[4]);
        self.draw_character(80, 10, LETTERS[1]);

        let mut count = self.steps;
        let mut digits = [0; 5];
        let mut digit_count = 0;

        if count == 0 {
            self.draw_character(60, 30, NUMBERS[0]);
        } else {
            while count > 0 {
                digits[digit_count] = count % 10;
                count /= 10;
                digit_count += 1;
            }
            let mut x_pos = 40;
            match digit_count {
                1 => x_pos = 60,
                2 => x_pos = 55,
                3 => x_pos = 50,
                4 => x_pos = 45,
                _ => x_pos = 40,
            }
            for i in &mut (0..digit_count).rev() {
                self.draw_character(x_pos, 30, NUMBERS[digits[i] as usize]);
                x_pos += 10;
            }
        }
    }

    pub fn change_pos(&mut self, x: u8, y: u8) {
        self.x = x;
        self.y = y;
        let dx = self.x.abs_diff(self.old_x) as u32;
        let dy = self.y.abs_diff(self.old_y) as u32;
        self.steps = self.steps + dx + dy;
        if !self.page {
            self.draw_map();
            self.draw_route();
        }
    }

    // pub fn draw_route(&mut self) {
    //     if self.old_x < self.x {
    //         for i in self.old_x..self.x {
    //             self.draw_pixel(i, self.old_y, Brightness::new(10));
    //         }
    //     }
    //     else {
    //         for i in self.x..self.old_x {
    //             self.draw_pixel(i, self.old_y, Brightness::new(10));
    //         }
    //     }
    //
    //     if self.old_y < self.y {
    //         for j in self.old_y..self.y-1 {
    //             self.draw_pixel(self.x, j, Brightness::new(10));
    //         }
    //     }
    //     else {
    //         for j in self.y..self.old_y-1 {
    //             self.draw_pixel(self.x, j, Brightness::new(10));
    //         }
    //     }
    //
    //     self.old_x = self.x;
    //     self.old_y = self.y;
    // }

    pub fn draw_route(&mut self) {
        let mut current_x = self.old_x;
        let mut current_y = self.old_y;

        while current_x != self.x || current_y != self.y {
            // Move in the x direction if needed
            if current_x != self.x {
                if current_x < self.x {
                    current_x += 1;
                } else {
                    current_x -= 1;
                }
                self.draw_pixel(current_x, current_y, Brightness::new(10));
            }

            // Move in the y direction if needed
            if current_y != self.y {
                if current_y < self.y {
                    current_y += 1;
                } else {
                    current_y -= 1;
                }
                self.draw_pixel(current_x, current_y, Brightness::new(10));
            }
        }

        // Update old positions
        self.old_x = self.x;
        self.old_y = self.y;
    }

    pub fn draw_map(&mut self) {
        self.page = false;
        //self.clear(Brightness::WHITE);
        //shading the area
        for x in 97..128 {
            for y in 0..20 {
                self.draw_pixel(x, y, Brightness::new(12));
            }
        }
        //drawing map letters
        self.draw_character_shaded(99, 2, LETTERS[5]);
        self.draw_character_shaded(109, 2, LETTERS[0]);
        self.draw_character_shaded(119, 2, LETTERS[4]);
        //drawing border
        for x in 97..128 {
            self.draw_pixel(x, 20, Brightness::BLACK);
        }
        for y in 0..20 {
            self.draw_pixel(97, y, Brightness::BLACK);
        }
        //
        self.draw_pixel(self.x, self.y, Brightness::BLACK);
    }

    pub fn change_page(&mut self) {
        if self.page {
            self.clear(Brightness::WHITE);
            self.draw_map();
            self.page = false;
        } else {
            self.draw_steps();
            self.page = true;
        }
    }

    pub fn reset(&mut self) {
        self.steps = 0;
        self.x = 0;
        self.y = 0;
        self.page = false;
        self.old_x = 0;
        self.old_y = 0;
        self.clear(Brightness::WHITE);
        self.draw_map();
    }
}

enum Mode {
    Cmd,
    Data,
}
