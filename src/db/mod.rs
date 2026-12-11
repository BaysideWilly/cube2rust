use crate::*;
use regex::Regex;

pub fn get_alternate_function(
    mcu_family: MCUFamily,
    gpio: &GpioPin,
    peripheral_function: &str,
) -> String {
    match mcu_family {
        MCUFamily::STM32F0 => {
            let af = af_f0::AF_MAP
                .get(peripheral_function)
                .unwrap_or_else(|| todo!("Alternate functions for {}", peripheral_function))
                .get(gpio.register.as_str())
                .unwrap_or_else(|| {
                    todo!(
                        "Alternate function for {}:{}",
                        gpio.register,
                        peripheral_function
                    )
                });
            f!("into_alternate_af{af}")
        }
        MCUFamily::STM32F4 => {
            let conv = af_f4::AF_MAP
                .get(peripheral_function)
                .unwrap_or_else(|| todo!("Alternate functions for {}", peripheral_function))
                .get(gpio.register.as_str())
                .unwrap_or_else(|| {
                    todo!(
                        "Alternate function for {}:{}",
                        gpio.register,
                        peripheral_function
                    )
                });
            conv.to_string()
        }
        _ => todo!("other AF_MAPs"),
    }
}

pub struct MemSize {
    pub flash: usize,
    pub ram: usize,
}

pub fn get_mem_size(config: &Config) -> &MemSize {
    let map = match config.mcu_family {
        MCUFamily::STM32F0 => &mem_f0::MEMORY_SIZES,
        MCUFamily::STM32F4 => &mem_f4::MEMORY_SIZES,
        _ => todo!("other MEMORY_SIZES"),
    };

    map.get(config.mcu_name.as_str())
        .unwrap_or_else(|| todo!("Unknown MCU {}", config.mcu_name))
}

pub fn get_feature(config: &Config) -> anyhow::Result<&'static str> {
    let mcu_name = config.mcu_name.to_ascii_lowercase();

    let features = match config.mcu_family {
        MCUFamily::STM32F0 => features::F0_FEATURES,
        MCUFamily::STM32F4 => features::F4_FEATURES,
        _ => todo!("More features"),
    };

    for feature in features {
        let regex = Regex::new(&("^".to_string() + &feature.replace("x", r"\w"))).unwrap();

        if regex.is_match(&mcu_name) {
            return Ok(feature);
        }
    }

    bail!("no feature for {}", mcu_name)
}

mod af_f0;
mod af_f4;
mod features;
mod mem_f0;
mod mem_f4;

