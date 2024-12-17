use std::env::args;
use std::io::{stdin, stdout, Read, Write};
use serde::{Deserialize, Serialize};
use postcard::{from_bytes, to_slice};
use tudelft_arm_qemu_runner::Runner;

const BUFFER_SIZE: usize = 128;


fn calculate_checksum(data: &[u8]) -> u8 {
    data.iter().fold(0, |acc, &byte| acc.wrapping_add(byte))
}

#[derive(Serialize, Deserialize, Debug, Clone)]
enum Message {
    UpdateLocation { dx: u8, dy: u8 },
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

    loop {

        let message: Message = check_user_input().unwrap();
        println!("message: {:?}", message);

        let serialized = serialize_message(&message);
        println!("serialized: {:?}", serialized);

        runner.write(&serialized).unwrap();
        runner.write(&[b'\n']).unwrap();

        // let num_received = runner.stream.read(&mut buffer)?;
        // let received = &buffer[0..num_received];
        // if let Some(message) = deserialize_message(received) {
        //     println!("Received message: {:?}", message);
        // } else {
        //     eprintln!("Received corrupted or invalid message");
        // }
        // stdout().flush()?;
    }
}


fn check_user_input() -> Option<Message>{
    println!("Welcome to GPS Step Counter Pro Max Plus Ultra");
    println!("Please enter your command as a number: \n 1 - Update Location \n 2 - Record Step \n 3 - Query Step \n 4 - Change view \n 5 - Reset State \n 6 - Help");
    let mut input = String::new();
    stdout().flush().unwrap();
    stdin().read_line(&mut input).unwrap();
    match input.trim() {
        "1" => update_location(),
        _ => todo!()
    }
}

fn update_location() -> Option<Message>{
    println!("Please enter the x coordinate: ");
    let mut x = String::new();
    stdout().flush().unwrap();
    stdin().read_line(&mut x).unwrap();
    println!("Please enter the y coordinate: ");
    let mut y = String::new();
    stdout().flush().unwrap();
    stdin().read_line(&mut y).unwrap();
    Some(Message::UpdateLocation {dx: x.trim().parse().expect("Not a number"), dy: y.trim().parse().expect("Not a number") })
}
