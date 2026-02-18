mod input;
mod instr;
use std::time::{Duration, Instant};

use input::Input;

use crate::cpu::instr::Instr;

pub struct Cpu {
    memory: [u8; 0x1000],
    stack: [u16; 0x10],

    pc: u16, // Program Counter
    sp: u8,  // Stack pointer

    // Registers
    v: [u8; 0x10], // General purpose
    i: u16,        // I
    dt: u8,        // Delay timer register
    st: u8,        // Sound timer register

    // Instants
    last_instr_run: Instant, // When the last instruction was run
    last_timer_run: Instant, // When the last timer tick happened
}

impl Cpu {
    pub fn new() -> Self {
        Self {
            memory: [0; 0x1000],
            stack: [0; 0x10],
            pc: 0x200,
            sp: 0,
            v: [0; 0x10],
            i: 0,
            dt: 0,
            st: 0,
            last_instr_run: Instant::now(),
            last_timer_run: Instant::now(),
        }
    }

    pub fn tick(&mut self, input: Input) {
        // 60 Hz timers
        if self.last_timer_run.elapsed() > Duration::from_micros(16667) {
            if self.dt > 0 {
                self.dt -= 1;
            }
            if self.st > 0 {
                // TODO: sound buzzer
                self.st -= 1;
            }
        }

        // 600 Hz instructions
        if self.last_instr_run.elapsed() > Duration::from_micros(1667) {
            let instr = Instr::from_bytes([self.memory[self.pc as usize], self.memory[(self.pc + 1) as usize]]);
            match instr.op() {
                0x0 => {
                    match instr.nnn() {
                        0x0E0 => {
                            // TODO:
                            // 00E0 - CLS
                        }
                        0x0EE => {
                            // 00EE - RET
                            self.pc = self.stack[self.sp as usize];
                            self.sp -= 1;
                        }
                        _ => {
                            // 0nnn - SYS addr
                            unimplemented!()
                        }
                    }
                }
                0x1 => {
                    // 1nnn - JP addr
                    self.pc = instr.nnn();
                }
                0x2 => {
                    // 2nnn - CALL addr
                    self.sp += 1;
                    self.stack[self.sp as usize] = self.pc;
                    self.pc = instr.nnn();
                }
                0x3 => {
                    // 3xkk - SE Vx, byte
                    if self.v[instr.x()] == instr.kk() {
                        self.pc += 2;
                    }
                }
                0x4 => {
                    // 4xkk - SNE Vx, byte
                    if self.v[instr.x()] != instr.kk() {
                        self.pc += 2;
                    }
                }
                0x5 => {
                    // 5xy0 - SE Vx, Vy
                    if self.v[instr.x()] == self.v[instr.y()] {
                        self.pc += 2;
                    }
                }
                0x6 => {
                    // 6xkk - LD Vx, byte
                    self.v[instr.x()] = instr.kk();
                }
                0x7 => {
                    // 7xkk - ADD Vx, byte
                    self.v[instr.x()] += instr.kk();
                }
                0x8 => match instr.n() {
                    0x0 => {
                        // 8xy0 - LD Vx, Vy
                        self.v[instr.x()] = self.v[instr.y()];
                    }
                    0x1 => {
                        // 8xy1 - OR Vx, Vy
                        self.v[instr.x()] |= self.v[instr.y()];
                    }
                    0x2 => {
                        // 8xy2 - Vx, Vy
                        self.v[instr.x()] &= self.v[instr.y()];
                    }
                    0x3 => {
                        // 8xy3 - XOR Vx, Vy
                        self.v[instr.x()] ^= self.v[instr.y()];
                    }
                    0x4 => {
                        // 8xy4 - ADD Vx, Vy
                        self.v[instr.x()] += self.v[instr.y()];
                    }
                    0x5 => {
                        // 8xy5 - SUB Vx, Vy
                        self.v[instr.x()] -= self.v[instr.y()];
                    }
                    0x6 => {
                        // 8xy6 - SHR Vx {, Vy}
                    }
                    _ => unimplemented!(),
                },
                _ => unimplemented!(),
            }
        }
    }
}
