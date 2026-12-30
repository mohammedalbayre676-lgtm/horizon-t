//! Network transport layer supporting both in-memory channels and non-blocking TCP streams.

use crate::packet::{NetError, NetPacket};
use std::io::{ErrorKind, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpStream};
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};

/// Non-blocking, channel-based transport endpoint for deterministic in-memory multiplayer testing.
#[derive(Debug)]
pub struct InMemoryEndpoint {
    sender: Sender<NetPacket>,
    receiver: Receiver<NetPacket>,
    connected: bool,
}

impl InMemoryEndpoint {
    /// Creates a linked pair of bidirectional in-memory endpoints.
    pub fn pair() -> (Self, Self) {
        let (tx1, rx1) = channel();
        let (tx2, rx2) = channel();
        (
            Self {
                sender: tx1,
                receiver: rx2,
                connected: true,
            },
            Self {
                sender: tx2,
                receiver: rx1,
                connected: true,
            },
        )
    }

    /// Sends a packet to the peer endpoint.
    pub fn send(&mut self, packet: &NetPacket) -> Result<(), NetError> {
        if !self.connected {
            return Err(NetError::ConnectionClosed);
        }
        self.sender.send(packet.clone()).map_err(|_| {
            self.connected = false;
            NetError::ConnectionClosed
        })
    }

    /// Drains all currently queued incoming packets from the channel.
    pub fn poll_incoming(&mut self) -> Result<Vec<NetPacket>, NetError> {
        let mut packets = Vec::new();
        while self.connected {
            match self.receiver.try_recv() {
                Ok(packet) => packets.push(packet),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.connected = false;
                    break;
                }
            }
        }
        Ok(packets)
    }

    /// Returns true if the channel connection is open.
    #[inline]
    pub fn is_connected(&self) -> bool {
        self.connected
    }

    /// Closes the endpoint.
    pub fn close(&mut self) {
        self.connected = false;
    }
}

/// Non-blocking TCP socket endpoint with streaming frame buffering.
#[derive(Debug)]
pub struct TcpEndpoint {
    stream: TcpStream,
    read_buffer: Vec<u8>,
    connected: bool,
    peer_addr: Option<SocketAddr>,
}

impl TcpEndpoint {
    /// Wraps an established TCP stream in non-blocking mode with TCP_NODELAY enabled.
    pub fn new(stream: TcpStream) -> Result<Self, NetError> {
        let peer_addr = stream.peer_addr().ok();
        stream.set_nonblocking(true)?;
        let _ = stream.set_nodelay(true);
        Ok(Self {
            stream,
            read_buffer: Vec::with_capacity(4096),
            connected: true,
            peer_addr,
        })
    }

    /// Encodes and transmits a length-prefixed packet frame.
    pub fn send(&mut self, packet: &NetPacket) -> Result<(), NetError> {
        if !self.connected {
            return Err(NetError::ConnectionClosed);
        }
        let frame = packet.encode_frame()?;
        let mut total_written = 0;
        let mut retries = 0;
        while total_written < frame.len() {
            match self.stream.write(&frame[total_written..]) {
                Ok(0) => {
                    self.connected = false;
                    return Err(NetError::ConnectionClosed);
                }
                Ok(n) => {
                    total_written += n;
                    retries = 0;
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => {
                    retries += 1;
                    if retries > 500 {
                        self.connected = false;
                        return Err(NetError::Io(std::io::Error::new(
                            ErrorKind::TimedOut,
                            "TCP send buffer saturated",
                        )));
                    }
                    std::thread::yield_now();
                }
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(e) => {
                    self.connected = false;
                    return Err(NetError::Io(e));
                }
            }
        }
        let _ = self.stream.flush();
        Ok(())
    }

    /// Reads pending bytes from the socket and decodes all complete wire frames.
    pub fn poll_incoming(&mut self) -> Result<Vec<NetPacket>, NetError> {
        if !self.connected {
            return Ok(Vec::new());
        }

        let mut chunk = [0u8; 4096];
        loop {
            match self.stream.read(&mut chunk) {
                Ok(0) => {
                    self.connected = false;
                    break;
                }
                Ok(n) => {
                    self.read_buffer.extend_from_slice(&chunk[..n]);
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => {
                    break;
                }
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(e) => {
                    self.connected = false;
                    return Err(NetError::Io(e));
                }
            }
        }

        let mut packets = Vec::new();
        let mut consumed_total = 0;
        while consumed_total < self.read_buffer.len() {
            let unparsed = &self.read_buffer[consumed_total..];
            match NetPacket::decode_frame(unparsed)? {
                Some((packet, bytes_consumed)) => {
                    packets.push(packet);
                    consumed_total += bytes_consumed;
                }
                None => break,
            }
        }

        if consumed_total > 0 {
            self.read_buffer.drain(0..consumed_total);
        }

        Ok(packets)
    }

    /// Returns true if the TCP connection is active.
    #[inline]
    pub fn is_connected(&self) -> bool {
        self.connected
    }

    /// Shuts down and closes the TCP connection.
    pub fn close(&mut self) {
        self.connected = false;
        let _ = self.stream.shutdown(Shutdown::Both);
    }

    /// Remote socket address if available.
    #[inline]
    pub fn peer_addr(&self) -> Option<SocketAddr> {
        self.peer_addr
    }
}

/// Unified session transport enum supporting both in-memory channels and TCP streams.
#[derive(Debug)]
pub enum SessionTransport {
    InMemory(InMemoryEndpoint),
    Tcp(TcpEndpoint),
}

impl SessionTransport {
    /// Creates a linked pair of in-memory endpoints.
    pub fn in_memory_pair() -> (Self, Self) {
        let (a, b) = InMemoryEndpoint::pair();
        (Self::InMemory(a), Self::InMemory(b))
    }

    /// Sends a packet over the active transport.
    pub fn send(&mut self, packet: &NetPacket) -> Result<(), NetError> {
        match self {
            Self::InMemory(ep) => ep.send(packet),
            Self::Tcp(ep) => ep.send(packet),
        }
    }

    /// Polls and decodes pending incoming packets.
    pub fn poll_incoming(&mut self) -> Result<Vec<NetPacket>, NetError> {
        match self {
            Self::InMemory(ep) => ep.poll_incoming(),
            Self::Tcp(ep) => ep.poll_incoming(),
        }
    }

    /// Returns whether the transport is connected.
    #[inline]
    pub fn is_connected(&self) -> bool {
        match self {
            Self::InMemory(ep) => ep.is_connected(),
            Self::Tcp(ep) => ep.is_connected(),
        }
    }

    /// Closes the transport.
    pub fn close(&mut self) {
        match self {
            Self::InMemory(ep) => ep.close(),
            Self::Tcp(ep) => ep.close(),
        }
    }

    /// Returns the remote peer socket address if this is a TCP transport.
    #[inline]
    pub fn peer_addr(&self) -> Option<SocketAddr> {
        match self {
            Self::InMemory(_) => None,
            Self::Tcp(ep) => ep.peer_addr(),
        }
    }
}
