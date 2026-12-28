//! A ligação ao vivo com o ZETTEN Cloud (WebSocket, RFC 6455), passada do Java (`LiveSocket`). Só texto pequeno.

use std::io::{ErrorKind, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, TryRecvError, channel};
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use crate::Secret;
use crate::zetten_cloud::{AGENT, CloudError};

const MAX_TEXT: usize = 64 * 1024;
const MAX_HEAD: usize = 16 * 1024;
const CONNECT: Duration = Duration::from_secs(6);
const HANDSHAKE: Duration = Duration::from_secs(10);
/// De quanto em quanto tempo a leitura para e olha se há algo para mandar.
const TURN: Duration = Duration::from_millis(40);
/// Sem ouvir nada por este tempo (dois "pings"), a ligação morreu.
const SILENCE: Duration = Duration::from_secs(130);
const TEXT: u8 = 1;
const CLOSE: u8 = 8;
const PING: u8 = 9;
const PONG: u8 = 10;

trait Wire: Read + Write + Send {
    /// Quanto uma leitura espera.
    fn patience(&self, wait: Duration) -> std::io::Result<()>;
}

impl Wire for TcpStream {
    fn patience(&self, wait: Duration) -> std::io::Result<()> {
        self.set_read_timeout(Some(wait))
    }
}

impl Wire for native_tls::TlsStream<TcpStream> {
    fn patience(&self, wait: Duration) -> std::io::Result<()> {
        self.get_ref().set_read_timeout(Some(wait))
    }
}

fn lost<E>(_: E) -> CloudError {
    CloudError("network".into())
}

/// Uma ligação aberta, que corre numa thread própria até um dos lados fechar.
#[derive(Debug)]
pub struct LiveSocket {
    /// Largar este lado fecha a ligação.
    out: Sender<String>,
    texts: Receiver<String>,
}

impl LiveSocket {
    /// Liga em `base` + `path`. Espera a rede.
    pub fn open(base: &str, path: &str, pass: &Secret) -> Result<Self, CloudError> {
        let (secure, rest) = match (base.strip_prefix("https://"), base.strip_prefix("http://")) {
            (Some(rest), _) => (true, rest),
            (_, Some(rest)) => (false, rest),
            _ => return Err(lost(())),
        };
        let (host, port) = match rest.split_once(':') {
            Some((host, port)) => (host, port.parse().map_err(lost)?),
            None => (rest, if secure { 443 } else { 80 }),
        };
        let mut last = Err(lost(()));
        for address in (host, port).to_socket_addrs().map_err(lost)? {
            last = TcpStream::connect_timeout(&address, CONNECT).map_err(lost);
            if last.is_ok() {
                break;
            }
        }
        let tcp = last?;
        // No próprio soquete: num clone dele o Windows não vale o tempo da leitura.
        tcp.set_nodelay(true).map_err(lost)?;
        tcp.patience(HANDSHAKE).map_err(lost)?;
        tcp.set_write_timeout(Some(HANDSHAKE)).map_err(lost)?;
        let mut wire: Box<dyn Wire> = if secure {
            let tls = native_tls::TlsConnector::new().map_err(lost)?;
            Box::new(tls.connect(host, tcp).map_err(lost)?)
        } else {
            Box::new(tcp)
        };
        let early = handshake(wire.as_mut(), rest, path, pass)?;
        wire.patience(TURN).map_err(lost)?;
        let (out, orders) = channel();
        let (inbox, texts) = channel();
        std::thread::Builder::new()
            .name("zetten-ao-vivo".into())
            .spawn(move || run(wire.as_mut(), early, &orders, &inbox))
            .map_err(lost)?;
        Ok(Self { out, texts })
    }

    /// Manda um texto; falso se a ligação já caiu.
    pub fn send(&self, text: String) -> bool {
        self.out.send(text).is_ok()
    }

    /// O próximo texto que chegou; o erro diz que a ligação caiu.
    pub fn next(&self) -> Result<Option<String>, CloudError> {
        match self.texts.try_recv() {
            Ok(text) => Ok(Some(text)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(lost(())),
        }
    }
}

/// Pede a ligação e devolve o que já veio depois do cabeçalho.
fn handshake(
    wire: &mut dyn Wire,
    host: &str,
    path: &str,
    pass: &Secret,
) -> Result<Vec<u8>, CloudError> {
    let mut nonce = [0; 16];
    getrandom::fill(&mut nonce).map_err(lost)?;
    let key = STANDARD.encode(nonce);
    let ask = format!(
        "GET {path} HTTP/1.1\r\nHost: {host}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\
         Sec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\nUser-Agent: {AGENT}\r\n\
         Authorization: Bearer {}\r\n\r\n",
        pass.expose()
    );
    wire.write_all(ask.as_bytes()).map_err(lost)?;
    wire.flush().map_err(lost)?;
    let mut seen = Vec::new();
    let end = loop {
        if let Some(end) = seen.windows(4).position(|w| w == b"\r\n\r\n") {
            break end;
        }
        let mut part = [0; 1024];
        let count = wire.read(&mut part).map_err(lost)?;
        if count == 0 || seen.len() + count > MAX_HEAD {
            return Err(lost(()));
        }
        seen.extend_from_slice(&part[..count]);
    };
    let head = std::str::from_utf8(&seen[..end]).map_err(lost)?;
    let mut lines = head.split("\r\n");
    let status = lines.next().and_then(|line| line.split(' ').nth(1));
    if status != Some("101") {
        return Err(CloudError(format!("http_{}", status.unwrap_or("?"))));
    }
    let accepted = lines.filter_map(|line| line.split_once(':')).any(|(k, v)| {
        k.trim().eq_ignore_ascii_case("sec-websocket-accept") && v.trim() == accept(&key)
    });
    if !accepted {
        return Err(lost(()));
    }
    Ok(seen.split_off(end + 4))
}

/// A resposta que prova que o outro lado fala WebSocket.
fn accept(key: &str) -> String {
    let text = format!("{key}258EAFA5-E914-47DA-95CA-C5AB0DC85B11");
    STANDARD.encode(mako_protocol::crypto::sha1(text.as_bytes()))
}

/// Um quadro inteiro, mascarado, como o cliente tem que mandar.
fn frame(op: u8, data: &[u8]) -> Option<Vec<u8>> {
    let mut mask = [0; 4];
    getrandom::fill(&mut mask).ok()?;
    let mut out = vec![0x80 | op];
    match data.len() {
        n @ 0..126 => out.push(0x80 | n as u8),
        n @ 126..65536 => {
            out.push(0x80 | 126);
            out.extend((n as u16).to_be_bytes());
        }
        n => {
            out.push(0x80 | 127);
            out.extend((n as u64).to_be_bytes());
        }
    }
    out.extend(mask);
    out.extend(data.iter().zip(mask.iter().cycle()).map(|(b, m)| b ^ m));
    Some(out)
}

#[derive(Debug, PartialEq)]
struct Frame {
    last: bool,
    op: u8,
    data: Vec<u8>,
}

/// Tira o próximo quadro inteiro de `seen`. O servidor nunca mascara, e aqui só chegam mensagens pequenas.
fn take_frame(seen: &mut Vec<u8>) -> Result<Option<Frame>, CloudError> {
    let &[first, second, ..] = seen.as_slice() else {
        return Ok(None);
    };
    let wide = match second & 0x7f {
        126 => 2,
        127 => 8,
        _ => 0,
    };
    if seen.len() < 2 + wide {
        return Ok(None);
    }
    let length = match wide {
        0 => u64::from(second & 0x7f),
        _ => seen[2..2 + wide]
            .iter()
            .fold(0, |sum, byte| sum << 8 | u64::from(*byte)),
    };
    if second & 0x80 != 0 || length > MAX_TEXT as u64 {
        return Err(lost(()));
    }
    let end = 2 + wide + length as usize;
    if seen.len() < end {
        return Ok(None);
    }
    let data = seen[2 + wide..end].to_vec();
    seen.drain(..end);
    Ok(Some(Frame {
        last: first & 0x80 != 0,
        op: first & 0x0f,
        data,
    }))
}

fn run(wire: &mut dyn Wire, seen: Vec<u8>, orders: &Receiver<String>, inbox: &Sender<String>) {
    // Quando esta função acaba os dois canais fecham, e quem usa fica sabendo.
    let _ = talk(wire, seen, orders, inbox);
    if let Some(bye) = frame(CLOSE, &1000u16.to_be_bytes()) {
        let _ = wire.write_all(&bye).and_then(|()| wire.flush());
    }
}

fn talk(
    wire: &mut dyn Wire,
    mut seen: Vec<u8>,
    orders: &Receiver<String>,
    inbox: &Sender<String>,
) -> Result<(), CloudError> {
    let put = |wire: &mut dyn Wire, op, data: &[u8]| {
        let bytes = frame(op, data).ok_or_else(|| lost(()))?;
        wire.write_all(&bytes).map_err(lost)?;
        wire.flush().map_err(lost)
    };
    let mut heard = Instant::now();
    let mut message = Vec::new();
    let mut is_text = false;
    loop {
        while let Some(next) = take_frame(&mut seen)? {
            match next.op {
                CLOSE => return Ok(()),
                PING => put(wire, PONG, &next.data)?,
                3..=15 => {}
                op => {
                    if op != 0 {
                        is_text = op == TEXT;
                        message.clear();
                    }
                    message.extend(next.data);
                    if message.len() > MAX_TEXT {
                        return Err(lost(()));
                    }
                    if next.last {
                        let whole = std::mem::take(&mut message);
                        if is_text && let Ok(text) = String::from_utf8(whole) {
                            inbox.send(text).map_err(lost)?;
                        }
                    }
                }
            }
        }
        loop {
            match orders.recv_timeout(Duration::ZERO) {
                Ok(text) => put(wire, TEXT, text.as_bytes())?,
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => return Ok(()),
            }
        }
        let mut part = [0; 4096];
        match wire.read(&mut part) {
            Ok(0) => return Ok(()),
            Ok(count) => {
                heard = Instant::now();
                seen.extend_from_slice(&part[..count]);
            }
            Err(error) => match error.kind() {
                ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted => {
                    if heard.elapsed() > SILENCE {
                        return Err(lost(()));
                    }
                }
                _ => return Err(lost(error)),
            },
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn zetten_the_accept_key_is_the_one_of_the_standard() {
        assert_eq!(
            accept("dGhlIHNhbXBsZSBub25jZQ=="),
            "s3pPLMBiTxaQ9kYGzzhZRbK+xOo="
        );
    }

    #[test]
    fn zetten_frames_come_out_whole_even_in_pieces() {
        let mut seen = vec![0x81];
        assert_eq!(take_frame(&mut seen).unwrap(), None);
        seen.extend([3, b'o', b'i']);
        assert_eq!(take_frame(&mut seen).unwrap(), None);
        seen.extend([b'!', 0x8a, 0]);
        let text = take_frame(&mut seen).unwrap().unwrap();
        assert_eq!((text.op, text.data.as_slice()), (TEXT, b"oi!".as_slice()));
        assert_eq!(take_frame(&mut seen).unwrap().unwrap().op, PONG);
        assert!(seen.is_empty());
        assert!(take_frame(&mut vec![0x81, 0x80]).is_err());
        assert!(take_frame(&mut vec![0x81, 127, 1, 0, 0, 0, 0, 0, 0, 0]).is_err());
    }

    /// Um servidor de mentira que responde ao pedido, manda um texto e devolve o que ouviu.
    fn server(answer: bool) -> (String, std::thread::JoinHandle<Vec<u8>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let thread = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut head = Vec::new();
            while !head.ends_with(b"\r\n\r\n") {
                let mut byte = [0];
                stream.read_exact(&mut byte).unwrap();
                head.push(byte[0]);
            }
            let head = String::from_utf8(head).unwrap();
            assert!(head.starts_with("GET /emotes/live HTTP/1.1\r\n"));
            assert!(head.contains("Authorization: Bearer passe\r\n"));
            if !answer {
                stream
                    .write_all(b"HTTP/1.1 401 Unauthorized\r\n\r\n")
                    .unwrap();
                return Vec::new();
            }
            let key = head
                .lines()
                .find_map(|line| line.strip_prefix("Sec-WebSocket-Key: "))
                .unwrap();
            let reply = format!(
                "HTTP/1.1 101 Switching Protocols\r\nSec-WebSocket-Accept: {}\r\n\r\n",
                accept(key)
            );
            stream.write_all(reply.as_bytes()).unwrap();
            stream.write_all(&[0x81, 2, b'o', b'i']).unwrap();
            let mut head = [0; 6];
            stream.read_exact(&mut head).unwrap();
            assert_eq!((head[0], head[1] & 0x80), (0x81, 0x80));
            let mut data = vec![0; usize::from(head[1] & 0x7f)];
            stream.read_exact(&mut data).unwrap();
            for (i, byte) in data.iter_mut().enumerate() {
                *byte ^= head[2 + i % 4];
            }
            data
        });
        (base, thread)
    }

    #[test]
    fn zetten_live_talks_both_ways_and_notices_the_end() {
        let (base, thread) = server(true);
        let live = LiveSocket::open(&base, "/emotes/live", &Secret::new("passe".into())).unwrap();
        assert!(live.send("ping".into()));
        assert_eq!(thread.join().unwrap(), b"ping");
        let start = Instant::now();
        let mut texts = Vec::new();
        while start.elapsed() < Duration::from_secs(5) {
            match live.next() {
                Ok(Some(text)) => texts.push(text),
                Ok(None) => std::thread::sleep(Duration::from_millis(5)),
                Err(_) => break,
            }
        }
        assert_eq!(texts, ["oi"]);
        assert!(live.next().is_err());
    }

    #[test]
    fn zetten_a_refused_pass_says_why() {
        let (base, thread) = server(false);
        let refused = LiveSocket::open(&base, "/emotes/live", &Secret::new("passe".into()));
        assert_eq!(refused.unwrap_err().0, "http_401");
        thread.join().unwrap();
    }
}
