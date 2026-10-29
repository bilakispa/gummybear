mod palette_type;

use clap::Args;

use crate::app::constants::{MAX_SCALE, MIN_SCALE};
pub use palette_type::PaletteType;

#[derive(Args, Debug)]
pub struct DisplayArgs {
    #[arg(short, long, default_value = "4", value_name = "SCALE")]
    #[arg(value_parser = clap::value_parser!(u32).range(MIN_SCALE as i64..=MAX_SCALE as i64))]
    pub scale: u32,

    #[arg(short, long, default_value = "dmg-sameboy", value_name = "PALETTE")]
    pub palette: PaletteType,
}
