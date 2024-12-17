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



#[derive(Serialize, Deserialize)]
struct MessageWithChecksum {
    message: Message,
    checksum: u8,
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


fn calculate_checksum(data: &[u8]) -> u8 {
    data.iter().fold(0, |acc, &x| acc.wrapping_add(x))
}

fn main() -> color_eyre::Result<()> {
    tracing_subscriber::fmt::init();
    color_eyre::install()?;

    let binary = args().nth(1).expect("Binary path missing");
    let mut runner = Runner::new(&binary, false)?;
    let mut buf = [0u8; BUFFER_SIZE];

    loop {
        let mut input = String::new();
        print!("Enter command (UpdateLocation, RecordStep, etc.): ");
        stdout().flush()?;
        stdin().read_line(&mut input)?;

        let message = match input.trim() {
            "UpdateLocation" => Message::UpdateLocation { dx: 1.0, dy: 2.0 },
            "RecordStep" => Message::RecordStep,
            "ChangePage" => Message::ChangePage { page: 1 },
            "QuerySteps" => Message::QuerySteps,
            "ResetState" => Message::ResetState,
            "Help" => Message::Help,
            _ => {
                println!("Invalid command, try again.");
                continue;
            }
        };


        let serialized_message = to_stdvec(&message).expect("Serialization failed");
        let checksum = calculate_checksum(&serialized_message);
        let wrapped = MessageWithChecksum {
            message,
            checksum,
        };


        let final_serialized = to_stdvec(&wrapped).expect("Serialization of wrapped message failed");
        println!("Sending message with checksum: {:?}", final_serialized);


        runner.write(&final_serialized).expect("Write failed");
        runner.write(&[b'\n']).expect("Write failed");


        let num_received = runner.read(&mut buf)?;
        let response = &buf[..num_received];

        if let Ok(wrapped_response) = postcard::from_bytes::<MessageWithChecksum>(response) {
            if calculate_checksum(&response[..response.len() - 1]) == wrapped_response.checksum {
                println!("Valid response received: {:?}", wrapped_response.message);
            } else {
                println!("Checksum mismatch in response, ignoring...");
            }
        } else {
            println!("Failed to deserialize response, ignoring...");
        }
    }
}


