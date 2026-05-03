use clap::Args;

#[derive(Args, Debug)]
pub struct AudioArgs {
    #[arg(short, long, default_value = "false")]
    pub mute: bool,
}
