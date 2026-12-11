use phf::{phf_map, Map};

pub static AF_MAP: Map<&str, &Map<&str, &str>> = phf_map! {
    "I2C1_SCL" => &I2C1_SCL,
    "I2C1_SDA" => &I2C1_SDA,
    "I2C2_SCL" => &I2C2_SCL,
    "I2C2_SDA" => &I2C2_SDA,
    "I2C3_SCL" => &I2C3_SCL,
    "I2C3_SDA" => &I2C3_SDA,
    "SPI1_MISO" => &SPI1_MISO,
    "SPI1_MOSI" => &SPI1_MOSI,
    "SPI1_SCK" => &SPI1_SCK,
    "SPI2_MISO" => &SPI2_MISO,
    "SPI2_MOSI" => &SPI2_MOSI,
    "SPI2_SCK" => &SPI2_SCK,
    "SPI3_MISO" => &SPI3_MISO,
    "SPI3_MOSI" => &SPI3_MOSI,
    "SPI3_SCK" => &SPI3_SCK,
    "USART1_RX" => &USART1_RX,
    "USART1_TX" => &USART1_TX,
    "USART2_RX" => &USART2_RX,
    "USART2_TX" => &USART2_TX,
    "USART6_RX" => &USART6_RX,
    "USART6_TX" => &USART6_TX,
    "USB_OTG_FS_DM" => &USB_OTG_FS_DM,
    "USB_OTG_FS_DP" => &USB_OTG_FS_DP,
    "USB_OTG_FS_ID" => &USB_OTG_FS_ID,
    "USB_OTG_FS_SOF" => &USB_OTG_FS_SOF,

};

static I2C1_SCL: Map<&str, &str> = phf_map! {
    "pb6" => "into_alternate_open_drain::<4>()",
    "pb8" => "into_alternate_open_drain::<4>()",
};

static I2C1_SDA: Map<&str, &str> = phf_map! {
    "pb7" => "into_alternate_open_drain::<4>()",
    "pb9" => "into_alternate_open_drain::<4>()",
};

static I2C2_SCL: Map<&str, &str> = phf_map! {
    "pb10" => "into_alternate_open_drain::<4>()",
};

static I2C2_SDA: Map<&str, &str> = phf_map! {
    "pb3" => "into_alternate_open_drain::<9>()",
};

static I2C3_SCL: Map<&str, &str> = phf_map! {
    "pa8" => "into_alternate_open_drain::<4>()",
};

static I2C3_SDA: Map<&str, &str> = phf_map! {
    "pb4" => "into_alternate_open_drain::<9>()",
};

static SPI1_MISO: Map<&str, &str> = phf_map! {
    "pa6" => "into_alternate::<5>()",
    "pb4" => "into_alternate::<5>()",
};

static SPI1_MOSI: Map<&str, &str> = phf_map! {
    "pa7" => "into_alternate::<5>()",
    "pb5" => "into_alternate::<5>()",
};

static SPI1_SCK: Map<&str, &str> = phf_map! {
    "pa5" => "into_alternate::<5>()",
    "pb3" => "into_alternate::<5>()",
};

static SPI2_MISO: Map<&str, &str> = phf_map! {
    "pb14" => "into_alternate::<5>()",
};

static SPI2_MOSI: Map<&str, &str> = phf_map! {
    "pb15" => "into_alternate::<5>()",
};

static SPI2_SCK: Map<&str, &str> = phf_map! {
    "pb10" => "into_alternate::<5>()",
    "pb13" => "into_alternate::<5>()",
};

static SPI3_MISO: Map<&str, &str> = phf_map! {
    "pb4" => "into_alternate::<6>()",
};

static SPI3_MOSI: Map<&str, &str> = phf_map! {
    "pb5" => "into_alternate::<6>()",
};

static SPI3_SCK: Map<&str, &str> = phf_map! {
    "pb3" => "into_alternate::<6>()",
};

static USART1_RX: Map<&str, &str> = phf_map! {
    "pa10" => "into_alternate::<7>()",
    "pb7" => "into_alternate::<7>()",
};

static USART1_TX: Map<&str, &str> = phf_map! {
    "pa9" => "into_alternate::<7>()",
    "pb6" => "into_alternate::<7>()",
};

static USART2_RX: Map<&str, &str> = phf_map! {
    "pa3" => "into_alternate::<7>()",
};

static USART2_TX: Map<&str, &str> = phf_map! {
    "pa2" => "into_alternate::<7>()",
};

static USART6_RX: Map<&str, &str> = phf_map! {
    "pa12" => "into_alternate::<8>()",
};

static USART6_TX: Map<&str, &str> = phf_map! {
    "pa11" => "into_alternate::<8>()",
};

static USB_OTG_FS_DM: Map<&str, &str> = phf_map! {
    "pa11" => "into_alternate::<10>()",
};

static USB_OTG_FS_DP: Map<&str, &str> = phf_map! {
    "pa12" => "into_alternate::<10>()",
};

static USB_OTG_FS_ID: Map<&str, &str> = phf_map! {
    "pa10" => "into_alternate::<10>()",
};

static USB_OTG_FS_SOF: Map<&str, &str> = phf_map! {
    "pa8" => "into_alternate::<10>()",
};

