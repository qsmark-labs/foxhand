use proptest::prelude::*;

use super::*;

/// Gives the bytes in pieces, the way a network does.
struct Pieces<'a>(&'a [u8], usize);

impl Read for Pieces<'_> {
    fn read(&mut self, part: &mut [u8]) -> io::Result<usize> {
        let size = self.1.min(part.len()).min(self.0.len());
        let (now, later) = self.0.split_at(size);
        part[..size].copy_from_slice(now);
        self.0 = later;
        Ok(size)
    }
}

proptest! {
    #[test]
    fn a_request_arrives_whole_in_any_pieces(body in "[ -~]{0,2000}", piece in 1..1500_usize) {
        let head = "POST /secret/do HTTP/1.1\r\nHost: localhost\r\nSec-WebSocket-Key: aGVsbG8=";
        let text = format!("{head}\r\ncontent-length: {}\r\n\r\n{body}", body.len());
        let request = Request::read(Pieces(text.as_bytes(), piece))?;
        prop_assert_eq!(request.method, "POST");
        prop_assert_eq!(request.path, "/secret/do");
        prop_assert_eq!(request.key, "aGVsbG8=");
        prop_assert_eq!(request.body, body);
    }

    #[test]
    fn no_request_crashes_the_server(bytes in prop::collection::vec(any::<u8>(), 0..3000), ends in any::<bool>()) {
        let end: &[u8] = if ends { b"\r\nContent-Length: 18446744073709551615\r\n\r\n" } else { b"" };
        let _ = Request::read([&bytes, end].concat().as_slice());
    }
}

#[test]
fn an_endless_or_cut_request_is_refused() {
    assert!(Request::read(io::repeat(b'a')).is_err());
    assert!(Request::read(&b"POST / HTTP/1.1\r\nContent-Length: 5\r\n\r\n1234"[..]).is_err());
}
