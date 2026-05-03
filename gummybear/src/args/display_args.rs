use clap::Args;

#[derive(Args, Debug)]
pub struct DisplayArgs {
    #[arg(short, long, default_value = "4", value_name = "SCALE")]
    pub scale: u32,
}
