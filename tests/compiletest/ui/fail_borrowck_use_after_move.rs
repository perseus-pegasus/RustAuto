//@ mode: check-fail
//@ targets: tricore-tc18-unknown-none-eabi,rh850-g4mh-unknown-none-eabi
#![no_std]

pub struct Token(pub u32);

pub fn consume(t: Token) -> u32 {
    t.0
}

pub fn bad() -> u32 {
    let tok = Token(1);
    let _a = consume(tok);
    consume(tok) //~ ERROR use of moved value
}
