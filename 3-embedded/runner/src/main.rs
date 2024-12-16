use std::env::args;
use std::io;
use std::io::{stdin, stdout, Read, Write};
use std::time::Duration;
//use serde::__private::de::Content::String;
use heapless::Vec;
use postcard::to_stdvec;
use serde::de::Unexpected::Option;
use serde::{Deserialize, Serialize};
use serde_json;
use std::string::String;

use tudelft_arm_qemu_runner::Runner;

const BUFFER_SIZE: usize = 1024;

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
    let mut buf = [0u8; 1024];

    let message = Message::UpdateLocation { dx: 0.0, dy: 5.3 };

    //let serialized = serde_json::to_string(&message).unwrap();
    //let s_bytes = serialized.as_bytes();

    let serialized: std::vec::Vec<u8> = to_stdvec(&message).unwrap();
    println!("Serialized message: {:?}", serialized.as_slice());

    // let duration = Duration::from_secs(5);
    // runner.stream.set_read_timeout(Some(duration))?;
    //println!("{:?}", runner.stream.read_timeout());

    // receive up to 4 bytes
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

        //runner.write(input).expect("write failed");
        runner.write(serialized.as_slice()).expect("write failed");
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
