/// A bitmask is a way to use bits within an integer (like u8, u32, u64, etc.) to store multiple
/// boolean (on/off) flags compactly.
/// Each bit represents a separate flag, and you use bitwise operations (&, |, ^, !, <<, >>) to manipulate or check them.

/// left shift:
/// 1 << 0; 1 => 0001, move 0001 0 bit left => nothing change, still 0001
/// 1 << 1; 1 => 0001, move 0001 1 bit left => 0010
/// 1 << 2; 1 => 0001, move 0001 2 bits left => 0100
/// 1 << 8; 1 => 0001, move 0001 8 bits left => 0b0001_0000_0000
/// right shift:
/// 2 >> 1; 2 => 0010, move 0010 1 bit right => 0001
/// 8 >> 3; 8 => 1000, move 1000 3 bits right => 0001
/// 3 >> 8; 3 => 0011, move 0011 8 bits right => shifting more bits than the number has just pushes all bits out of range — they’re gone, so 0000
/// 3 >> 2; 3 => 0011, move 0011 2 bits right => 0000
/// 3 >> 1; 3 => 0011, move 0011 1 bits right => 0001

/// Fast Multiplication or Division by Powers of Two
/// x << n ≈ x * 2ⁿ
/// x >> n ≈ x / 2ⁿ (integer division, rounds down)
/// let a = 5 << 1; // 5 * 2^^1 = 10
/// let b = 20 >> 2; // 20 / 2^^2 = 5

// Define Switches
// const READ: u8 = 0b0001; // 1
// const WRITE: u8 = 0b0010; // 2
// const EXECUTE: u8 = 0b0100; // 4
const READ: u8 = 1 << 0; // 1 => 0001, move 0001 0 bit right => nothing change, still 0001
const WRITE: u8 = 1 << 1; // 1 => 0001, move 0001 1 bit right => 0010
const EXECUTE: u8 = 1 << 2; // 1 => 0001, move 0001 2 bits right => 0100

fn bit_shift_verifier() {
    assert_eq!(2 >> 1, 8 >> 3);
    assert_eq!(2 >> 1, 1 << 0);
    assert_eq!(2 >> 1, 1 << 0);
    assert_eq!(3 >> 8, 0b0000);
    assert_eq!(3 >> 2, 0b0000);
    assert_eq!(3 >> 1, 0b0001);
    assert_eq!(1 << 8, 0b0001_0000_0000);
}

// Fast Multiplication or Division by Powers of Two
fn power_of_two_verifier() {
    assert_eq!(2 << 2, 8); // 2 * 2^^2 = 8
    assert_eq!(3 << 3, 24); // 3 * 2^^3 = 3 * 8 = 24
    assert_eq!(20 >> 2, 5); // 20 / 2^^2 = 5
    assert_eq!(21 >> 2, 5); // 21 / 2^^2 = 5.25 round down to 5
    assert_eq!(23 >> 2, 5); // 23 / 2^^2 = 5.75 round down to 5
    assert_eq!(25 >> 2, 6); // 25 / 2^^2 = 6.25 round down to 6
}

fn switch() {
    // initial status: all off
    let mut permisson = 0b0000;
    assert_eq!(permisson, 0b000);
    println!("Initial Permission is {:03b}", permisson);

    // check the status of each switch
    let can_read = permisson & READ != 0;
    let can_write = permisson & WRITE != 0;
    let can_execute = permisson & EXECUTE != 0;
    assert_eq!(can_read, false);
    assert_eq!(can_write, false);
    assert_eq!(can_execute, false);
    println!("READ: {}", can_read);
    println!("WRITE: {}", can_write);
    println!("EXECUTE: {}", can_execute);
    println!("...");

    // switch on WRITE: idempotent OP: retry does not affect the final result => safe retry
    permisson |= WRITE;
    permisson |= WRITE; //
    assert_eq!(permisson, 0b010);
    println!("switch on WRITE: {:03b}", permisson);

    // switch on EXECUTE
    permisson |= EXECUTE;
    assert_eq!(permisson, 0b110);
    println!("switch on EXECUTE: {:03b}", permisson);

    let can_read = permisson & READ != 0;
    let can_write = permisson & WRITE != 0;
    let can_execute = permisson & EXECUTE != 0;
    assert_eq!(can_read, false);
    assert_eq!(can_write, true);
    assert_eq!(can_execute, true);
    println!("READ: {}", can_read);
    println!("WRITE: {}", can_write);
    println!("EXECUTE: {}", can_execute);
    println!("...");

    // unset WRITE: idempotent OP: retry does not affect the final result => safe retry
    permisson &= !WRITE;
    assert_eq!(permisson, 0b100);
    permisson &= !WRITE; //
    assert_eq!(permisson, 0b100);
    println!("switch off WRITE: {:03b}", permisson);
    let can_read = permisson & READ != 0;
    let can_write = permisson & WRITE != 0;
    let can_execute = permisson & EXECUTE != 0;
    assert_eq!(can_read, false);
    assert_eq!(can_write, false);
    assert_eq!(can_execute, true);
    println!("READ: {}", can_read);
    println!("WRITE: {}", can_write);
    println!("EXECUTE: {}", can_execute);
    println!("...");

    // flip all bits
    println!("flip all bits");
    assert_eq!(permisson, 0b100);
    println!("before flip all: {:03b}", permisson);
    permisson = !permisson;
    assert_eq!(permisson, 0b11111011); // flip EVERY BITS in u8
    println!("after flip all in 0b3 format: {:03b}", permisson); // print all 8 bits because of u8 even thought the format is 0b3
    println!("after flip all in 0b8 format: {:08b}", permisson);
    println!("after flip all in 0b16 format: {:016b}", permisson); // because the type is defined as u8, so only flip 8 bits
    let can_read = permisson & READ != 0;
    let can_write = permisson & WRITE != 0;
    let can_execute = permisson & EXECUTE != 0;
    assert_eq!(can_read, true);
    assert_eq!(can_write, true);
    assert_eq!(can_execute, false);
    println!("READ: {}", can_read);
    println!("WRITE: {}", can_write);
    println!("EXECUTE: {}", can_execute);
    println!("...");

    // flip all bits back
    println!("flip all bits back");
    permisson = !permisson;
    assert_eq!(permisson, 0b0100);
    println!("permission now is: {:03b}", permisson);
    let can_read = permisson & READ != 0;
    let can_write = permisson & WRITE != 0;
    let can_execute = permisson & EXECUTE != 0;
    assert_eq!(can_read, false);
    assert_eq!(can_write, false);
    assert_eq!(can_execute, true);
    println!("READ: {}", can_read);
    println!("WRITE: {}", can_write);
    println!("EXECUTE: {}", can_execute);
    println!("...");

    // flip one bit
    println!("flip READ only");
    permisson ^= READ;
    assert_eq!(permisson, 0b0101);
    permisson ^= READ; // flip is NOT idempotent OP!!!!
    assert_eq!(permisson, 0b0100);
    permisson ^= READ;
    assert_eq!(permisson, 0b0101);
    let can_read = permisson & READ != 0;
    assert_eq!(can_read, true);
    println!("READ: {}", can_read);
}

#[test]
fn test_bitmask() {
    switch();
    bit_shift_verifier();
    power_of_two_verifier()
}
