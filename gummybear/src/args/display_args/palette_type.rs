use clap::ValueEnum;
use serde::{Deserialize, Serialize};

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[clap(rename_all = "kebab-case")]
#[serde(rename_all = "kebab-case")]
pub enum PaletteType {
    DmgSameboy,
    DmgBgb,
    MgbSameboy,
    MgbBgb,
    MglSameboy,
    MglBgb,
    Grayscale,
}
