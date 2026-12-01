use core::ptr;
use rust_hdl::prelude::*;

use crate::SettingItem;

// Define a module with a parameter
#[derive(LogicBlock, Clone, Debug, Default)]
pub struct ParamModule {
    pub param_value: Signal<Out, Bits<32>>,
    //pub param_value: u32, // Rust field that will be turned into a Verilog parameter
}

impl Logic for ParamModule {
    fn update(&mut self) {
    }
}

pub fn on_submit_success(settings: &[SettingItem]) -> Result<(), String> {
    let high = settings
        .first()
        .ok_or("submit requires at least two settings")?
        .value
        .parse::<u16>()
        .map_err(|error| format!("first submitted setting is not a u16: {}", error))?;
    let low = settings
        .get(1)
        .ok_or("submit requires at least two settings")?
        .value
        .parse::<u16>()
        .map_err(|error| format!("second submitted setting is not a u16: {}", error))?;
    let param_value = u16_to_u32(high, low);
    let mut module = ParamModule::default();
    module.param_value.next = (param_value as u64).into();
    module.update();
    let verilog_code = generate_verilog(&module);
    println!("{}", verilog_code);
    Ok(())
}

/// Combines two u16 values into a u32.
/// `high` becomes the upper 16 bits, `low` becomes the lower 16 bits.
fn u16_to_u32(high: u16, low: u16) -> u32 {
    ((high as u32) << 16) | (low as u32)
}

/// Splits a u32 into two u16 values.
/// Returns (high, low).
fn u32_to_u16(value: u32) -> (u16, u16) {
    let high = (value >> 16) as u16;
    let low = (value & 0xFFFF) as u16;
    (high, low)
}


/// Writes an unsigned 32-bit value to a memory-mapped CPU register.
///
/// # Safety
/// This function is unsafe because writing to arbitrary memory addresses
/// can cause undefined behavior if the address is invalid or not aligned.
///
/// `addr` - The memory address of the register.
/// `value` - The unsigned integer value to write.
unsafe fn write_register(addr: u32, value: u32) {
    // Cast the address to a mutable pointer to a volatile u32
    let reg_ptr = addr as *mut u32;

    // Use `write_volatile` to ensure the compiler does not optimize away the write
    ptr::write_volatile(reg_ptr, value);
}


#[cfg(test)]
mod tests {
    use super::*; // Imports everything from the outer module so you can test it


    #[test]
    fn test_u16_to_u32() {
        let result = u16_to_u32(0x1234, 0x5678);
        assert_eq!(result, 0x12345678);
    }

    #[test]
    fn test_u32_to_u16() {
        let (high, low) = u32_to_u16(0x12345678);
        assert_eq!(high, 0x1234);
        assert_eq!(low, 0x5678);
    }

    #[test]
    fn test_write_register() {
        // mock address
        const CPU_REGISTER_ADDR: u32 = 0x0000_0000_u32;

        // The value we want to write
        let value_to_write: u32 = u16_to_u32(0x1234, 0x5678);;

        // SAFETY: Ensure the address is valid for your hardware
        unsafe {
            write_register(CPU_REGISTER_ADDR, value_to_write);
        }
    }

}