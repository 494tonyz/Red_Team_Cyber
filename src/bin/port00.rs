
use std::io::{self, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::time::Duration;

fn check_port(ip: &str, port: u16) {
    let address = format!("{}:{}", ip, port);

    let socket = match address.to_socket_addrs() {
        Ok(mut addresses) => match addresses.next() {
            Some(addr) => addr,
            None => {
                println!("[ERROR] Invalid address: {}", address);
                return;
            }
        },
        Err(error) => {
            println!("[ERROR] {}", error);
            return;
        }
    };

    let timeout = Duration::from_millis(800);

    match TcpStream::connect_timeout(
        &socket,
        timeout,
    ) {
        Ok(_) => {
            println!("[OPEN]     {}", socket);
        }
        Err(error) => {
            if error.kind() == io::ErrorKind::TimedOut {
                println!("[TIMEOUT]  {}", socket);
            } else {
                println!("[CLOSED]   {}", socket);
            }
        }
    }
}

fn main() {
    println!("=================================");
    println!("       RUST TCP PORT SCANNER");
    println!("=================================");

    let mut ip = String::new();

    print!("Target IP (contoh 127.0.0.1): ");
    io::stdout().flush().unwrap();

    io::stdin()
        .read_line(&mut ip)
        .unwrap();

    let ip = ip.trim();

    let mut start = String::new();

    print!("Start port: ");
    io::stdout().flush().unwrap();

    io::stdin()
        .read_line(&mut start)
        .unwrap();

    let start: u16 = match start.trim().parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Port tidak valid!");
            return;
        }
    };

    let mut end = String::new();

    print!("End port: ");
    io::stdout().flush().unwrap();

    io::stdin()
        .read_line(&mut end)
        .unwrap();

    let end: u16 = match end.trim().parse() {
        Ok(value) if value >= start => value,
        _ => {
            println!("Rentang port tidak valid!");
            return;
        }
    };

    println!("\nScanning {} ...\n", ip);

    for port in start..=end {
        check_port(ip, port);
    }

    println!("\nScan selesai.");
    println!("Tekan ENTER untuk keluar.");

    let mut exit = String::new();
    io::stdin().read_line(&mut exit).unwrap();
}
