//@ mode: check-pass
//@ targets: tricore-tc18-unknown-none-eabi,rh850-g4mh-unknown-none-eabi
#![no_std]

mod sealed {
    pub trait Sealed {}
}

pub trait SafetyChannel: sealed::Sealed {
    type Reading: Copy;
    fn read(&self) -> Self::Reading;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SensorFrame {
    pub id: u16,
    pub flags: u16,
    pub value: i32,
}

impl sealed::Sealed for SensorFrame {}

impl SafetyChannel for SensorFrame {
    type Reading = i32;
    fn read(&self) -> Self::Reading {
        self.value
    }
}
