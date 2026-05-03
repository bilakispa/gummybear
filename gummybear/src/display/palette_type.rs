use super::screen_palette::ScreenPalette;

use clap::ValueEnum;

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
#[clap(rename_all = "kebab-case")]
pub enum PaletteType {
    DmgSameboy,
    DmgBgb,
    MgbSameboy,
    MgbBgb,
    MglSameboy,
    MglBgb,
    Grayscale,
}

impl From<PaletteType> for ScreenPalette {
    fn from(palette_type: PaletteType) -> Self {
        match palette_type {
            PaletteType::DmgSameboy => {
                ScreenPalette::new(0xD2E6A6, 0xC6DE8C, 0x84A563, 0x396139, 0x081810)
            }
            PaletteType::DmgBgb => {
                ScreenPalette::new(0xCFDAAC, 0xC2CE93, 0x818D66, 0x3A4C3A, 0x07100E)
            }
            PaletteType::MgbSameboy => {
                ScreenPalette::new(0x948A04, 0x759833, 0x588F51, 0x3B7560, 0x2E615A)
            }
            PaletteType::MgbBgb => {
                ScreenPalette::new(0xC2CFA8, 0xADBF92, 0x96A67C, 0x727E64, 0x5A635C)
            }
            PaletteType::MglSameboy => {
                ScreenPalette::new(0x91EAD0, 0x7FE2C3, 0x56B495, 0x357862, 0x0A1C15)
            }
            PaletteType::MglBgb => {
                ScreenPalette::new(0x00B581, 0x00B581, 0x009A71, 0x00694A, 0x004F3B)
            }
            PaletteType::Grayscale => {
                ScreenPalette::new(0xFFFFFF, 0xFFFFFF, 0xC0C0C0, 0x606060, 0x000000)
            }
        }
    }
}
