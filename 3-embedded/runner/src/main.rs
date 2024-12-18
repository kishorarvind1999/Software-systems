use postcard::{from_bytes, to_slice, to_stdvec};
use serde::{Deserialize, Serialize};
use std::env::args;
use std::io::{stdin, stdout, Read, Write};
use std::thread;
use std::time::Duration;
use tudelft_arm_qemu_runner::Runner;

const BUFFER_SIZE: usize = 128;

fn calculate_checksum(data: &[u8]) -> u8 {
    data.iter().fold(0, |acc, &byte| acc.wrapping_add(byte))
}

#[derive(Serialize, Deserialize, Debug, Clone)]
enum Message {
    UpdateLocation { dx: u8, dy: u8 },
    RecordStep,
    ChangePage,
    QuerySteps,
    ResetState,
    Help,
}

fn serialize_message(message: &Message) -> Vec<u8> {
    let mut serialized = to_stdvec(message).unwrap(); // Serialize message to a Vec<u8>
    println!("serialized: {:?}", serialized);
    let checksum = calculate_checksum(&serialized); // Calculate checksum for serialized data

    serialized.push(checksum); // Append checksum
    serialized.push(b'\n'); // Append newline character
    println!("Added checksum: {}", checksum);
    serialized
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
        thread::sleep(Duration::from_millis(100));

        if let Some(message) = check_user_input() {
            println!("\nmessage: {:?}", message);

            let serialized = serialize_message(&message);
            //println!("serialized: {:?}", serialized);

            let serialized = serialized.as_slice();

            runner.write(serialized).unwrap();

           
            match message {
                Message::QuerySteps => check_receiver(&mut runner),
                _ => {}
            }
        }
    }
}

fn check_user_input() -> Option<Message> {
    println!("\n\n===============================================\nWelcome to GPS Step Counter Pro Max Plus Ultra");
    println!("Please enter your command as a number: \n 1 - Update Location \n 2 - Record Step \n 3 - Change View \n 4 - Query Step \n 5 - Reset State \n 6 - Help");
    print!("Input: ");
    let mut input = String::new();
    stdout().flush().unwrap();
    stdin().read_line(&mut input).unwrap();
    match input.trim() {
        "1" => update_location(),
        "2" => Some(Message::RecordStep),
        "3" => Some(Message::ChangePage),
        "4" => Some(Message::QuerySteps),
        "5" => Some(Message::ResetState),
        "6" => display_help_message(),
        _ => {
            println!("Invalid message");
            None
        }
    }
}

//KNOWN BUG: Input coordinates of 10 breaks the deserialization as it is interpreted as newline
fn update_location() -> Option<Message> {
    print!("Please enter the x coordinate: ");
    let mut x = String::new();
    stdout().flush().unwrap();
    stdin().read_line(&mut x).unwrap();
    print!("Please enter the y coordinate: ");
    let mut y = String::new();
    stdout().flush().unwrap();
    stdin().read_line(&mut y).unwrap();
    let x = x.trim().parse().expect("Not a valid number");
    let y = y.trim().parse().expect("Not a valid number");
    if x > 128 || y > 64 {
        println!("Values out of range\n0<=x<=128, 0<=y<=64");
        return None;
    }
    Some(Message::UpdateLocation { dx: x, dy: y })
}

fn display_help_message() -> Option<Message> {
    println!("This is a step counter designed using an emulated LM3S6965 \n 1 - Update Location: Change the location of user on the map screen (0<=x<=128, 0<=y<=64)");
    println!(" 2 - Record Step: Increment the number of steps by 1");
    println!(" 3 - Change View: Toggle between map and step counter");
    println!(" 4 - Query Step: Return the current step count");
    println!(" 5 - Reset State: Reset values and return to initial screen");
    println!(" 6 - Help: will display this message");
    None
}

fn check_receiver(runner: &mut Runner) {
    println!("Waiting for response from board");
    let mut buffer = [0u8; 2048];
    let num_received = runner.stream.read(&mut buffer).unwrap();
    let received = &buffer[0..num_received];
    // if let Some(message) = deserialize_message(received) {
    //     println!("Received message: {:?}", message);
    // } else {
    //     eprintln!("Received corrupted or invalid message");
    // }
    println!("Current step count: {}", String::from_utf8_lossy(received));
    stdout().flush().unwrap();
}
