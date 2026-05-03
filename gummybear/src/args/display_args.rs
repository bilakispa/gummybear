use clap::Args;

use crate::display::PaletteType;

#[derive(Args, Debug)]
pub struct DisplayArgs {
    #[arg(short, long, default_value = "4", value_name = "SCALE")]
    pub scale: u32,

    #[arg(short, long, default_value = "dmg-sameboy", value_name = "PALETTE")]
    pub palette: PaletteType,
}
