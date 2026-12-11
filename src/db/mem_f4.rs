use crate::db::MemSize;
use phf::{phf_map, Map};

pub static MEMORY_SIZES: Map<&str, MemSize> = phf_map! {
    "STM32F401CCUx" => MemSize { flash: 256, ram: 64 },
};
