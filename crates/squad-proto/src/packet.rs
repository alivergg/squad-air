pub use crate::signaling::{
    FriendPresenceInfo, PeerRecord, SignalingErrorCode, SignalingPacket,
    MAX_FRIENDS_STATUS_PER_PACKET, MAX_FRIEND_INVITE_CIPHERTEXT, MAX_QUERY_FRIENDS_PER_PACKET,
    MAX_SPAKE2_MSG_LEN, SHORT_CODE_MAX,
};
use thiserror::Error;

pub const MAGIC: [u8; 2] = [0x53, 0x51]; // "SQ"
pub const PROTO_VERSION: u8 = 0x01;
pub const MAX_ROOM_PEERS: usize = 10;
pub const MAX_NICKNAME_LEN: usize = 32;
pub const MAX_LAN_ADDRS: usize = 4;
pub const MAX_UDP_PAYLOAD: usize = 1200;
pub const P2P_HEADER_LEN: usize = 18;
pub const MAX_CHAT_TEXT_BYTES: usize = 900;
pub const MAX_BLOB_FILENAME_BYTES: usize = 128;
pub const BLOB_CHUNK_SIZE: usize = 1024;
pub const INLINE_IMAGE_MAX_BYTES: usize = 200 * 1024;
pub const MAX_STREAM_TITLE_BYTES: usize = 64;
pub const MAX_ENCODER_BACKEND_BYTES: usize = 48;
pub const MAX_STREAM_ERROR_BYTES: usize = 64;
pub const MAX_VIDEO_FRAG_BYTES: usize = 1100;
pub const VIDEO_FLAG_KEYFRAME: u8 = 0x01;
pub const VIDEO_FLAG_XOR_FEC: u8 = 0x02;
pub const STREAM_RELAY_FLAG_SUPPORTED: u8 = 0x01;
pub const STREAM_RELAY_FLAG_CAN_RELAY: u8 = 0x02;
pub const STREAM_RELAY_FLAG_PREFER_DIRECT: u8 = 0x04;
pub const OPCODE_RELAY: u8 = 0x05;
pub const RELAY_HEADER_LEN: usize = 22;
pub const MAX_RELAY_UDP_PAYLOAD: usize = MAX_UDP_PAYLOAD + RELAY_HEADER_LEN;
pub const LAN_DISCOVERY_PORT: u16 = 3479;
pub const OPCODE_LAN_ANNOUNCE: u8 = 0x06;
pub const OPCODE_LAN_GOODBYE: u8 = 0x07;
pub const OPCODE_PEER_RELAY: u8 = 0x08;
pub const OPCODE_LAN_ANNOUNCE_LOCKED: u8 = 0x09;
pub const MAX_LAN_ROOM_NAME_LEN: usize = 48;
pub const MAX_LAN_PASSWORD_LEN: usize = 64;
pub const OPCODE_SPAKE2_HOST_REPLY: u8 = 0x60;
pub const OPCODE_SPAKE2_JOINER_RETRY: u8 = 0x61;
pub const OPCODE_SPAKE2_LAN_AUTH_REQ: u8 = 0x62;
pub const OPCODE_SPAKE2_LAN_AUTH_REPLY: u8 = 0x63;
pub const LAN_AUTH_STATUS_OK: u8 = 0;
pub const LAN_AUTH_STATUS_RATE_LIMITED: u8 = 1;
pub const LAN_AUTH_STATUS_NOT_FOUND: u8 = 2;
pub const MAX_SPAKE2_ENCRYPTED_INVITE: usize = 128;

pub type RoomId = [u8; 16];
pub type ClientUuid = [u8; 16];
pub type PeerId = u16;

#[derive(Debug, Error)]
pub enum ProtoError {
    #[error("packet too short: expected at least {expected} bytes, got {actual}")]
    PacketTooShort { expected: usize, actual: usize },
    #[error("packet exceeds max UDP payload ({0} bytes)")]
    PacketTooLarge(usize),
    #[error("invalid magic bytes or protocol version")]
    InvalidHeader,
    #[error("unknown message opcode: 0x{0:02x}")]
    UnknownOpcode(u8),
    #[error("invalid UTF-8 string in packet")]
    InvalidUtf8,
    #[error("AEAD authentication or decryption failed")]
    CryptoFailure,
    #[error("invalid invite URI: {0}")]
    InvalidInvite(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Spake2Packet {
    /// `0x60` Host -> Joiner (unencrypted P2P SPAKE2 reply carrying AEAD-sealed invite)
    HostReply {
        code: u32,
        spake2_msg_b: Vec<u8>,
        nonce: [u8; 12],
        encrypted_invite: Vec<u8>,
    },
    /// `0x61` Joiner -> Host (retry packet during hole punching)
    JoinerRetry { code: u32, spake2_msg_a: Vec<u8> },
    /// `0x62` LAN Joiner -> LAN Host (password-protected room SPAKE2 message A)
    LanAuthReq {
        announce_id: RoomId,
        attempt_id: u64,
        spake2_msg_a: Vec<u8>,
    },
    /// `0x63` LAN Host -> LAN Joiner (SPAKE2 message B + AEAD-sealed invite or error status)
    LanAuthReply {
        announce_id: RoomId,
        attempt_id: u64,
        status: u8,
        spake2_msg_b: Vec<u8>,
        nonce: [u8; 12],
        encrypted_invite: Vec<u8>,
    },
}

#[inline]
pub fn is_spake2_datagram(datagram: &[u8]) -> bool {
    datagram.len() >= 4
        && datagram[0..2] == MAGIC
        && datagram[2] == PROTO_VERSION
        && matches!(
            datagram[3],
            OPCODE_SPAKE2_HOST_REPLY
                | OPCODE_SPAKE2_JOINER_RETRY
                | OPCODE_SPAKE2_LAN_AUTH_REQ
                | OPCODE_SPAKE2_LAN_AUTH_REPLY
        )
}

impl Spake2Packet {
    pub fn encode(&self) -> Result<Vec<u8>, ProtoError> {
        let mut buf = Vec::with_capacity(128);
        buf.extend_from_slice(&MAGIC);
        buf.push(PROTO_VERSION);

        match self {
            Spake2Packet::HostReply {
                code,
                spake2_msg_b,
                nonce,
                encrypted_invite,
            } => {
                if *code > SHORT_CODE_MAX
                    || spake2_msg_b.is_empty()
                    || spake2_msg_b.len() > MAX_SPAKE2_MSG_LEN
                    || encrypted_invite.len() > MAX_SPAKE2_ENCRYPTED_INVITE
                {
                    return Err(ProtoError::InvalidHeader);
                }
                buf.push(OPCODE_SPAKE2_HOST_REPLY);
                buf.extend_from_slice(&code.to_be_bytes());
                buf.push(spake2_msg_b.len() as u8);
                buf.extend_from_slice(spake2_msg_b);
                buf.extend_from_slice(nonce);
                buf.extend_from_slice(&(encrypted_invite.len() as u16).to_be_bytes());
                buf.extend_from_slice(encrypted_invite);
            }
            Spake2Packet::JoinerRetry { code, spake2_msg_a } => {
                if *code > SHORT_CODE_MAX
                    || spake2_msg_a.is_empty()
                    || spake2_msg_a.len() > MAX_SPAKE2_MSG_LEN
                {
                    return Err(ProtoError::InvalidHeader);
                }
                buf.push(OPCODE_SPAKE2_JOINER_RETRY);
                buf.extend_from_slice(&code.to_be_bytes());
                buf.push(spake2_msg_a.len() as u8);
                buf.extend_from_slice(spake2_msg_a);
            }
            Spake2Packet::LanAuthReq {
                announce_id,
                attempt_id,
                spake2_msg_a,
            } => {
                if spake2_msg_a.is_empty() || spake2_msg_a.len() > MAX_SPAKE2_MSG_LEN {
                    return Err(ProtoError::InvalidHeader);
                }
                buf.push(OPCODE_SPAKE2_LAN_AUTH_REQ);
                buf.extend_from_slice(announce_id);
                buf.extend_from_slice(&attempt_id.to_be_bytes());
                buf.push(spake2_msg_a.len() as u8);
                buf.extend_from_slice(spake2_msg_a);
            }
            Spake2Packet::LanAuthReply {
                announce_id,
                attempt_id,
                status,
                spake2_msg_b,
                nonce,
                encrypted_invite,
            } => {
                if *status > LAN_AUTH_STATUS_NOT_FOUND
                    || spake2_msg_b.len() > MAX_SPAKE2_MSG_LEN
                    || encrypted_invite.len() > MAX_SPAKE2_ENCRYPTED_INVITE
                {
                    return Err(ProtoError::InvalidHeader);
                }
                if *status == LAN_AUTH_STATUS_OK
                    && (spake2_msg_b.is_empty() || encrypted_invite.is_empty())
                {
                    return Err(ProtoError::InvalidHeader);
                }
                buf.push(OPCODE_SPAKE2_LAN_AUTH_REPLY);
                buf.extend_from_slice(announce_id);
                buf.extend_from_slice(&attempt_id.to_be_bytes());
                buf.push(*status);
                buf.push(spake2_msg_b.len() as u8);
                buf.extend_from_slice(spake2_msg_b);
                buf.extend_from_slice(nonce);
                buf.extend_from_slice(&(encrypted_invite.len() as u16).to_be_bytes());
                buf.extend_from_slice(encrypted_invite);
            }
        }

        if buf.len() > MAX_UDP_PAYLOAD {
            return Err(ProtoError::PacketTooLarge(buf.len()));
        }
        Ok(buf)
    }

    pub fn decode(data: &[u8]) -> Result<Self, ProtoError> {
        if data.len() > MAX_UDP_PAYLOAD {
            return Err(ProtoError::PacketTooLarge(data.len()));
        }
        if data.len() < 4 {
            return Err(ProtoError::PacketTooShort {
                expected: 4,
                actual: data.len(),
            });
        }
        if data[0..2] != MAGIC || data[2] != PROTO_VERSION {
            return Err(ProtoError::InvalidHeader);
        }

        let opcode = data[3];
        let mut cursor = 4usize;

        match opcode {
            OPCODE_SPAKE2_HOST_REPLY => {
                need_bytes(data, cursor, 5)?;
                let code = u32::from_be_bytes([
                    data[cursor],
                    data[cursor + 1],
                    data[cursor + 2],
                    data[cursor + 3],
                ]);
                let msg_len = data[cursor + 4] as usize;
                cursor += 5;
                if code > SHORT_CODE_MAX || msg_len == 0 || msg_len > MAX_SPAKE2_MSG_LEN {
                    return Err(ProtoError::InvalidHeader);
                }
                need_bytes(data, cursor, msg_len + 14)?;
                let spake2_msg_b = data[cursor..cursor + msg_len].to_vec();
                cursor += msg_len;
                let mut nonce = [0u8; 12];
                nonce.copy_from_slice(&data[cursor..cursor + 12]);
                let enc_len = u16::from_be_bytes([data[cursor + 12], data[cursor + 13]]) as usize;
                cursor += 14;
                if enc_len > MAX_SPAKE2_ENCRYPTED_INVITE {
                    return Err(ProtoError::PacketTooLarge(enc_len));
                }
                need_bytes(data, cursor, enc_len)?;
                Ok(Spake2Packet::HostReply {
                    code,
                    spake2_msg_b,
                    nonce,
                    encrypted_invite: data[cursor..cursor + enc_len].to_vec(),
                })
            }
            OPCODE_SPAKE2_JOINER_RETRY => {
                need_bytes(data, cursor, 5)?;
                let code = u32::from_be_bytes([
                    data[cursor],
                    data[cursor + 1],
                    data[cursor + 2],
                    data[cursor + 3],
                ]);
                let msg_len = data[cursor + 4] as usize;
                cursor += 5;
                if code > SHORT_CODE_MAX || msg_len == 0 || msg_len > MAX_SPAKE2_MSG_LEN {
                    return Err(ProtoError::InvalidHeader);
                }
                need_bytes(data, cursor, msg_len)?;
                Ok(Spake2Packet::JoinerRetry {
                    code,
                    spake2_msg_a: data[cursor..cursor + msg_len].to_vec(),
                })
            }
            OPCODE_SPAKE2_LAN_AUTH_REQ => {
                need_bytes(data, cursor, 16 + 8 + 1)?;
                let mut announce_id = [0u8; 16];
                announce_id.copy_from_slice(&data[cursor..cursor + 16]);
                cursor += 16;
                let attempt_id = u64::from_be_bytes(data[cursor..cursor + 8].try_into().unwrap());
                let msg_len = data[cursor + 8] as usize;
                cursor += 9;
                if msg_len == 0 || msg_len > MAX_SPAKE2_MSG_LEN {
                    return Err(ProtoError::InvalidHeader);
                }
                need_bytes(data, cursor, msg_len)?;
                Ok(Spake2Packet::LanAuthReq {
                    announce_id,
                    attempt_id,
                    spake2_msg_a: data[cursor..cursor + msg_len].to_vec(),
                })
            }
            OPCODE_SPAKE2_LAN_AUTH_REPLY => {
                need_bytes(data, cursor, 16 + 8 + 1 + 1)?;
                let mut announce_id = [0u8; 16];
                announce_id.copy_from_slice(&data[cursor..cursor + 16]);
                cursor += 16;
                let attempt_id = u64::from_be_bytes(data[cursor..cursor + 8].try_into().unwrap());
                let status = data[cursor + 8];
                let msg_len = data[cursor + 9] as usize;
                cursor += 10;
                if status > LAN_AUTH_STATUS_NOT_FOUND || msg_len > MAX_SPAKE2_MSG_LEN {
                    return Err(ProtoError::InvalidHeader);
                }
                if status == LAN_AUTH_STATUS_OK && msg_len == 0 {
                    return Err(ProtoError::InvalidHeader);
                }
                need_bytes(data, cursor, msg_len + 14)?;
                let spake2_msg_b = data[cursor..cursor + msg_len].to_vec();
                cursor += msg_len;
                let mut nonce = [0u8; 12];
                nonce.copy_from_slice(&data[cursor..cursor + 12]);
                let enc_len = u16::from_be_bytes([data[cursor + 12], data[cursor + 13]]) as usize;
                cursor += 14;
                if enc_len > MAX_SPAKE2_ENCRYPTED_INVITE {
                    return Err(ProtoError::PacketTooLarge(enc_len));
                }
                if status == LAN_AUTH_STATUS_OK && enc_len == 0 {
                    return Err(ProtoError::InvalidHeader);
                }
                need_bytes(data, cursor, enc_len)?;
                Ok(Spake2Packet::LanAuthReply {
                    announce_id,
                    attempt_id,
                    status,
                    spake2_msg_b,
                    nonce,
                    encrypted_invite: data[cursor..cursor + enc_len].to_vec(),
                })
            }
            other => Err(ProtoError::UnknownOpcode(other)),
        }
    }
}

#[inline]
fn is_envelope_datagram(datagram: &[u8], opcode: u8) -> bool {
    datagram.len() >= RELAY_HEADER_LEN + P2P_HEADER_LEN
        && datagram[0..2] == MAGIC
        && datagram[2] == PROTO_VERSION
        && datagram[3] == opcode
}

fn encode_envelope_into(
    opcode: u8,
    room_id: &RoomId,
    peer_id: PeerId,
    inner_p2p: &[u8],
    out: &mut Vec<u8>,
) -> Result<(), ProtoError> {
    if inner_p2p.len() < P2P_HEADER_LEN {
        return Err(ProtoError::PacketTooShort {
            expected: P2P_HEADER_LEN,
            actual: inner_p2p.len(),
        });
    }
    if inner_p2p.len() > MAX_UDP_PAYLOAD {
        return Err(ProtoError::PacketTooLarge(
            RELAY_HEADER_LEN + inner_p2p.len(),
        ));
    }
    out.clear();
    out.reserve(RELAY_HEADER_LEN + inner_p2p.len());
    out.extend_from_slice(&MAGIC);
    out.push(PROTO_VERSION);
    out.push(opcode);
    out.extend_from_slice(room_id);
    out.extend_from_slice(&peer_id.to_be_bytes());
    out.extend_from_slice(inner_p2p);
    Ok(())
}

fn parse_envelope_header(
    datagram: &[u8],
    opcode: u8,
) -> Result<(RoomId, PeerId, &[u8]), ProtoError> {
    if datagram.len() < RELAY_HEADER_LEN + P2P_HEADER_LEN {
        return Err(ProtoError::PacketTooShort {
            expected: RELAY_HEADER_LEN + P2P_HEADER_LEN,
            actual: datagram.len(),
        });
    }
    if datagram.len() > MAX_RELAY_UDP_PAYLOAD {
        return Err(ProtoError::PacketTooLarge(datagram.len()));
    }
    if datagram[0..2] != MAGIC || datagram[2] != PROTO_VERSION || datagram[3] != opcode {
        return Err(ProtoError::InvalidHeader);
    }
    let mut room_id = [0u8; 16];
    room_id.copy_from_slice(&datagram[4..20]);
    let peer_id = u16::from_be_bytes([datagram[20], datagram[21]]);
    Ok((room_id, peer_id, &datagram[RELAY_HEADER_LEN..]))
}

#[inline]
pub fn is_relay_datagram(datagram: &[u8]) -> bool {
    is_envelope_datagram(datagram, OPCODE_RELAY)
}

#[inline]
pub fn is_peer_relay_datagram(datagram: &[u8]) -> bool {
    is_envelope_datagram(datagram, OPCODE_PEER_RELAY)
}

/// Wraps an already-sealed P2P datagram into a 22-byte relay envelope:
/// `[MAGIC(2), PROTO_VERSION(1), OPCODE_RELAY(1), room_id(16), peer_id(2)]`.
pub fn encode_relay_datagram_into(
    room_id: &RoomId,
    peer_id: PeerId,
    inner_p2p: &[u8],
    out: &mut Vec<u8>,
) -> Result<(), ProtoError> {
    encode_envelope_into(OPCODE_RELAY, room_id, peer_id, inner_p2p, out)
}

/// Wraps an already-sealed P2P datagram into a 22-byte peer-mesh relay envelope (`OPCODE_PEER_RELAY`).
pub fn encode_peer_relay_datagram_into(
    room_id: &RoomId,
    peer_id: PeerId,
    inner_p2p: &[u8],
    out: &mut Vec<u8>,
) -> Result<(), ProtoError> {
    encode_envelope_into(OPCODE_PEER_RELAY, room_id, peer_id, inner_p2p, out)
}

pub fn parse_relay_header(datagram: &[u8]) -> Result<(RoomId, PeerId, &[u8]), ProtoError> {
    parse_envelope_header(datagram, OPCODE_RELAY)
}

pub fn parse_peer_relay_header(datagram: &[u8]) -> Result<(RoomId, PeerId, &[u8]), ProtoError> {
    parse_envelope_header(datagram, OPCODE_PEER_RELAY)
}

#[inline]
pub fn rewrite_relay_peer_id(datagram: &mut [u8], new_peer_id: PeerId) {
    if datagram.len() >= RELAY_HEADER_LEN {
        datagram[20..22].copy_from_slice(&new_peer_id.to_be_bytes());
    }
}

#[derive(Clone, PartialEq, Eq)]
pub enum LanDiscoveryPacket {
    /// `0x06` UDP broadcast advertising an open zero-config LAN room.
    Announce {
        room_id: RoomId,
        secret: [u8; 32],
        rv_port: u16,
        peer_count: u8,
        max_peers: u8,
        room_name: String,
        host_nickname: String,
    },
    /// `0x07` UDP broadcast announcing that a LAN room closed or migrated.
    Goodbye { room_id: RoomId, rv_port: u16 },
    /// `0x09` UDP broadcast advertising a password-protected LAN room without leaking its secret.
    AnnounceLocked {
        announce_id: RoomId,
        rv_port: u16,
        auth_port: u16,
        peer_count: u8,
        max_peers: u8,
        room_name: String,
        host_nickname: String,
    },
}

impl std::fmt::Debug for LanDiscoveryPacket {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Announce {
                room_id,
                secret: _,
                rv_port,
                peer_count,
                max_peers,
                room_name,
                host_nickname,
            } => f
                .debug_struct("Announce")
                .field("room_id", room_id)
                .field("secret", &"[REDACTED]")
                .field("rv_port", rv_port)
                .field("peer_count", peer_count)
                .field("max_peers", max_peers)
                .field("room_name", room_name)
                .field("host_nickname", host_nickname)
                .finish(),
            Self::Goodbye { room_id, rv_port } => f
                .debug_struct("Goodbye")
                .field("room_id", room_id)
                .field("rv_port", rv_port)
                .finish(),
            Self::AnnounceLocked {
                announce_id,
                rv_port,
                auth_port,
                peer_count,
                max_peers,
                room_name,
                host_nickname,
            } => f
                .debug_struct("AnnounceLocked")
                .field("announce_id", announce_id)
                .field("rv_port", rv_port)
                .field("auth_port", auth_port)
                .field("peer_count", peer_count)
                .field("max_peers", max_peers)
                .field("room_name", room_name)
                .field("host_nickname", host_nickname)
                .finish(),
        }
    }
}

impl LanDiscoveryPacket {
    pub fn encode(&self) -> Result<Vec<u8>, ProtoError> {
        let mut buf = Vec::with_capacity(160);
        buf.extend_from_slice(&MAGIC);
        buf.push(PROTO_VERSION);

        match self {
            LanDiscoveryPacket::Announce {
                room_id,
                secret,
                rv_port,
                peer_count,
                max_peers,
                room_name,
                host_nickname,
            } => {
                buf.push(OPCODE_LAN_ANNOUNCE);
                buf.extend_from_slice(room_id);
                buf.extend_from_slice(secret);
                buf.extend_from_slice(&rv_port.to_be_bytes());
                buf.push(*peer_count);
                buf.push(*max_peers);

                let name_bytes = truncate_utf8(room_name, MAX_LAN_ROOM_NAME_LEN);
                buf.push(name_bytes.len() as u8);
                buf.extend_from_slice(name_bytes);

                let nick_bytes = truncate_utf8(host_nickname, MAX_NICKNAME_LEN);
                buf.push(nick_bytes.len() as u8);
                buf.extend_from_slice(nick_bytes);
            }
            LanDiscoveryPacket::Goodbye { room_id, rv_port } => {
                buf.push(OPCODE_LAN_GOODBYE);
                buf.extend_from_slice(room_id);
                buf.extend_from_slice(&rv_port.to_be_bytes());
            }
            LanDiscoveryPacket::AnnounceLocked {
                announce_id,
                rv_port,
                auth_port,
                peer_count,
                max_peers,
                room_name,
                host_nickname,
            } => {
                buf.push(OPCODE_LAN_ANNOUNCE_LOCKED);
                buf.extend_from_slice(announce_id);
                buf.extend_from_slice(&rv_port.to_be_bytes());
                buf.extend_from_slice(&auth_port.to_be_bytes());
                buf.push(*peer_count);
                buf.push(*max_peers);

                let name_bytes = truncate_utf8(room_name, MAX_LAN_ROOM_NAME_LEN);
                buf.push(name_bytes.len() as u8);
                buf.extend_from_slice(name_bytes);

                let nick_bytes = truncate_utf8(host_nickname, MAX_NICKNAME_LEN);
                buf.push(nick_bytes.len() as u8);
                buf.extend_from_slice(nick_bytes);
            }
        }

        if buf.len() > MAX_UDP_PAYLOAD {
            return Err(ProtoError::PacketTooLarge(buf.len()));
        }
        Ok(buf)
    }

    pub fn decode(data: &[u8]) -> Result<Self, ProtoError> {
        if data.len() > MAX_UDP_PAYLOAD {
            return Err(ProtoError::PacketTooLarge(data.len()));
        }
        if data.len() < 4 {
            return Err(ProtoError::PacketTooShort {
                expected: 4,
                actual: data.len(),
            });
        }
        if data[0..2] != MAGIC || data[2] != PROTO_VERSION {
            return Err(ProtoError::InvalidHeader);
        }

        let opcode = data[3];
        let mut cursor = 4usize;

        match opcode {
            OPCODE_LAN_ANNOUNCE => {
                need_bytes(data, cursor, 16 + 32 + 2 + 1 + 1 + 1)?;
                let mut room_id = [0u8; 16];
                room_id.copy_from_slice(&data[cursor..cursor + 16]);
                cursor += 16;

                let mut secret = [0u8; 32];
                secret.copy_from_slice(&data[cursor..cursor + 32]);
                cursor += 32;

                let rv_port = u16::from_be_bytes([data[cursor], data[cursor + 1]]);
                let peer_count = data[cursor + 2];
                let max_peers = data[cursor + 3];
                let name_len = data[cursor + 4] as usize;
                cursor += 5;

                if name_len > MAX_LAN_ROOM_NAME_LEN {
                    return Err(ProtoError::InvalidHeader);
                }
                need_bytes(data, cursor, name_len + 1)?;
                let room_name_raw = std::str::from_utf8(&data[cursor..cursor + name_len])
                    .map_err(|_| ProtoError::InvalidUtf8)?;
                let room_name = sanitize_display_str(room_name_raw, MAX_LAN_ROOM_NAME_LEN);
                cursor += name_len;

                let nick_len = data[cursor] as usize;
                cursor += 1;
                if nick_len > MAX_NICKNAME_LEN {
                    return Err(ProtoError::InvalidHeader);
                }
                need_bytes(data, cursor, nick_len)?;
                let host_nickname_raw = std::str::from_utf8(&data[cursor..cursor + nick_len])
                    .map_err(|_| ProtoError::InvalidUtf8)?;
                let host_nickname = sanitize_display_str(host_nickname_raw, MAX_NICKNAME_LEN);

                Ok(LanDiscoveryPacket::Announce {
                    room_id,
                    secret,
                    rv_port,
                    peer_count,
                    max_peers,
                    room_name,
                    host_nickname,
                })
            }
            OPCODE_LAN_GOODBYE => {
                need_bytes(data, cursor, 18)?;
                let mut room_id = [0u8; 16];
                room_id.copy_from_slice(&data[cursor..cursor + 16]);
                let rv_port = u16::from_be_bytes([data[cursor + 16], data[cursor + 17]]);
                Ok(LanDiscoveryPacket::Goodbye { room_id, rv_port })
            }
            OPCODE_LAN_ANNOUNCE_LOCKED => {
                need_bytes(data, cursor, 16 + 2 + 2 + 1 + 1 + 1)?;
                let mut announce_id = [0u8; 16];
                announce_id.copy_from_slice(&data[cursor..cursor + 16]);
                cursor += 16;

                let rv_port = u16::from_be_bytes([data[cursor], data[cursor + 1]]);
                let auth_port = u16::from_be_bytes([data[cursor + 2], data[cursor + 3]]);
                let peer_count = data[cursor + 4];
                let max_peers = data[cursor + 5];
                let name_len = data[cursor + 6] as usize;
                cursor += 7;

                if name_len > MAX_LAN_ROOM_NAME_LEN {
                    return Err(ProtoError::InvalidHeader);
                }
                need_bytes(data, cursor, name_len + 1)?;
                let room_name_raw = std::str::from_utf8(&data[cursor..cursor + name_len])
                    .map_err(|_| ProtoError::InvalidUtf8)?;
                let room_name = sanitize_display_str(room_name_raw, MAX_LAN_ROOM_NAME_LEN);
                cursor += name_len;

                let nick_len = data[cursor] as usize;
                cursor += 1;
                if nick_len > MAX_NICKNAME_LEN {
                    return Err(ProtoError::InvalidHeader);
                }
                need_bytes(data, cursor, nick_len)?;
                let host_nickname_raw = std::str::from_utf8(&data[cursor..cursor + nick_len])
                    .map_err(|_| ProtoError::InvalidUtf8)?;
                let host_nickname = sanitize_display_str(host_nickname_raw, MAX_NICKNAME_LEN);

                Ok(LanDiscoveryPacket::AnnounceLocked {
                    announce_id,
                    rv_port,
                    auth_port,
                    peer_count,
                    max_peers,
                    room_name,
                    host_nickname,
                })
            }
            other => Err(ProtoError::UnknownOpcode(other)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum P2pMsgType {
    PunchSyn = 0x10,
    PunchAck = 0x11,
    Ping = 0x12,
    Pong = 0x13,
    LanHostMigrate = 0x14,
    LanHostClaim = 0x15,
    MeshReachability = 0x16,
    IdentityAnnounce = 0x17,
    AudioOpus = 0x20,
    AudioDtxKeepalive = 0x21,
    ChatText = 0x30,
    ChatAck = 0x31,
    HistorySyncReq = 0x32,
    BlobOffer = 0x40,
    BlobChunkReq = 0x41,
    BlobChunkData = 0x42,
    BlobHave = 0x43,
    AvatarAnnounce = 0x44,
    StreamAnnounce = 0x50,
    StreamSubscribe = 0x51,
    StreamPli = 0x52,
    VideoFrameFrag = 0x53,
    StreamDecoderError = 0x54,
    StreamAudioOpus = 0x55,
    StreamRelayCaps = 0x56,
    StreamRelayAssign = 0x57,
    VideoRelayFrag = 0x58,
    StreamAudioRelayOpus = 0x59,
}

impl P2pMsgType {
    pub fn from_u8(val: u8) -> Result<Self, ProtoError> {
        match val {
            0x10 => Ok(Self::PunchSyn),
            0x11 => Ok(Self::PunchAck),
            0x12 => Ok(Self::Ping),
            0x13 => Ok(Self::Pong),
            0x14 => Ok(Self::LanHostMigrate),
            0x15 => Ok(Self::LanHostClaim),
            0x16 => Ok(Self::MeshReachability),
            0x17 => Ok(Self::IdentityAnnounce),
            0x20 => Ok(Self::AudioOpus),
            0x21 => Ok(Self::AudioDtxKeepalive),
            0x30 => Ok(Self::ChatText),
            0x31 => Ok(Self::ChatAck),
            0x32 => Ok(Self::HistorySyncReq),
            0x40 => Ok(Self::BlobOffer),
            0x41 => Ok(Self::BlobChunkReq),
            0x42 => Ok(Self::BlobChunkData),
            0x43 => Ok(Self::BlobHave),
            0x44 => Ok(Self::AvatarAnnounce),
            0x50 => Ok(Self::StreamAnnounce),
            0x51 => Ok(Self::StreamSubscribe),
            0x52 => Ok(Self::StreamPli),
            0x53 => Ok(Self::VideoFrameFrag),
            0x54 => Ok(Self::StreamDecoderError),
            0x55 => Ok(Self::StreamAudioOpus),
            0x56 => Ok(Self::StreamRelayCaps),
            0x57 => Ok(Self::StreamRelayAssign),
            0x58 => Ok(Self::VideoRelayFrag),
            0x59 => Ok(Self::StreamAudioRelayOpus),
            other => Err(ProtoError::UnknownOpcode(other)),
        }
    }

    /// Returns `true` if this message type is permitted over the central server UDP relay
    /// (voice, chat, lightweight avatar announce, and signaling/keepalives).
    /// Heavy screen-share video/stream media and file transfers are restricted to Direct P2P or Peer-Mesh Relay.
    #[inline]
    pub const fn is_server_relay_allowed(self) -> bool {
        !matches!(
            self,
            Self::BlobOffer
                | Self::BlobChunkReq
                | Self::BlobChunkData
                | Self::BlobHave
                | Self::StreamSubscribe
                | Self::StreamPli
                | Self::VideoFrameFrag
                | Self::StreamDecoderError
                | Self::StreamAudioOpus
                | Self::StreamRelayCaps
                | Self::StreamRelayAssign
                | Self::VideoRelayFrag
                | Self::StreamAudioRelayOpus
        )
    }
}

/// 18-byte cleartext header used as AEAD Additional Authenticated Data (AAD).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct P2pHeader {
    pub msg_type: P2pMsgType,
    pub room_prefix: [u8; 4],
    pub sender_peer_id: PeerId,
    pub seq_num: u64,
}

impl P2pHeader {
    #[inline]
    pub fn encode(&self) -> [u8; P2P_HEADER_LEN] {
        let mut out = [0u8; P2P_HEADER_LEN];
        out[0..2].copy_from_slice(&MAGIC);
        out[2] = PROTO_VERSION;
        out[3] = self.msg_type as u8;
        out[4..8].copy_from_slice(&self.room_prefix);
        out[8..10].copy_from_slice(&self.sender_peer_id.to_be_bytes());
        out[10..18].copy_from_slice(&self.seq_num.to_be_bytes());
        out
    }

    #[inline]
    pub fn decode(bytes: &[u8]) -> Result<Self, ProtoError> {
        if bytes.len() < P2P_HEADER_LEN {
            return Err(ProtoError::PacketTooShort {
                expected: P2P_HEADER_LEN,
                actual: bytes.len(),
            });
        }
        if bytes[0..2] != MAGIC || bytes[2] != PROTO_VERSION {
            return Err(ProtoError::InvalidHeader);
        }
        let msg_type = P2pMsgType::from_u8(bytes[3])?;
        let mut room_prefix = [0u8; 4];
        room_prefix.copy_from_slice(&bytes[4..8]);
        let sender_peer_id = u16::from_be_bytes([bytes[8], bytes[9]]);
        let seq_num = u64::from_be_bytes([
            bytes[10], bytes[11], bytes[12], bytes[13], bytes[14], bytes[15], bytes[16], bytes[17],
        ]);
        Ok(Self {
            msg_type,
            room_prefix,
            sender_peer_id,
            seq_num,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum P2pPayload {
    PunchSyn {
        client_uuid: ClientUuid,
        timestamp_us: u64,
    },
    PunchAck {
        client_uuid: ClientUuid,
        echo_timestamp_us: u64,
    },
    Ping {
        timestamp_us: u64,
    },
    Pong {
        echo_timestamp_us: u64,
    },
    LanHostMigrate {
        new_host_peer_id: PeerId,
    },
    LanHostClaim {
        rv_port: u16,
        room_name: String,
    },
    MeshReachability {
        direct_peers: Vec<PeerId>,
    },
    IdentityAnnounce {
        pub_key: [u8; 32],
    },
    AudioOpus {
        opus_data: Vec<u8>,
    },
    AudioDtxKeepalive,
    ChatText {
        sender_uuid: ClientUuid,
        sender_nickname: String,
        msg_id: u64,
        timestamp_ms: u64,
        text: String,
    },
    ChatAck {
        msg_id: u64,
    },
    HistorySyncReq,
    BlobOffer {
        sender_uuid: ClientUuid,
        sender_nickname: String,
        blob_id: [u8; 16],
        msg_id: u64,
        timestamp_ms: u64,
        kind: u8,
        auto_download: bool,
        filename: String,
        total_size: u64,
        chunk_size: u16,
        total_chunks: u32,
        blake3_root: [u8; 32],
    },
    BlobChunkReq {
        blob_id: [u8; 16],
        start_chunk: u32,
        bitmask: u64,
    },
    BlobChunkData {
        blob_id: [u8; 16],
        chunk_index: u32,
        data: Vec<u8>,
    },
    BlobHave {
        blob_id: [u8; 16],
    },
    AvatarAnnounce {
        avatar_hash: [u8; 32],
        total_size: u32,
        total_chunks: u16,
    },
    StreamAnnounce {
        is_streaming: bool,
        codec: u8,
        has_audio: bool,
        width: u16,
        height: u16,
        fps: u8,
        source_title: String,
        encoder_backend: String,
    },
    StreamSubscribe {
        subscribe: bool,
    },
    StreamPli,
    VideoFrameFrag {
        frame_id: u32,
        frag_idx: u16,
        frag_count: u16,
        flags: u8,
        data: Vec<u8>,
    },
    StreamDecoderError {
        failed_codec: u8,
        reason: String,
    },
    StreamAudioOpus {
        opus_data: Vec<u8>,
    },
    StreamRelayCaps {
        origin_peer_id: PeerId,
        flags: u8,
    },
    StreamRelayAssign {
        origin_peer_id: PeerId,
        generation: u32,
        parent_peer_id: PeerId,
        children: Vec<PeerId>,
    },
    VideoRelayFrag {
        origin_peer_id: PeerId,
        frame_id: u32,
        frag_idx: u16,
        frag_count: u16,
        flags: u8,
        data: Vec<u8>,
    },
    StreamAudioRelayOpus {
        origin_peer_id: PeerId,
        origin_seq_num: u64,
        opus_data: Vec<u8>,
    },
}

impl P2pPayload {
    pub fn msg_type(&self) -> P2pMsgType {
        match self {
            P2pPayload::PunchSyn { .. } => P2pMsgType::PunchSyn,
            P2pPayload::PunchAck { .. } => P2pMsgType::PunchAck,
            P2pPayload::Ping { .. } => P2pMsgType::Ping,
            P2pPayload::Pong { .. } => P2pMsgType::Pong,
            P2pPayload::LanHostMigrate { .. } => P2pMsgType::LanHostMigrate,
            P2pPayload::LanHostClaim { .. } => P2pMsgType::LanHostClaim,
            P2pPayload::MeshReachability { .. } => P2pMsgType::MeshReachability,
            P2pPayload::IdentityAnnounce { .. } => P2pMsgType::IdentityAnnounce,
            P2pPayload::AudioOpus { .. } => P2pMsgType::AudioOpus,
            P2pPayload::AudioDtxKeepalive => P2pMsgType::AudioDtxKeepalive,
            P2pPayload::ChatText { .. } => P2pMsgType::ChatText,
            P2pPayload::ChatAck { .. } => P2pMsgType::ChatAck,
            P2pPayload::HistorySyncReq => P2pMsgType::HistorySyncReq,
            P2pPayload::BlobOffer { .. } => P2pMsgType::BlobOffer,
            P2pPayload::BlobChunkReq { .. } => P2pMsgType::BlobChunkReq,
            P2pPayload::BlobChunkData { .. } => P2pMsgType::BlobChunkData,
            P2pPayload::BlobHave { .. } => P2pMsgType::BlobHave,
            P2pPayload::AvatarAnnounce { .. } => P2pMsgType::AvatarAnnounce,
            P2pPayload::StreamAnnounce { .. } => P2pMsgType::StreamAnnounce,
            P2pPayload::StreamSubscribe { .. } => P2pMsgType::StreamSubscribe,
            P2pPayload::StreamPli => P2pMsgType::StreamPli,
            P2pPayload::VideoFrameFrag { .. } => P2pMsgType::VideoFrameFrag,
            P2pPayload::StreamDecoderError { .. } => P2pMsgType::StreamDecoderError,
            P2pPayload::StreamAudioOpus { .. } => P2pMsgType::StreamAudioOpus,
            P2pPayload::StreamRelayCaps { .. } => P2pMsgType::StreamRelayCaps,
            P2pPayload::StreamRelayAssign { .. } => P2pMsgType::StreamRelayAssign,
            P2pPayload::VideoRelayFrag { .. } => P2pMsgType::VideoRelayFrag,
            P2pPayload::StreamAudioRelayOpus { .. } => P2pMsgType::StreamAudioRelayOpus,
        }
    }

    pub fn encode_body(&self, out: &mut Vec<u8>) -> Result<(), ProtoError> {
        match self {
            P2pPayload::PunchSyn {
                client_uuid,
                timestamp_us,
            } => {
                out.extend_from_slice(client_uuid);
                out.extend_from_slice(&timestamp_us.to_be_bytes());
            }
            P2pPayload::PunchAck {
                client_uuid,
                echo_timestamp_us,
            } => {
                out.extend_from_slice(client_uuid);
                out.extend_from_slice(&echo_timestamp_us.to_be_bytes());
            }
            P2pPayload::Ping { timestamp_us } => {
                out.extend_from_slice(&timestamp_us.to_be_bytes());
            }
            P2pPayload::Pong { echo_timestamp_us } => {
                out.extend_from_slice(&echo_timestamp_us.to_be_bytes());
            }
            P2pPayload::LanHostMigrate { new_host_peer_id } => {
                out.extend_from_slice(&new_host_peer_id.to_be_bytes());
            }
            P2pPayload::LanHostClaim { rv_port, room_name } => {
                let name_bytes = truncate_utf8(room_name, MAX_LAN_ROOM_NAME_LEN);
                out.extend_from_slice(&rv_port.to_be_bytes());
                out.push(name_bytes.len() as u8);
                out.extend_from_slice(name_bytes);
            }
            P2pPayload::MeshReachability { direct_peers } => {
                let count = direct_peers.len().min(MAX_ROOM_PEERS);
                out.push(count as u8);
                for pid in direct_peers.iter().take(count) {
                    out.extend_from_slice(&pid.to_be_bytes());
                }
            }
            P2pPayload::IdentityAnnounce { pub_key } => {
                out.extend_from_slice(pub_key);
            }
            P2pPayload::AudioOpus { opus_data } => {
                if opus_data.len() > 1024 {
                    return Err(ProtoError::PacketTooLarge(opus_data.len()));
                }
                out.extend_from_slice(&(opus_data.len() as u16).to_be_bytes());
                out.extend_from_slice(opus_data);
            }
            P2pPayload::AudioDtxKeepalive => {}
            P2pPayload::ChatText {
                sender_uuid,
                sender_nickname,
                msg_id,
                timestamp_ms,
                text,
            } => {
                let nick_bytes = truncate_utf8(sender_nickname, MAX_NICKNAME_LEN);
                let text_bytes = truncate_utf8(text, MAX_CHAT_TEXT_BYTES);
                out.extend_from_slice(sender_uuid);
                out.push(nick_bytes.len() as u8);
                out.extend_from_slice(nick_bytes);
                out.extend_from_slice(&msg_id.to_be_bytes());
                out.extend_from_slice(&timestamp_ms.to_be_bytes());
                out.extend_from_slice(&(text_bytes.len() as u16).to_be_bytes());
                out.extend_from_slice(text_bytes);
            }
            P2pPayload::ChatAck { msg_id } => {
                out.extend_from_slice(&msg_id.to_be_bytes());
            }
            P2pPayload::HistorySyncReq => {}
            P2pPayload::BlobOffer {
                sender_uuid,
                sender_nickname,
                blob_id,
                msg_id,
                timestamp_ms,
                kind,
                auto_download,
                filename,
                total_size,
                chunk_size,
                total_chunks,
                blake3_root,
            } => {
                let nick_bytes = truncate_utf8(sender_nickname, MAX_NICKNAME_LEN);
                let name_bytes = truncate_utf8(filename, MAX_BLOB_FILENAME_BYTES);
                out.extend_from_slice(sender_uuid);
                out.push(nick_bytes.len() as u8);
                out.extend_from_slice(nick_bytes);
                out.extend_from_slice(blob_id);
                out.extend_from_slice(&msg_id.to_be_bytes());
                out.extend_from_slice(&timestamp_ms.to_be_bytes());
                out.push(*kind);
                out.push(u8::from(*auto_download));
                out.push(name_bytes.len() as u8);
                out.extend_from_slice(name_bytes);
                out.extend_from_slice(&total_size.to_be_bytes());
                out.extend_from_slice(&chunk_size.to_be_bytes());
                out.extend_from_slice(&total_chunks.to_be_bytes());
                out.extend_from_slice(blake3_root);
            }
            P2pPayload::BlobChunkReq {
                blob_id,
                start_chunk,
                bitmask,
            } => {
                out.extend_from_slice(blob_id);
                out.extend_from_slice(&start_chunk.to_be_bytes());
                out.extend_from_slice(&bitmask.to_be_bytes());
            }
            P2pPayload::BlobChunkData {
                blob_id,
                chunk_index,
                data,
            } => {
                if data.len() > BLOB_CHUNK_SIZE {
                    return Err(ProtoError::PacketTooLarge(data.len()));
                }
                out.extend_from_slice(blob_id);
                out.extend_from_slice(&chunk_index.to_be_bytes());
                out.extend_from_slice(&(data.len() as u16).to_be_bytes());
                out.extend_from_slice(data);
            }
            P2pPayload::BlobHave { blob_id } => {
                out.extend_from_slice(blob_id);
            }
            P2pPayload::AvatarAnnounce {
                avatar_hash,
                total_size,
                total_chunks,
            } => {
                out.extend_from_slice(avatar_hash);
                out.extend_from_slice(&total_size.to_be_bytes());
                out.extend_from_slice(&total_chunks.to_be_bytes());
            }
            P2pPayload::StreamAnnounce {
                is_streaming,
                codec,
                has_audio,
                width,
                height,
                fps,
                source_title,
                encoder_backend,
            } => {
                let title_bytes = truncate_utf8(source_title, MAX_STREAM_TITLE_BYTES);
                let backend_bytes = truncate_utf8(encoder_backend, MAX_ENCODER_BACKEND_BYTES);
                out.push(u8::from(*is_streaming));
                out.push(*codec);
                out.push(u8::from(*has_audio));
                out.extend_from_slice(&width.to_be_bytes());
                out.extend_from_slice(&height.to_be_bytes());
                out.push(*fps);
                out.push(title_bytes.len() as u8);
                out.extend_from_slice(title_bytes);
                out.push(backend_bytes.len() as u8);
                out.extend_from_slice(backend_bytes);
            }
            P2pPayload::StreamSubscribe { subscribe } => {
                out.push(u8::from(*subscribe));
            }
            P2pPayload::StreamPli => {}
            P2pPayload::VideoFrameFrag {
                frame_id,
                frag_idx,
                frag_count,
                flags,
                data,
            } => {
                if data.len() > MAX_VIDEO_FRAG_BYTES {
                    return Err(ProtoError::PacketTooLarge(data.len()));
                }
                out.extend_from_slice(&frame_id.to_be_bytes());
                out.extend_from_slice(&frag_idx.to_be_bytes());
                out.extend_from_slice(&frag_count.to_be_bytes());
                out.push(*flags);
                out.extend_from_slice(&(data.len() as u16).to_be_bytes());
                out.extend_from_slice(data);
            }
            P2pPayload::StreamDecoderError {
                failed_codec,
                reason,
            } => {
                let reason_bytes = truncate_utf8(reason, MAX_STREAM_ERROR_BYTES);
                out.push(*failed_codec);
                out.push(reason_bytes.len() as u8);
                out.extend_from_slice(reason_bytes);
            }
            P2pPayload::StreamAudioOpus { opus_data } => {
                if opus_data.len() > 1024 {
                    return Err(ProtoError::PacketTooLarge(opus_data.len()));
                }
                out.extend_from_slice(&(opus_data.len() as u16).to_be_bytes());
                out.extend_from_slice(opus_data);
            }
            P2pPayload::StreamRelayCaps {
                origin_peer_id,
                flags,
            } => {
                out.extend_from_slice(&origin_peer_id.to_be_bytes());
                out.push(*flags);
            }
            P2pPayload::StreamRelayAssign {
                origin_peer_id,
                generation,
                parent_peer_id,
                children,
            } => {
                let count = children.len().min(MAX_ROOM_PEERS);
                out.extend_from_slice(&origin_peer_id.to_be_bytes());
                out.extend_from_slice(&generation.to_be_bytes());
                out.extend_from_slice(&parent_peer_id.to_be_bytes());
                out.push(count as u8);
                for pid in children.iter().take(count) {
                    out.extend_from_slice(&pid.to_be_bytes());
                }
            }
            P2pPayload::VideoRelayFrag {
                origin_peer_id,
                frame_id,
                frag_idx,
                frag_count,
                flags,
                data,
            } => {
                if data.len() > MAX_VIDEO_FRAG_BYTES {
                    return Err(ProtoError::PacketTooLarge(data.len()));
                }
                out.extend_from_slice(&origin_peer_id.to_be_bytes());
                out.extend_from_slice(&frame_id.to_be_bytes());
                out.extend_from_slice(&frag_idx.to_be_bytes());
                out.extend_from_slice(&frag_count.to_be_bytes());
                out.push(*flags);
                out.extend_from_slice(&(data.len() as u16).to_be_bytes());
                out.extend_from_slice(data);
            }
            P2pPayload::StreamAudioRelayOpus {
                origin_peer_id,
                origin_seq_num,
                opus_data,
            } => {
                if opus_data.len() > 1024 {
                    return Err(ProtoError::PacketTooLarge(opus_data.len()));
                }
                out.extend_from_slice(&origin_peer_id.to_be_bytes());
                out.extend_from_slice(&origin_seq_num.to_be_bytes());
                out.extend_from_slice(&(opus_data.len() as u16).to_be_bytes());
                out.extend_from_slice(opus_data);
            }
        }
        Ok(())
    }

    pub fn decode_body(msg_type: P2pMsgType, body: &[u8]) -> Result<Self, ProtoError> {
        match msg_type {
            P2pMsgType::PunchSyn => {
                need_bytes(body, 0, 24)?;
                let mut client_uuid = [0u8; 16];
                client_uuid.copy_from_slice(&body[0..16]);
                let timestamp_us = u64::from_be_bytes(body[16..24].try_into().unwrap());
                Ok(P2pPayload::PunchSyn {
                    client_uuid,
                    timestamp_us,
                })
            }
            P2pMsgType::PunchAck => {
                need_bytes(body, 0, 24)?;
                let mut client_uuid = [0u8; 16];
                client_uuid.copy_from_slice(&body[0..16]);
                let echo_timestamp_us = u64::from_be_bytes(body[16..24].try_into().unwrap());
                Ok(P2pPayload::PunchAck {
                    client_uuid,
                    echo_timestamp_us,
                })
            }
            P2pMsgType::Ping => {
                need_bytes(body, 0, 8)?;
                let timestamp_us = u64::from_be_bytes(body[0..8].try_into().unwrap());
                Ok(P2pPayload::Ping { timestamp_us })
            }
            P2pMsgType::Pong => {
                need_bytes(body, 0, 8)?;
                let echo_timestamp_us = u64::from_be_bytes(body[0..8].try_into().unwrap());
                Ok(P2pPayload::Pong { echo_timestamp_us })
            }
            P2pMsgType::LanHostMigrate => {
                need_bytes(body, 0, 2)?;
                let new_host_peer_id = u16::from_be_bytes([body[0], body[1]]);
                Ok(P2pPayload::LanHostMigrate { new_host_peer_id })
            }
            P2pMsgType::LanHostClaim => {
                need_bytes(body, 0, 3)?;
                let rv_port = u16::from_be_bytes([body[0], body[1]]);
                let name_len = body[2] as usize;
                if name_len > MAX_LAN_ROOM_NAME_LEN {
                    return Err(ProtoError::InvalidHeader);
                }
                need_bytes(body, 3, name_len)?;
                let room_name_raw = std::str::from_utf8(&body[3..3 + name_len])
                    .map_err(|_| ProtoError::InvalidUtf8)?;
                let room_name = sanitize_display_str(room_name_raw, MAX_LAN_ROOM_NAME_LEN);
                Ok(P2pPayload::LanHostClaim { rv_port, room_name })
            }
            P2pMsgType::MeshReachability => {
                need_bytes(body, 0, 1)?;
                let count = body[0] as usize;
                if count > MAX_ROOM_PEERS {
                    return Err(ProtoError::InvalidHeader);
                }
                need_bytes(body, 1, count * 2)?;
                let mut direct_peers = Vec::with_capacity(count);
                for i in 0..count {
                    let off = 1 + i * 2;
                    direct_peers.push(u16::from_be_bytes([body[off], body[off + 1]]));
                }
                Ok(P2pPayload::MeshReachability { direct_peers })
            }
            P2pMsgType::IdentityAnnounce => {
                need_bytes(body, 0, 32)?;
                let mut pub_key = [0u8; 32];
                pub_key.copy_from_slice(&body[0..32]);
                Ok(P2pPayload::IdentityAnnounce { pub_key })
            }
            P2pMsgType::AudioOpus => {
                need_bytes(body, 0, 2)?;
                let len = u16::from_be_bytes([body[0], body[1]]) as usize;
                if len > 1024 {
                    return Err(ProtoError::PacketTooLarge(len));
                }
                need_bytes(body, 2, len)?;
                Ok(P2pPayload::AudioOpus {
                    opus_data: body[2..2 + len].to_vec(),
                })
            }
            P2pMsgType::AudioDtxKeepalive => Ok(P2pPayload::AudioDtxKeepalive),
            P2pMsgType::ChatText => {
                let (sender_uuid, sender_nickname, off) = decode_sender_meta(body)?;
                need_bytes(body, off, 18)?;
                let msg_id = u64::from_be_bytes(body[off..off + 8].try_into().unwrap());
                let timestamp_ms = u64::from_be_bytes(body[off + 8..off + 16].try_into().unwrap());
                let len = u16::from_be_bytes([body[off + 16], body[off + 17]]) as usize;
                if len > MAX_CHAT_TEXT_BYTES {
                    return Err(ProtoError::PacketTooLarge(len));
                }
                need_bytes(body, off + 18, len)?;
                let text = std::str::from_utf8(&body[off + 18..off + 18 + len])
                    .map_err(|_| ProtoError::InvalidUtf8)?
                    .to_string();
                Ok(P2pPayload::ChatText {
                    sender_uuid,
                    sender_nickname,
                    msg_id,
                    timestamp_ms,
                    text,
                })
            }
            P2pMsgType::ChatAck => {
                need_bytes(body, 0, 8)?;
                let msg_id = u64::from_be_bytes(body[0..8].try_into().unwrap());
                Ok(P2pPayload::ChatAck { msg_id })
            }
            P2pMsgType::HistorySyncReq => Ok(P2pPayload::HistorySyncReq),
            P2pMsgType::BlobOffer => {
                let (sender_uuid, sender_nickname, off) = decode_sender_meta(body)?;
                need_bytes(body, off, 35)?;
                let mut blob_id = [0u8; 16];
                blob_id.copy_from_slice(&body[off..off + 16]);
                let msg_id = u64::from_be_bytes(body[off + 16..off + 24].try_into().unwrap());
                let timestamp_ms = u64::from_be_bytes(body[off + 24..off + 32].try_into().unwrap());
                let kind = body[off + 32];
                let auto_download = body[off + 33] != 0;
                let name_len = body[off + 34] as usize;
                if name_len > MAX_BLOB_FILENAME_BYTES {
                    return Err(ProtoError::PacketTooLarge(name_len));
                }
                need_bytes(body, off + 35, name_len + 46)?;
                let name_end = off + 35 + name_len;
                let filename = std::str::from_utf8(&body[off + 35..name_end])
                    .map_err(|_| ProtoError::InvalidUtf8)?
                    .to_string();
                let total_size =
                    u64::from_be_bytes(body[name_end..name_end + 8].try_into().unwrap());
                let chunk_size =
                    u16::from_be_bytes(body[name_end + 8..name_end + 10].try_into().unwrap());
                let total_chunks =
                    u32::from_be_bytes(body[name_end + 10..name_end + 14].try_into().unwrap());
                let mut blake3_root = [0u8; 32];
                blake3_root.copy_from_slice(&body[name_end + 14..name_end + 46]);
                Ok(P2pPayload::BlobOffer {
                    sender_uuid,
                    sender_nickname,
                    blob_id,
                    msg_id,
                    timestamp_ms,
                    kind,
                    auto_download,
                    filename,
                    total_size,
                    chunk_size,
                    total_chunks,
                    blake3_root,
                })
            }
            P2pMsgType::BlobChunkReq => {
                need_bytes(body, 0, 28)?;
                let mut blob_id = [0u8; 16];
                blob_id.copy_from_slice(&body[0..16]);
                let start_chunk = u32::from_be_bytes(body[16..20].try_into().unwrap());
                let bitmask = u64::from_be_bytes(body[20..28].try_into().unwrap());
                Ok(P2pPayload::BlobChunkReq {
                    blob_id,
                    start_chunk,
                    bitmask,
                })
            }
            P2pMsgType::BlobChunkData => {
                need_bytes(body, 0, 22)?;
                let mut blob_id = [0u8; 16];
                blob_id.copy_from_slice(&body[0..16]);
                let chunk_index = u32::from_be_bytes(body[16..20].try_into().unwrap());
                let len = u16::from_be_bytes([body[20], body[21]]) as usize;
                if len > BLOB_CHUNK_SIZE {
                    return Err(ProtoError::PacketTooLarge(len));
                }
                need_bytes(body, 22, len)?;
                Ok(P2pPayload::BlobChunkData {
                    blob_id,
                    chunk_index,
                    data: body[22..22 + len].to_vec(),
                })
            }
            P2pMsgType::BlobHave => {
                need_bytes(body, 0, 16)?;
                let mut blob_id = [0u8; 16];
                blob_id.copy_from_slice(&body[0..16]);
                Ok(P2pPayload::BlobHave { blob_id })
            }
            P2pMsgType::AvatarAnnounce => {
                need_bytes(body, 0, 38)?;
                let mut avatar_hash = [0u8; 32];
                avatar_hash.copy_from_slice(&body[0..32]);
                let total_size = u32::from_be_bytes(body[32..36].try_into().unwrap());
                let total_chunks = u16::from_be_bytes([body[36], body[37]]);
                Ok(P2pPayload::AvatarAnnounce {
                    avatar_hash,
                    total_size,
                    total_chunks,
                })
            }
            P2pMsgType::StreamAnnounce => {
                need_bytes(body, 0, 9)?;
                let is_streaming = body[0] != 0;
                let codec = body[1];
                let has_audio = body[2] != 0;
                let width = u16::from_be_bytes([body[3], body[4]]);
                let height = u16::from_be_bytes([body[5], body[6]]);
                let fps = body[7];
                let title_len = body[8] as usize;
                if title_len > MAX_STREAM_TITLE_BYTES {
                    return Err(ProtoError::PacketTooLarge(title_len));
                }
                need_bytes(body, 9, title_len + 1)?;
                let title_end = 9 + title_len;
                let source_title_raw = std::str::from_utf8(&body[9..title_end])
                    .map_err(|_| ProtoError::InvalidUtf8)?;
                let source_title = sanitize_display_str(source_title_raw, MAX_STREAM_TITLE_BYTES);
                let backend_len = body[title_end] as usize;
                if backend_len > MAX_ENCODER_BACKEND_BYTES {
                    return Err(ProtoError::PacketTooLarge(backend_len));
                }
                let backend_start = title_end + 1;
                need_bytes(body, backend_start, backend_len)?;
                let encoder_backend_raw =
                    std::str::from_utf8(&body[backend_start..backend_start + backend_len])
                        .map_err(|_| ProtoError::InvalidUtf8)?;
                let encoder_backend =
                    sanitize_display_str(encoder_backend_raw, MAX_ENCODER_BACKEND_BYTES);
                Ok(P2pPayload::StreamAnnounce {
                    is_streaming,
                    codec,
                    has_audio,
                    width,
                    height,
                    fps,
                    source_title,
                    encoder_backend,
                })
            }
            P2pMsgType::StreamSubscribe => {
                need_bytes(body, 0, 1)?;
                Ok(P2pPayload::StreamSubscribe {
                    subscribe: body[0] != 0,
                })
            }
            P2pMsgType::StreamPli => Ok(P2pPayload::StreamPli),
            P2pMsgType::VideoFrameFrag => {
                need_bytes(body, 0, 11)?;
                let frame_id = u32::from_be_bytes(body[0..4].try_into().unwrap());
                let frag_idx = u16::from_be_bytes(body[4..6].try_into().unwrap());
                let frag_count = u16::from_be_bytes(body[6..8].try_into().unwrap());
                let flags = body[8];
                let data_len = u16::from_be_bytes([body[9], body[10]]) as usize;
                if data_len > MAX_VIDEO_FRAG_BYTES {
                    return Err(ProtoError::PacketTooLarge(data_len));
                }
                need_bytes(body, 11, data_len)?;
                Ok(P2pPayload::VideoFrameFrag {
                    frame_id,
                    frag_idx,
                    frag_count,
                    flags,
                    data: body[11..11 + data_len].to_vec(),
                })
            }
            P2pMsgType::StreamDecoderError => {
                need_bytes(body, 0, 2)?;
                let failed_codec = body[0];
                let reason_len = body[1] as usize;
                if reason_len > MAX_STREAM_ERROR_BYTES {
                    return Err(ProtoError::PacketTooLarge(reason_len));
                }
                need_bytes(body, 2, reason_len)?;
                let reason_raw = std::str::from_utf8(&body[2..2 + reason_len])
                    .map_err(|_| ProtoError::InvalidUtf8)?;
                let reason = sanitize_display_str(reason_raw, MAX_STREAM_ERROR_BYTES);
                Ok(P2pPayload::StreamDecoderError {
                    failed_codec,
                    reason,
                })
            }
            P2pMsgType::StreamAudioOpus => {
                need_bytes(body, 0, 2)?;
                let len = u16::from_be_bytes([body[0], body[1]]) as usize;
                if len > 1024 {
                    return Err(ProtoError::PacketTooLarge(len));
                }
                need_bytes(body, 2, len)?;
                Ok(P2pPayload::StreamAudioOpus {
                    opus_data: body[2..2 + len].to_vec(),
                })
            }
            P2pMsgType::StreamRelayCaps => {
                need_bytes(body, 0, 3)?;
                let origin_peer_id = u16::from_be_bytes([body[0], body[1]]);
                let flags = body[2];
                Ok(P2pPayload::StreamRelayCaps {
                    origin_peer_id,
                    flags,
                })
            }
            P2pMsgType::StreamRelayAssign => {
                need_bytes(body, 0, 9)?;
                let origin_peer_id = u16::from_be_bytes([body[0], body[1]]);
                let generation = u32::from_be_bytes(body[2..6].try_into().unwrap());
                let parent_peer_id = u16::from_be_bytes([body[6], body[7]]);
                let count = body[8] as usize;
                if count > MAX_ROOM_PEERS {
                    return Err(ProtoError::InvalidHeader);
                }
                need_bytes(body, 9, count * 2)?;
                let mut children = Vec::with_capacity(count);
                for i in 0..count {
                    let off = 9 + i * 2;
                    children.push(u16::from_be_bytes([body[off], body[off + 1]]));
                }
                Ok(P2pPayload::StreamRelayAssign {
                    origin_peer_id,
                    generation,
                    parent_peer_id,
                    children,
                })
            }
            P2pMsgType::VideoRelayFrag => {
                need_bytes(body, 0, 13)?;
                let origin_peer_id = u16::from_be_bytes([body[0], body[1]]);
                let frame_id = u32::from_be_bytes(body[2..6].try_into().unwrap());
                let frag_idx = u16::from_be_bytes(body[6..8].try_into().unwrap());
                let frag_count = u16::from_be_bytes(body[8..10].try_into().unwrap());
                let flags = body[10];
                let data_len = u16::from_be_bytes([body[11], body[12]]) as usize;
                if data_len > MAX_VIDEO_FRAG_BYTES {
                    return Err(ProtoError::PacketTooLarge(data_len));
                }
                need_bytes(body, 13, data_len)?;
                Ok(P2pPayload::VideoRelayFrag {
                    origin_peer_id,
                    frame_id,
                    frag_idx,
                    frag_count,
                    flags,
                    data: body[13..13 + data_len].to_vec(),
                })
            }
            P2pMsgType::StreamAudioRelayOpus => {
                need_bytes(body, 0, 12)?;
                let origin_peer_id = u16::from_be_bytes([body[0], body[1]]);
                let origin_seq_num = u64::from_be_bytes(body[2..10].try_into().unwrap());
                let len = u16::from_be_bytes([body[10], body[11]]) as usize;
                if len > 1024 {
                    return Err(ProtoError::PacketTooLarge(len));
                }
                need_bytes(body, 12, len)?;
                Ok(P2pPayload::StreamAudioRelayOpus {
                    origin_peer_id,
                    origin_seq_num,
                    opus_data: body[12..12 + len].to_vec(),
                })
            }
        }
    }
}

#[inline]
pub(crate) fn need_bytes(buf: &[u8], offset: usize, count: usize) -> Result<(), ProtoError> {
    let end = offset.checked_add(count).ok_or(ProtoError::InvalidHeader)?;
    if buf.len() < end {
        Err(ProtoError::PacketTooShort {
            expected: end,
            actual: buf.len(),
        })
    } else {
        Ok(())
    }
}

fn decode_sender_meta(body: &[u8]) -> Result<(ClientUuid, String, usize), ProtoError> {
    need_bytes(body, 0, 17)?;
    let mut sender_uuid = [0u8; 16];
    sender_uuid.copy_from_slice(&body[0..16]);
    let nick_len = body[16] as usize;
    if nick_len > MAX_NICKNAME_LEN {
        return Err(ProtoError::InvalidHeader);
    }
    need_bytes(body, 17, nick_len)?;
    let sender_nickname_raw =
        std::str::from_utf8(&body[17..17 + nick_len]).map_err(|_| ProtoError::InvalidUtf8)?;
    let sender_nickname = sanitize_display_str(sender_nickname_raw, MAX_NICKNAME_LEN);
    Ok((sender_uuid, sender_nickname, 17 + nick_len))
}

pub fn sanitize_display_str(raw: &str, max_bytes: usize) -> String {
    let filtered: String = raw
        .chars()
        .filter(|&c| {
            !c.is_control()
                && !matches!(
                    c,
                    '\u{202A}'..='\u{202E}'
                        | '\u{2066}'..='\u{2069}'
                        | '\u{200E}'
                        | '\u{200F}'
                        | '\u{FEFF}'
                )
        })
        .collect();
    let trimmed = filtered.trim();
    let end = truncate_utf8(trimmed, max_bytes).len();
    trimmed[..end].to_string()
}

pub(crate) fn truncate_utf8(s: &str, max_bytes: usize) -> &[u8] {
    if s.len() <= max_bytes {
        return s.as_bytes();
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s.as_bytes()[..end]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{Ipv4Addr, SocketAddrV4};

    #[test]
    fn test_signaling_packets_roundtrip() {
        let reg = SignalingPacket::C2sRegister {
            room_id: [0x11; 16],
            client_uuid: [0x22; 16],
            nickname: "SwiftFalcon-742".to_string(),
            lan_addrs: vec![SocketAddrV4::new(Ipv4Addr::new(192, 168, 1, 50), 54321)],
        };
        let encoded = reg.encode().unwrap();
        let decoded = SignalingPacket::decode(&encoded).unwrap();
        assert_eq!(reg, decoded);

        let state = SignalingPacket::S2cRoomState {
            assigned_peer_id: 2,
            peers: vec![PeerRecord {
                peer_id: 1,
                client_uuid: [0xAA; 16],
                public_addr: "203.0.113.10:61000".parse().unwrap(),
                lan_addrs: vec!["10.0.0.15:61000".parse().unwrap()],
                nickname: "AlphaWolf-101".to_string(),
            }],
        };
        let encoded_state = state.encode().unwrap();
        let decoded_state = SignalingPacket::decode(&encoded_state).unwrap();
        assert_eq!(state, decoded_state);
    }

    #[test]
    fn test_p2p_chat_and_blob_packets_roundtrip_and_cipher() {
        use crate::crypto::RoomCipher;

        let cipher = RoomCipher::from_secret(&[0x42; 32]);
        let room_prefix = [0xAA, 0xBB, 0xCC, 0xDD];
        let author_uuid: ClientUuid = [0x33; 16];
        let author_nick = "SwiftFalconVeryLongNicknameExceeding32Bytes".to_string();

        let long_text = "Привет мир! ".repeat(120);
        let chat_text = P2pPayload::ChatText {
            sender_uuid: author_uuid,
            sender_nickname: author_nick.clone(),
            msg_id: 9001,
            timestamp_ms: 1_700_000_001_234,
            text: long_text.clone(),
        };

        let mut packets = vec![
            (1u64, P2pPayload::ChatAck { msg_id: 9001 }),
            (2, P2pPayload::HistorySyncReq),
            (
                3,
                P2pPayload::BlobOffer {
                    sender_uuid: author_uuid,
                    sender_nickname: author_nick.clone(),
                    blob_id: [0x11; 16],
                    msg_id: 9002,
                    timestamp_ms: 1_700_000_002_000,
                    kind: 1,
                    auto_download: true,
                    filename: "screenshot_very_long_".repeat(10) + ".png",
                    total_size: 120_000,
                    chunk_size: BLOB_CHUNK_SIZE as u16,
                    total_chunks: 118,
                    blake3_root: [0x99; 32],
                },
            ),
            (
                4,
                P2pPayload::BlobChunkReq {
                    blob_id: [0x11; 16],
                    start_chunk: 64,
                    bitmask: 0xFFFF_0000_0000_000F,
                },
            ),
            (
                5,
                P2pPayload::BlobChunkData {
                    blob_id: [0x11; 16],
                    chunk_index: 64,
                    data: vec![0x5Au8; BLOB_CHUNK_SIZE],
                },
            ),
            (
                6,
                P2pPayload::BlobHave {
                    blob_id: [0x11; 16],
                },
            ),
            (
                7,
                P2pPayload::AvatarAnnounce {
                    avatar_hash: [0x7E; 32],
                    total_size: 8_420,
                    total_chunks: 9,
                },
            ),
            (
                8,
                P2pPayload::AvatarAnnounce {
                    avatar_hash: [0u8; 32],
                    total_size: 0,
                    total_chunks: 0,
                },
            ),
        ];
        packets.insert(0, (0, chat_text));

        for (seq, payload) in packets {
            let mut body = Vec::new();
            payload.encode_body(&mut body).unwrap();
            let decoded_body = P2pPayload::decode_body(payload.msg_type(), &body).unwrap();

            match (&payload, &decoded_body) {
                (
                    P2pPayload::ChatText {
                        sender_uuid,
                        msg_id,
                        timestamp_ms,
                        ..
                    },
                    P2pPayload::ChatText {
                        sender_uuid: d_uuid,
                        sender_nickname: d_nick,
                        msg_id: d_id,
                        timestamp_ms: d_ts,
                        text: d_text,
                    },
                ) => {
                    assert_eq!(sender_uuid, d_uuid);
                    assert!(d_nick.len() <= MAX_NICKNAME_LEN);
                    assert!(author_nick.starts_with(d_nick));
                    assert_eq!(msg_id, d_id);
                    assert_eq!(timestamp_ms, d_ts);
                    assert!(d_text.len() <= MAX_CHAT_TEXT_BYTES);
                    assert!(long_text.starts_with(d_text));
                }
                (
                    P2pPayload::BlobOffer {
                        sender_uuid,
                        filename,
                        ..
                    },
                    P2pPayload::BlobOffer {
                        sender_uuid: d_uuid,
                        sender_nickname: d_nick,
                        filename: d_name,
                        ..
                    },
                ) => {
                    assert_eq!(sender_uuid, d_uuid);
                    assert!(d_nick.len() <= MAX_NICKNAME_LEN);
                    assert!(author_nick.starts_with(d_nick));
                    assert!(d_name.len() <= MAX_BLOB_FILENAME_BYTES);
                    assert!(filename.starts_with(d_name));
                }
                _ => assert_eq!(payload, decoded_body),
            }

            let header = P2pHeader {
                msg_type: payload.msg_type(),
                room_prefix,
                sender_peer_id: 1,
                seq_num: seq,
            };
            let mut sealed = Vec::with_capacity(MAX_UDP_PAYLOAD);
            cipher.seal_packet(&header, &payload, &mut sealed).unwrap();
            assert!(sealed.len() <= MAX_UDP_PAYLOAD);
            let (hdr, opened_payload) = cipher.open_packet(&mut sealed).unwrap();
            assert_eq!(hdr.msg_type, payload.msg_type());
            assert_eq!(hdr.seq_num, seq);
            assert_eq!(opened_payload, decoded_body);
        }
    }

    #[test]
    fn test_p2p_stream_and_video_packets_roundtrip_and_cipher() {
        use crate::crypto::RoomCipher;

        let cipher = RoomCipher::from_secret(&[0x77; 32]);
        let room_prefix = [0x12, 0x34, 0x56, 0x78];

        let packets = vec![
            (
                10u64,
                P2pPayload::StreamAnnounce {
                    is_streaming: true,
                    codec: 1,
                    has_audio: true,
                    width: 1920,
                    height: 1080,
                    fps: 60,
                    source_title: "Counter-Strike 2 (Matchmaking Live) ".repeat(3),
                    encoder_backend: "NVIDIA NVENC".to_string(),
                },
            ),
            (11, P2pPayload::StreamSubscribe { subscribe: true }),
            (12, P2pPayload::StreamPli),
            (
                13,
                P2pPayload::VideoFrameFrag {
                    frame_id: 42,
                    frag_idx: 2,
                    frag_count: 6,
                    flags: VIDEO_FLAG_KEYFRAME | VIDEO_FLAG_XOR_FEC,
                    data: vec![0xAB; MAX_VIDEO_FRAG_BYTES],
                },
            ),
            (
                14,
                P2pPayload::StreamDecoderError {
                    failed_codec: 1,
                    reason: "HEVC hardware decoder unavailable on viewer ".repeat(3),
                },
            ),
            (
                15,
                P2pPayload::StreamAudioOpus {
                    opus_data: vec![0x55; 96],
                },
            ),
        ];

        for (seq, payload) in packets {
            let mut body = Vec::new();
            payload.encode_body(&mut body).unwrap();
            let decoded_body = P2pPayload::decode_body(payload.msg_type(), &body).unwrap();

            match (&payload, &decoded_body) {
                (
                    P2pPayload::StreamAnnounce {
                        codec,
                        has_audio,
                        source_title,
                        encoder_backend,
                        ..
                    },
                    P2pPayload::StreamAnnounce {
                        codec: d_codec,
                        has_audio: d_audio,
                        source_title: d_title,
                        encoder_backend: d_backend,
                        ..
                    },
                ) => {
                    assert_eq!(codec, d_codec);
                    assert_eq!(has_audio, d_audio);
                    assert!(d_title.len() <= MAX_STREAM_TITLE_BYTES);
                    assert!(source_title.starts_with(d_title));
                    assert!(d_backend.len() <= MAX_ENCODER_BACKEND_BYTES);
                    assert!(encoder_backend.starts_with(d_backend));
                }
                (
                    P2pPayload::StreamDecoderError {
                        failed_codec,
                        reason,
                    },
                    P2pPayload::StreamDecoderError {
                        failed_codec: d_codec,
                        reason: d_reason,
                    },
                ) => {
                    assert_eq!(failed_codec, d_codec);
                    assert!(d_reason.len() <= MAX_STREAM_ERROR_BYTES);
                    assert!(reason.starts_with(d_reason));
                }
                _ => assert_eq!(payload, decoded_body),
            }

            let header = P2pHeader {
                msg_type: payload.msg_type(),
                room_prefix,
                sender_peer_id: 2,
                seq_num: seq,
            };
            let mut sealed = Vec::with_capacity(MAX_UDP_PAYLOAD);
            cipher.seal_packet(&header, &payload, &mut sealed).unwrap();
            assert!(sealed.len() <= MAX_UDP_PAYLOAD);
            let (hdr, opened) = cipher.open_packet(&mut sealed).unwrap();
            assert_eq!(hdr.msg_type, payload.msg_type());
            assert_eq!(opened, decoded_body);
        }
    }

    #[test]
    fn test_relay_datagram_roundtrip_rewrite_and_bounds() {
        let secret = [0x22u8; 32];
        let cipher = crate::crypto::RoomCipher::from_secret(&secret);
        let room_id = [0xABu8; 16];
        let room_prefix = [0xAB, 0xAB, 0xAB, 0xAB];
        let hdr = P2pHeader {
            msg_type: P2pMsgType::AudioOpus,
            room_prefix,
            sender_peer_id: 1,
            seq_num: 42,
        };
        let payload = P2pPayload::AudioOpus {
            opus_data: vec![1, 2, 3, 4, 5],
        };
        let mut inner = Vec::new();
        cipher.seal_packet(&hdr, &payload, &mut inner).unwrap();

        let mut wire = Vec::new();
        encode_relay_datagram_into(&room_id, 7, &inner, &mut wire).unwrap();
        assert!(is_relay_datagram(&wire));

        let (parsed_room, target_pid, parsed_inner) = parse_relay_header(&wire).unwrap();
        assert_eq!(parsed_room, room_id);
        assert_eq!(target_pid, 7);
        assert_eq!(parsed_inner, inner.as_slice());

        rewrite_relay_peer_id(&mut wire, 1);
        let (parsed_room2, sender_pid, _) = parse_relay_header(&wire).unwrap();
        assert_eq!(parsed_room2, room_id);
        assert_eq!(sender_pid, 1);

        let oversized = vec![0u8; MAX_UDP_PAYLOAD + 1];
        assert!(matches!(
            encode_relay_datagram_into(&room_id, 2, &oversized, &mut wire),
            Err(ProtoError::PacketTooLarge(_))
        ));
    }

    #[test]
    fn test_lan_discovery_packets_and_host_migration_roundtrip() {
        let announce = LanDiscoveryPacket::Announce {
            room_id: [0x33; 16],
            secret: [0x44; 32],
            rv_port: 3478,
            peer_count: 3,
            max_peers: 10,
            room_name: "CS2 LAN Stack".to_string(),
            host_nickname: "Aliver".to_string(),
        };
        let encoded = announce.encode().unwrap();
        assert_eq!(LanDiscoveryPacket::decode(&encoded).unwrap(), announce);

        let bye = LanDiscoveryPacket::Goodbye {
            room_id: [0x33; 16],
            rv_port: 3478,
        };
        let bye_bytes = bye.encode().unwrap();
        assert_eq!(LanDiscoveryPacket::decode(&bye_bytes).unwrap(), bye);

        let cipher = crate::crypto::RoomCipher::from_secret(&[0x55; 32]);
        for (i, payload) in [
            P2pPayload::LanHostMigrate {
                new_host_peer_id: 2,
            },
            P2pPayload::LanHostClaim {
                rv_port: 44123,
                room_name: "CS2 LAN Stack".to_string(),
            },
        ]
        .into_iter()
        .enumerate()
        {
            let hdr = P2pHeader {
                msg_type: payload.msg_type(),
                room_prefix: [0x33; 4],
                sender_peer_id: 1,
                seq_num: (i + 1) as u64,
            };
            let mut sealed = Vec::new();
            cipher.seal_packet(&hdr, &payload, &mut sealed).unwrap();
            let (dec_hdr, dec_payload) = cipher.open_packet(&mut sealed).unwrap();
            assert_eq!(dec_hdr.msg_type, payload.msg_type());
            assert_eq!(dec_payload, payload);
        }
    }

    #[test]
    fn test_peer_relay_envelope_mesh_reachability_and_server_policy() {
        let secret = [0x99u8; 32];
        let cipher = crate::crypto::RoomCipher::from_secret(&secret);
        let room_id = [0xCDu8; 16];
        let room_prefix = [0xCD; 4];

        let reach = P2pPayload::MeshReachability {
            direct_peers: vec![1, 3, 5],
        };
        let hdr = P2pHeader {
            msg_type: reach.msg_type(),
            room_prefix,
            sender_peer_id: 2,
            seq_num: 17,
        };
        let mut inner = Vec::new();
        cipher.seal_packet(&hdr, &reach, &mut inner).unwrap();

        let mut wire = Vec::new();
        encode_peer_relay_datagram_into(&room_id, 5, &inner, &mut wire).unwrap();
        assert!(is_peer_relay_datagram(&wire));
        assert!(!is_relay_datagram(&wire));

        let (parsed_room, target_pid, parsed_inner) = parse_peer_relay_header(&wire).unwrap();
        assert_eq!(parsed_room, room_id);
        assert_eq!(target_pid, 5);
        assert_eq!(parsed_inner, inner.as_slice());

        rewrite_relay_peer_id(&mut wire, 2);
        let (_, sender_pid, parsed_inner2) = parse_peer_relay_header(&wire).unwrap();
        assert_eq!(sender_pid, 2);

        let mut copy = parsed_inner2.to_vec();
        let (dec_hdr, dec_payload) = cipher.open_packet(&mut copy).unwrap();
        assert_eq!(dec_hdr, hdr);
        assert_eq!(dec_payload, reach);

        assert!(P2pMsgType::AudioOpus.is_server_relay_allowed());
        assert!(P2pMsgType::ChatText.is_server_relay_allowed());
        assert!(P2pMsgType::MeshReachability.is_server_relay_allowed());
        assert!(P2pMsgType::IdentityAnnounce.is_server_relay_allowed());

        let id_payload = P2pPayload::IdentityAnnounce {
            pub_key: [0x5A; 32],
        };
        let mut id_wire = Vec::new();
        id_payload.encode_body(&mut id_wire).unwrap();
        assert_eq!(
            P2pPayload::decode_body(P2pMsgType::IdentityAnnounce, &id_wire).unwrap(),
            id_payload
        );
        assert!(!P2pMsgType::VideoFrameFrag.is_server_relay_allowed());
        assert!(!P2pMsgType::StreamAudioOpus.is_server_relay_allowed());
        assert!(!P2pMsgType::StreamSubscribe.is_server_relay_allowed());
        assert!(!P2pMsgType::StreamPli.is_server_relay_allowed());
        assert!(!P2pMsgType::StreamDecoderError.is_server_relay_allowed());
        assert!(!P2pMsgType::BlobOffer.is_server_relay_allowed());
        assert!(!P2pMsgType::BlobChunkReq.is_server_relay_allowed());
        assert!(!P2pMsgType::BlobChunkData.is_server_relay_allowed());
        assert!(!P2pMsgType::BlobHave.is_server_relay_allowed());
    }

    #[test]
    fn test_hardening_sanitize_bounds_and_redaction() {
        assert_eq!(
            sanitize_display_str(" \u{202E}Al\x07ice\u{200F}\u{FEFF} ", 32),
            "Alice"
        );
        assert_eq!(sanitize_display_str("Алиса", 5), "Ал");

        let reg = SignalingPacket::C2sRegister {
            room_id: [0x11; 16],
            client_uuid: [0x22; 16],
            nickname: " \u{202E}Bob\n ".to_string(),
            lan_addrs: Vec::new(),
        };
        let encoded = reg.encode().unwrap();
        match SignalingPacket::decode(&encoded).unwrap() {
            SignalingPacket::C2sRegister { nickname, .. } => assert_eq!(nickname, "Bob"),
            other => panic!("unexpected packet: {other:?}"),
        }

        let oversized = vec![0u8; MAX_UDP_PAYLOAD + 1];
        assert!(matches!(
            SignalingPacket::decode(&oversized),
            Err(ProtoError::PacketTooLarge(_))
        ));
        assert!(matches!(
            LanDiscoveryPacket::decode(&oversized),
            Err(ProtoError::PacketTooLarge(_))
        ));

        let mut opus_body = Vec::new();
        opus_body.extend_from_slice(&(1025u16).to_be_bytes());
        opus_body.resize(2 + 1025, 0xAA);
        assert!(matches!(
            P2pPayload::decode_body(P2pMsgType::AudioOpus, &opus_body),
            Err(ProtoError::PacketTooLarge(1025))
        ));

        assert!(matches!(
            need_bytes(&[0u8; 4], usize::MAX, 1),
            Err(ProtoError::InvalidHeader)
        ));

        let announce = LanDiscoveryPacket::Announce {
            room_id: [0x33; 16],
            secret: [0xAB; 32],
            rv_port: 3478,
            peer_count: 1,
            max_peers: 10,
            room_name: "LAN".to_string(),
            host_nickname: "Host".to_string(),
        };
        let dbg = format!("{announce:?}");
        assert!(dbg.contains("[REDACTED]"));
        assert!(!dbg.contains("171"));
    }

    #[test]
    fn test_spake2_p2p_packets_roundtrip() {
        let reply = Spake2Packet::HostReply {
            code: 482_910,
            spake2_msg_b: vec![0x22; 33],
            nonce: [0x11; 12],
            encrypted_invite: vec![0x33; 64],
        };
        let encoded = reply.encode().unwrap();
        assert!(is_spake2_datagram(&encoded));
        assert!(!is_relay_datagram(&encoded));
        assert!(!is_peer_relay_datagram(&encoded));
        assert_eq!(Spake2Packet::decode(&encoded).unwrap(), reply);

        let retry = Spake2Packet::JoinerRetry {
            code: 482_910,
            spake2_msg_a: vec![0x44; 33],
        };
        let retry_bytes = retry.encode().unwrap();
        assert!(is_spake2_datagram(&retry_bytes));
        assert_eq!(Spake2Packet::decode(&retry_bytes).unwrap(), retry);

        assert!(Spake2Packet::JoinerRetry {
            code: 1_000_000,
            spake2_msg_a: vec![0x44; 33],
        }
        .encode()
        .is_err());

        let locked_announce = LanDiscoveryPacket::AnnounceLocked {
            announce_id: [0x5A; 16],
            rv_port: 3478,
            auth_port: 49152,
            peer_count: 3,
            max_peers: 10,
            room_name: "Private WiFi Squad".to_string(),
            host_nickname: "Alice".to_string(),
        };
        let locked_bytes = locked_announce.encode().unwrap();
        assert_eq!(
            LanDiscoveryPacket::decode(&locked_bytes).unwrap(),
            locked_announce
        );

        let lan_req = Spake2Packet::LanAuthReq {
            announce_id: [0x5A; 16],
            attempt_id: 987_654_321,
            spake2_msg_a: vec![0x71; 33],
        };
        let lan_req_bytes = lan_req.encode().unwrap();
        assert!(is_spake2_datagram(&lan_req_bytes));
        assert_eq!(Spake2Packet::decode(&lan_req_bytes).unwrap(), lan_req);

        let lan_reply_ok = Spake2Packet::LanAuthReply {
            announce_id: [0x5A; 16],
            attempt_id: 987_654_321,
            status: LAN_AUTH_STATUS_OK,
            spake2_msg_b: vec![0x82; 33],
            nonce: [0x12; 12],
            encrypted_invite: vec![0x99; 64],
        };
        let lan_reply_ok_bytes = lan_reply_ok.encode().unwrap();
        assert!(is_spake2_datagram(&lan_reply_ok_bytes));
        assert_eq!(
            Spake2Packet::decode(&lan_reply_ok_bytes).unwrap(),
            lan_reply_ok
        );

        let lan_reply_rl = Spake2Packet::LanAuthReply {
            announce_id: [0x5A; 16],
            attempt_id: 987_654_321,
            status: LAN_AUTH_STATUS_RATE_LIMITED,
            spake2_msg_b: Vec::new(),
            nonce: [0u8; 12],
            encrypted_invite: Vec::new(),
        };
        let lan_reply_rl_bytes = lan_reply_rl.encode().unwrap();
        assert!(is_spake2_datagram(&lan_reply_rl_bytes));
        assert_eq!(
            Spake2Packet::decode(&lan_reply_rl_bytes).unwrap(),
            lan_reply_rl
        );
    }

    #[test]
    fn test_stream_relay_packets_roundtrip_bounds_and_server_policy() {
        use crate::crypto::RoomCipher;

        let cipher = RoomCipher::from_secret(&[0x61; 32]);
        let room_prefix = [0x91, 0x82, 0x73, 0x64];

        let payloads = vec![
            P2pPayload::StreamRelayCaps {
                origin_peer_id: 1,
                flags: STREAM_RELAY_FLAG_SUPPORTED | STREAM_RELAY_FLAG_CAN_RELAY,
            },
            P2pPayload::StreamRelayAssign {
                origin_peer_id: 1,
                generation: 7,
                parent_peer_id: 2,
                children: vec![4, 5],
            },
            P2pPayload::VideoRelayFrag {
                origin_peer_id: 1,
                frame_id: 1024,
                frag_idx: 3,
                frag_count: 20,
                flags: VIDEO_FLAG_KEYFRAME | VIDEO_FLAG_XOR_FEC,
                data: vec![0xCD; MAX_VIDEO_FRAG_BYTES],
            },
            P2pPayload::StreamAudioRelayOpus {
                origin_peer_id: 1,
                origin_seq_num: 9_876_543,
                opus_data: vec![0x3E; 160],
            },
        ];

        for (idx, payload) in payloads.into_iter().enumerate() {
            let msg_type = payload.msg_type();
            assert!(!msg_type.is_server_relay_allowed());

            let hdr = P2pHeader {
                msg_type,
                room_prefix,
                sender_peer_id: 2,
                seq_num: (idx as u64) + 1,
            };
            let mut sealed = Vec::with_capacity(MAX_UDP_PAYLOAD);
            cipher.seal_packet(&hdr, &payload, &mut sealed).unwrap();
            assert!(sealed.len() <= MAX_UDP_PAYLOAD);

            let (dec_hdr, dec_payload) = cipher.open_packet(&mut sealed).unwrap();
            assert_eq!(dec_hdr, hdr);
            assert_eq!(dec_payload, payload);
        }

        // Unknown opcodes must still fail cleanly with UnknownOpcode.
        assert!(matches!(
            P2pMsgType::from_u8(0x5F),
            Err(ProtoError::UnknownOpcode(0x5F))
        ));

        // Oversized child count in StreamRelayAssign rejected.
        let mut bad_assign = vec![0u8; 9 + (MAX_ROOM_PEERS + 1) * 2];
        bad_assign[8] = (MAX_ROOM_PEERS + 1) as u8;
        assert!(matches!(
            P2pPayload::decode_body(P2pMsgType::StreamRelayAssign, &bad_assign),
            Err(ProtoError::InvalidHeader)
        ));

        // Truncated VideoRelayFrag rejected.
        assert!(matches!(
            P2pPayload::decode_body(P2pMsgType::VideoRelayFrag, &[0u8; 8]),
            Err(ProtoError::PacketTooShort { .. })
        ));
    }
}
