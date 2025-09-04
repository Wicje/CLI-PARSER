use clap::Parser;

//Simple program that echos my message
#[derive(Parser, Debug)]
#[command(name = "Echo Cli")]
#[command(about = "A cli that echos ", long_about = None)]

struct Args {
    //the message to echo
    message: Vec<String>,

    //shout inUppercase
    #[arg(short, long)]
    shout: bool,

    //No of times to repeact
    #[arg(short, long, default_value_t = 1)]
    repeat: u8,
}

fn main() {
    let args = Args::Parse();

    let mut output = args.message.join(" ");
    if args.shout {
        output = output.to_uppercase();
    }

    for _ in 0..args.repeat {
        println!("{}", output);
    }
}
