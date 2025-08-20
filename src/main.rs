use std::fs;
// Building a single Threaded Web Server 
use std::net::{TcpListener, TcpStream};
use std::io::{BufReader, prelude::*};


fn main(){
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();

    for stream in  listener.incoming(){
        match stream {
            Ok(stream) => {
                let stream = stream;
                handle_connection(stream);
                // println!("Connection Established : {:?}", stream);
            }
            Err(e) => {
                println!("Something is wrong with stream {}", e)
            }
        }
    }
}

fn handle_connection(mut stream : TcpStream){
    let buf_reader = BufReader::new(&stream);
    let _http_request : Vec<_> = buf_reader
    .lines()
    .map(|result| result.unwrap())
    .take_while(|line| !line.is_empty())
    .collect();

    // println!("Request : {http_request:#?}")
    // let response = "HTTP/1.1 200 OK\r\n\r\n";
    let status_line = "HTTP/1.1 200 OK";
    let content = fs::read_to_string("hello.html").unwrap();
    let length = content.len();
    
    let response = format!("{status_line} \r\nContent-Length: {length}\r\n\r\n{content}");
    stream.write(response.as_bytes()).unwrap();

}