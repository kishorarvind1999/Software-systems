use std::env::args;
use std::io::{stdout, Read, Write};
use serde::{Deserialize, Serialize};
use postcard::{from_bytes, to_slice};
use tudelft_arm_qemu_runner::Runner;

const BUFFER_SIZE: usize = 128;


fn calculate_checksum(data: &[u8]) -> u8 {
    data.iter().fold(0, |acc, &byte| acc.wrapping_add(byte))
}

#[derive(Serialize, Deserialize, Debug, Clone)]
enum Message {
    UpdateLocation { dx: f32, dy: f32 },
    RecordStep,
    ChangePage { page: u8 },
    QuerySteps,
    ResetState,
    Help,
}


fn serialize_message(message: &Message) -> [u8; BUFFER_SIZE] {
    let mut buffer = [0u8; BUFFER_SIZE];
    let serialized = to_slice(message, &mut buffer).unwrap(); 
    let checksum = calculate_checksum(serialized);

    let mut result = [0u8; BUFFER_SIZE];
    let len = serialized.len();
    result[..len].copy_from_slice(serialized);
    result[len] = checksum;
    result[len + 1] = b'\n'; 
    result
}


fn deserialize_message(data: &[u8]) -> Option<Message> {
    if data.len() < 3 || data.last() != Some(&b'\n') {
        return None; 
    }

    let trimmed_data = &data[..data.len() - 1]; 
    let (message_data, checksum_slice) = trimmed_data.split_at(trimmed_data.len() - 1);
    let checksum = checksum_slice[0];

    if calculate_checksum(message_data) == checksum {
        from_bytes(message_data).ok()
    } else {
        None 
    }
}

fn main() -> color_eyre::Result<()> {
    tracing_subscriber::fmt::init();
    color_eyre::install()?;

    let binary = args().nth(1).unwrap();
    let mut runner: Runner = Runner::new(&binary, false)?;

    let mut buffer = [0u8; BUFFER_SIZE];

    let message = Message::UpdateLocation { dx: 1.2, dy: 3.4 };
    let serialized = serialize_message(&message);

    println!("Sending serialized message: {:?}", &serialized);
    runner.stream.write_all(&serialized)?;

    loop {
        let num_received = runner.stream.read(&mut buffer)?;
        let received = &buffer[0..num_received];

        if let Some(message) = deserialize_message(received) {
            println!("Received message: {:?}", message);
        } else {
            eprintln!("Received corrupted or invalid message");
        }

        stdout().flush().unwrap();
    }
}
