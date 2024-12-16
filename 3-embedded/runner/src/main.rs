use std::env::args;
use std::io;
use std::io::{stdin, stdout, Read, Write};
use std::time::Duration;
//use serde::__private::de::Content::String;
use serde::de::Unexpected::Option;
use serde::{Deserialize, Serialize};
use serde_json;
use std::string::String;

use tudelft_arm_qemu_runner::Runner;

struct State {
    dx: f32,
    dy: f32,
    steps: u32,
}

fn main() -> color_eyre::Result<()> {
    tracing_subscriber::fmt::init();
    color_eyre::install()?;

    let binary = args().nth(1).unwrap();
    let mut runner: Runner = Runner::new(&binary, false)?;

    let message = Message::ChangePage { page: 0 };

    // Serialize the message into a fixed-size buffer
    let serialized = serde_json::to_string(&message).unwrap();
    println!("{:?}", serialized);
    let s_bytes = serialized.as_bytes();

    // let duration = Duration::from_secs(5);
    // runner.stream.set_read_timeout(Some(duration))?;
    //println!("{:?}", runner.stream.read_timeout());

    // receive up to 4 bytes
    let mut buf = [0u8; 4];
    let mut i = 0;
    loop {
        // let num_received = runner.stream.read(&mut buf)?;
        // // get the portion we actually received
        // let received = &buf[0..num_received];
        // // print it (without newline)
        // print!("{}", String::from_utf8_lossy(received));
        // // flush to show what's printed without having to print a newline
        // stdout().lock().flush()?;


        let mut input = String::new();
        stdout().flush()?;
        stdin().read_line(&mut input)?;
        let input = input.as_bytes();

        println!("Sending {:?} to board", input);

        runner.write(input).expect("write failed");
        runner.write(s_bytes).expect("write failed");
        runner.write(&[10]).expect("write failed");
    }
}


#[derive(Serialize, Deserialize)]
enum Message {
    UpdateLocation { dx: f32, dy: f32 },
    RecordStep,
    ChangePage { page: u8 },
    QuerySteps,
    ResetState,
    Help,
}
