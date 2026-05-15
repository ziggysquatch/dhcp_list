use std::net::TcpStream;
use ssh2::Session;
use std::io::{self,Write};
use rpassword::read_password;
use std::io::prelude::*;
use std::path::Path;



pub fn get_connected(mut config: Config) -> Result<Session, Box<dyn std::error::Error>> {    
    if config.host.is_empty() {
        let mut h = String::new();

        print!("Please input host: ");
        io::stdout().flush().expect("Failed to flush stdout");

        io::stdin()
            .read_line(&mut h)
            .expect("Failed to read line");
        config.host = h;
    }
    if config.user.is_empty() {
        let mut u = String::new();

        print!("Username: ");
        io::stdout().flush().expect("Failed to flush stdout");

        io::stdin()
            .read_line(&mut u)
            .expect("Failed to read line");
        config.user= u;
    }

    let connection = [&config.host.trim(),":22"].concat();
    println!("{connection}");
    // Connect to the local SSH server
    let tcp = TcpStream::connect(&connection).unwrap();
    let mut sess = Session::new().unwrap();
    
    sess.set_tcp_stream(tcp);
    sess.handshake().unwrap();


    print!("Enter password: ");
    io::stdout().flush().expect("Failed to flush stdout");
    let password = read_password().unwrap();

    sess.userauth_password(&config.user.trim(), &password).unwrap();
    //sess.set_blocking(false);
    //println!("blah");


    // if sess.authenticated() {
    //     println!("Successfully authenticated!");
    // } else {
    //     println!("didn't work");
    // }
    Ok(sess)
}

pub struct Config {
    user: String,
    host: String,
}

impl Config {
    pub fn build(args: &[String]) -> Result<Config, &'static str> {
        //if args.len() < 2 {
        //    return Err("need a host to accessh.");
        //}
        let mut host = String::new();
        let mut user = String::new();

        if args.len() > 1 && args[1].contains("@") {
            if let Some((u, h)) = args[1].split_once('@') {
                user = u.to_string();
                host = h.to_string();
                println!("user = {}", user);
                println!("host = {}", host);
            }
            
        } else if args.len() > 1 && !args[1].contains("@"){
            host = args[1].to_string();
            println!("host = {}", host);
        }
        Ok(Config { user, host })
    }
}

pub fn ssh_read_file(session: Session) -> String {
    let sftp = session.sftp().unwrap();
    let mut file = sftp.open(Path::new("/var/lib/dnsmasq/dnsmasq.leases")).unwrap();

    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    //println!("{}", contents);
    contents
}

pub fn parse_file_to_table(file_contents: &str) -> Vec<Vec<&str>> {
    
    let table: Vec<Vec<&str>> = file_contents
        .lines()
        .map(|line| line.split_whitespace().collect())
        .collect();

    // Access specific data: table[row_index][column_index]
    //println!("{:?}", table);
    table
}