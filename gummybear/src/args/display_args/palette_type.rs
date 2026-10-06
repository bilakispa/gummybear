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
