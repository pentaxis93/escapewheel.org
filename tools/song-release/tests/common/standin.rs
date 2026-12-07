use std::collections::{BTreeMap, VecDeque};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub headers: BTreeMap<String, String>,
    pub body: Vec<u8>,
}

pub enum Answer {
    Response {
        status: u16,
        headers: Vec<(String, String)>,
        body: Vec<u8>,
    },
    Close,
}

impl Answer {
    pub fn json(status: u16, body: &str) -> Self {
        Self::Response {
            status,
            headers: vec![("Content-Type".into(), "application/json".into())],
            body: body.as_bytes().to_vec(),
        }
    }
}

type Reply = Box<dyn FnOnce(&Request) -> Answer + Send>;
struct Step {
    method: String,
    path: String,
    reply: Reply,
}

#[derive(Default)]
struct State {
    steps: VecDeque<Step>,
    requests: Vec<Request>,
    stopped: bool,
}

/// A scripted HTTP peer. Each answer closes its connection, so retries and
/// unexpected requests are visible without a connection pool hiding them.
pub struct Standin {
    address: SocketAddr,
    state: Arc<Mutex<State>>,
    thread: Option<JoinHandle<()>>,
}

impl Standin {
    pub fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let state = Arc::new(Mutex::new(State::default()));
        let shared = Arc::clone(&state);
        let thread = thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                if shared.lock().unwrap().stopped {
                    break;
                }
                stream
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                stream
                    .set_write_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let request = read_request(&mut stream);
                let step = {
                    let mut state = shared.lock().unwrap();
                    state.requests.push(request.clone());
                    state.steps.pop_front()
                };
                let step = step.expect("an unscripted request");
                assert_eq!(request.method, step.method);
                assert_eq!(request.path, step.path);
                // Release the state lock before the closure inspects disk or
                // the recorded requests in the middle of the client's call.
                if let Answer::Response {
                    status,
                    headers,
                    body,
                } = (step.reply)(&request)
                {
                    write!(
                        stream,
                        "HTTP/1.1 {status} Scripted\r\nConnection: close\r\nContent-Length: {}\r\n",
                        body.len()
                    )
                    .unwrap();
                    for (name, value) in headers {
                        write!(stream, "{name}: {value}\r\n").unwrap();
                    }
                    stream.write_all(b"\r\n").unwrap();
                    stream.write_all(&body).unwrap();
                }
            }
        });
        Self {
            address,
            state,
            thread: Some(thread),
        }
    }

    pub fn address(&self) -> String {
        format!("http://{}", self.address)
    }

    pub fn answer(&self, method: &str, path: &str, answer: Answer) {
        self.on(method, path, move |_| answer);
    }

    pub fn on(
        &self,
        method: &str,
        path: &str,
        reply: impl FnOnce(&Request) -> Answer + Send + 'static,
    ) {
        self.state.lock().unwrap().steps.push_back(Step {
            method: method.into(),
            path: path.into(),
            reply: Box::new(reply),
        });
    }

    pub fn requests(&self) -> Vec<Request> {
        self.state.lock().unwrap().requests.clone()
    }

    pub fn finish(mut self) {
        self.stop();
        assert!(
            self.state.lock().unwrap().steps.is_empty(),
            "unused scripted answers"
        );
    }

    fn stop(&mut self) {
        self.state.lock().unwrap().stopped = true;
        let _ = TcpStream::connect(self.address);
        if let Some(thread) = self.thread.take() {
            let result = thread.join();
            if !thread::panicking() {
                result.unwrap();
            }
        }
    }
}

impl Drop for Standin {
    fn drop(&mut self) {
        self.stop();
    }
}

fn read_request(stream: &mut TcpStream) -> Request {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    let mut words = line.split_whitespace();
    let method = words.next().unwrap().to_string();
    let path = words.next().unwrap().to_string();
    let mut headers = BTreeMap::new();
    loop {
        line.clear();
        assert_ne!(reader.read_line(&mut line).unwrap(), 0, "truncated headers");
        if line == "\r\n" {
            break;
        }
        let (name, value) = line.trim_end().split_once(':').unwrap();
        headers.insert(name.to_ascii_lowercase(), value.trim().to_string());
    }
    assert!(
        !headers.contains_key("transfer-encoding"),
        "send a known content length"
    );
    let length = headers
        .get("content-length")
        .map_or(0, |v| v.parse::<usize>().unwrap());
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    Request {
        method,
        path,
        headers,
        body,
    }
}
