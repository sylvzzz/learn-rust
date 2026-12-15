use m04_ex03::serve;
use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

fn start() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    thread::spawn(move || serve(listener));
    addr
}

struct Client {
    reader: BufReader<TcpStream>,
    writer: TcpStream,
}

impl Client {
    fn connect(addr: SocketAddr) -> Client {
        let stream = TcpStream::connect(addr).expect("connect");
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .expect("timeout");
        let writer = stream.try_clone().expect("clone");
        let mut c = Client {
            reader: BufReader::new(stream),
            writer,
        };
        assert_eq!(c.recv(), "OK hello proto=1");
        c
    }

    fn login(addr: SocketAddr, name: &str) -> Client {
        let mut c = Client::connect(addr);
        c.send(&format!("CONNECT {name}"));
        assert_eq!(c.recv(), "OK connected");
        c
    }

    fn send(&mut self, line: &str) {
        self.writer
            .write_all(format!("{line}\n").as_bytes())
            .expect("send");
    }

    /// Next line without "\n". Fails the test after 5 s of silence.
    fn recv(&mut self) -> String {
        let mut line = String::new();
        let n = self.reader.read_line(&mut line).expect("recv (timeout?)");
        assert!(n > 0, "server closed the connection");
        line.trim_end_matches(['\r', '\n']).to_string()
    }

    fn is_closed(&mut self) -> bool {
        let mut line = String::new();
        matches!(self.reader.read_line(&mut line), Ok(0))
    }
}

#[test]
fn handshake_and_bad_requests() {
    let addr = start();
    let mut c = Client::connect(addr);
    c.send("LOOK");
    assert!(c.recv().starts_with("ERR BAD_REQUEST"));
    c.send("CONNECT");
    assert!(c.recv().starts_with("ERR BAD_REQUEST"));
    c.send("CONNECT alice");
    assert_eq!(c.recv(), "OK connected");
}

#[test]
fn chat_reaches_others_but_not_sender() {
    let addr = start();
    let mut alice = Client::login(addr, "alice");
    let mut bob = Client::login(addr, "bob");
    assert_eq!(alice.recv(), "EVT GLOBAL PRESENCE ENTER bob");

    bob.send("CHAT hello  there");
    assert_eq!(bob.recv(), "OK");
    assert_eq!(alice.recv(), "EVT GLOBAL CHAT bob hello  there");

    // If bob had received his own EVT, it would come before "OK bye".
    bob.send("QUIT");
    assert_eq!(bob.recv(), "OK bye");
    assert!(bob.is_closed());
    assert_eq!(alice.recv(), "EVT GLOBAL PRESENCE LEAVE bob");
}

#[test]
fn who_and_unknown_commands() {
    let addr = start();
    let mut carol = Client::login(addr, "carol");
    let mut alice = Client::login(addr, "alice");
    assert_eq!(carol.recv(), "EVT GLOBAL PRESENCE ENTER alice");
    alice.send("WHO");
    assert_eq!(alice.recv(), "OK alice carol");
    alice.send("DANCE wildly");
    assert!(alice.recv().starts_with("ERR UNKNOWN_COMMAND"));
}

#[test]
fn names_are_unique() {
    let addr = start();
    let _alice = Client::login(addr, "alice");
    let mut fake = Client::connect(addr);
    fake.send("CONNECT alice");
    assert!(fake.recv().starts_with("ERR NAME_TAKEN"));
    fake.send("CONNECT notalice");
    assert_eq!(fake.recv(), "OK connected");
}

#[test]
fn abrupt_disconnect_is_cleaned_up_first() {
    let addr = start();
    let mut alice = Client::login(addr, "alice");
    let bob = Client::login(addr, "bob");
    assert_eq!(alice.recv(), "EVT GLOBAL PRESENCE ENTER bob");
    drop(bob); // no QUIT: the socket just closes
    assert_eq!(alice.recv(), "EVT GLOBAL PRESENCE LEAVE bob");
    // bob was removed before the LEAVE event was sent
    alice.send("WHO");
    assert_eq!(alice.recv(), "OK alice");
    // and his name is free again
    let _bob2 = Client::login(addr, "bob");
}

#[test]
fn server_survives_a_dead_client() {
    let addr = start();
    let mut alice = Client::login(addr, "alice");
    let mut bob = Client::login(addr, "bob");
    assert_eq!(alice.recv(), "EVT GLOBAL PRESENCE ENTER bob");
    let ghost = Client::login(addr, "ghost");
    assert_eq!(alice.recv(), "EVT GLOBAL PRESENCE ENTER ghost");
    assert_eq!(bob.recv(), "EVT GLOBAL PRESENCE ENTER ghost");
    drop(ghost);
    assert_eq!(alice.recv(), "EVT GLOBAL PRESENCE LEAVE ghost");
    assert_eq!(bob.recv(), "EVT GLOBAL PRESENCE LEAVE ghost");
    alice.send("CHAT still here");
    assert_eq!(alice.recv(), "OK");
    assert_eq!(bob.recv(), "EVT GLOBAL CHAT alice still here");
}
