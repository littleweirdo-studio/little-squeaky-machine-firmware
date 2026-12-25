#[derive(Debug, PartialEq, Eq)]
pub enum Request {
    Index,
    Upload { slot: u8, length: usize },
    DownloadSoundbank,
    UploadSoundbank,
    SoundbankContents,
    Patch { slot: u8 },
    UploadPatch { slot: u8, length: usize },
    Waveform { index: u16 },
    Logo,
}

pub fn parse(bytes: &[u8], expected_host: &str) -> Result<Request, &'static str> {
    let text = core::str::from_utf8(bytes).map_err(|_| "invalid headers")?;
    let mut lines = text.split("\r\n");
    let request = lines.next().ok_or("missing request")?;
    let mut parts = request.split(' ');
    let method = parts.next().ok_or("missing method")?;
    let path = parts.next().ok_or("missing path")?;
    if parts.next() != Some("HTTP/1.1") || parts.next().is_some() {
        return Err("invalid request line");
    }

    let mut host = None;
    let mut length = None;
    let mut content_type = None;
    for line in lines {
        if line.is_empty() {
            break;
        }
        let (name, value) = line.split_once(':').ok_or("invalid header")?;
        let value = value.trim();
        if name.eq_ignore_ascii_case("host") {
            if host.replace(value).is_some() {
                return Err("duplicate host");
            }
        } else if name.eq_ignore_ascii_case("content-length") {
            if length.is_some() {
                return Err("duplicate content length");
            }
            if value.is_empty() || !value.bytes().all(|c| c.is_ascii_digit()) {
                return Err("invalid content length");
            }
            length = Some(
                value
                    .parse::<usize>()
                    .map_err(|_| "invalid content length")?,
            );
        } else if name.eq_ignore_ascii_case("content-type") {
            if content_type.replace(value).is_some() {
                return Err("duplicate content type");
            }
        } else if name.eq_ignore_ascii_case("transfer-encoding") {
            return Err("transfer encoding is not supported");
        }
    }
    if host != Some(expected_host)
        && host != Some(expected_host.strip_suffix(":80").unwrap_or(expected_host))
    {
        return Err("invalid host");
    }
    if method == "GET" && path == "/" && length.unwrap_or(0) == 0 {
        return Ok(Request::Index);
    }
    if method == "GET" && path == "/soundbank" && length.unwrap_or(0) == 0 {
        return Ok(Request::DownloadSoundbank);
    }
    if method == "GET" && path == "/soundbank/contents" && length.unwrap_or(0) == 0 {
        return Ok(Request::SoundbankContents);
    }
    if method == "GET" && length.unwrap_or(0) == 0 {
        if path == "/logo.svg" {
            return Ok(Request::Logo);
        }
        if let Some(slot) = path.strip_prefix("/soundbank/patch/") {
            let slot = decimal(slot)
                .filter(|&value| value < 200)
                .ok_or("invalid patch")?;
            return Ok(Request::Patch { slot: slot as u8 });
        }
        if let Some(index) = path.strip_prefix("/soundbank/waveform/") {
            let index = decimal(index)
                .filter(|&value| value < 500)
                .ok_or("invalid waveform")?;
            return Ok(Request::Waveform { index });
        }
    }
    if method == "POST" && content_type == Some("application/json") {
        let slot = path
            .strip_prefix("/soundbank/patch/")
            .and_then(decimal)
            .filter(|&value| value < 200)
            .ok_or("invalid patch")?;
        let length = length.ok_or("content length required")?;
        if !(1..=crate::patch_upload::MAX_JSON).contains(&length) {
            return Err("invalid patch JSON size");
        }
        return Ok(Request::UploadPatch {
            slot: slot as u8,
            length,
        });
    }
    if method == "POST" && content_type == Some("application/octet-stream") {
        if path == "/soundbank" {
            return if length == Some(crate::soundbank::SIZE as usize) {
                Ok(Request::UploadSoundbank)
            } else {
                Err("soundbank must be exactly 8 MiB")
            };
        }
        let slot = path
            .strip_prefix("/upload/")
            .and_then(|s| match s {
                "1" => Some(1),
                "2" => Some(2),
                "3" => Some(3),
                "4" => Some(4),
                "5" => Some(5),
                "6" => Some(6),
                _ => None,
            })
            .ok_or("invalid slot")?;
        let length = length.ok_or("content length required")?;
        if !(96..=1024 * 1024).contains(&length) {
            return Err("invalid image size");
        }
        return Ok(Request::Upload { slot, length });
    }
    Err("unsupported request")
}

fn decimal(value: &str) -> Option<u16> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_page_and_binary_upload_for_a_valid_slot() {
        assert_eq!(
            parse(
                b"GET / HTTP/1.1\r\nHost: 192.168.1.5\r\n\r\n",
                "192.168.1.5:80"
            ),
            Ok(Request::Index)
        );
        assert_eq!(
            parse(b"POST /upload/6 HTTP/1.1\r\nHost: 192.168.1.5:80\r\nContent-Length: 1048576\r\nContent-Type: application/octet-stream\r\n\r\n", "192.168.1.5:80"),
            Ok(Request::Upload { slot: 6, length: 1048576 })
        );
    }

    #[test]
    fn rejects_ambiguous_or_unsafe_upload_requests() {
        let host = "192.168.1.5:80";
        for request in [
            "POST /upload/0 HTTP/1.1\r\nHost: 192.168.1.5\r\nContent-Length: 100\r\nContent-Type: application/octet-stream\r\n\r\n",
            "POST /upload/1 HTTP/1.1\r\nHost: attacker.test\r\nContent-Length: 100\r\nContent-Type: application/octet-stream\r\n\r\n",
            "POST /upload/1 HTTP/1.1\r\nHost: 192.168.1.5\r\nContent-Length: 1048577\r\nContent-Type: application/octet-stream\r\n\r\n",
            "POST /upload/1 HTTP/1.1\r\nHost: 192.168.1.5\r\nContent-Length: 100\r\nContent-Length: 100\r\nContent-Type: application/octet-stream\r\n\r\n",
            "POST /upload/1 HTTP/1.1\r\nHost: 192.168.1.5\r\nTransfer-Encoding: chunked\r\nContent-Length: 100\r\nContent-Type: application/octet-stream\r\n\r\n",
            "POST /upload/1 HTTP/1.1\r\nHost: 192.168.1.5\r\nContent-Length: 100\r\nContent-Type: text/plain\r\n\r\n",
            "POST /upload/1 HTTP/1.1\r\nHost: 192.168.1.5\r\nContent-Length: 95\r\nContent-Type: application/octet-stream\r\n\r\n",
        ] {
            assert!(parse(request.as_bytes(), host).is_err(), "{request}");
        }
    }

    #[test]
    fn soundbank_requests_require_valid_host_and_exact_upload_size() {
        let host = "192.168.1.5:80";
        assert_eq!(
            parse(
                b"GET /soundbank HTTP/1.1\r\nHost: 192.168.1.5\r\n\r\n",
                host
            ),
            Ok(Request::DownloadSoundbank)
        );
        assert_eq!(
            parse(
                b"GET /soundbank/contents HTTP/1.1\r\nHost: 192.168.1.5\r\n\r\n",
                host
            ),
            Ok(Request::SoundbankContents)
        );
        assert_eq!(
                parse(b"POST /soundbank HTTP/1.1\r\nHost: 192.168.1.5\r\nContent-Length: 8388608\r\nContent-Type: application/octet-stream\r\n\r\n", host),
                Ok(Request::UploadSoundbank)
            );
        for request in [
            "GET /soundbank HTTP/1.1\r\nHost: attacker.test\r\n\r\n",
            "GET /soundbank/contents HTTP/1.1\r\nHost: attacker.test\r\n\r\n",
            "GET /soundbank HTTP/1.1\r\nHost: 192.168.1.5\r\nContent-Length: 1\r\n\r\n",
            "POST /soundbank HTTP/1.1\r\nHost: 192.168.1.5\r\nContent-Length: 8388607\r\nContent-Type: application/octet-stream\r\n\r\n",
            "POST /soundbank HTTP/1.1\r\nHost: 192.168.1.5\r\nContent-Length: 8388609\r\nContent-Type: application/octet-stream\r\n\r\n",
            "POST /soundbank HTTP/1.1\r\nHost: 192.168.1.5\r\nContent-Length: 8388608\r\nContent-Type: text/plain\r\n\r\n",
            "POST /soundbank HTTP/1.1\r\nHost: 192.168.1.5\r\nTransfer-Encoding: chunked\r\nContent-Type: application/octet-stream\r\n\r\n",
        ] {
            assert!(parse(request.as_bytes(), host).is_err(), "{request}");
        }
    }

    #[test]
    fn individual_soundbank_requests_validate_paths_and_host() {
        let host = "192.168.1.5:80";
        for (path, expected) in [
            ("/soundbank/patch/199", Request::Patch { slot: 199 }),
            ("/soundbank/waveform/499", Request::Waveform { index: 499 }),
            ("/logo.svg", Request::Logo),
        ] {
            let request = format!("GET {path} HTTP/1.1\r\nHost: 192.168.1.5\r\n\r\n");
            assert_eq!(parse(request.as_bytes(), host), Ok(expected));
        }
        for path in [
            "/soundbank/patch/200",
            "/soundbank/patch/-1",
            "/soundbank/waveform/500",
            "/soundbank/waveform/1/2",
        ] {
            let request = format!("GET {path} HTTP/1.1\r\nHost: 192.168.1.5\r\n\r\n");
            assert!(parse(request.as_bytes(), host).is_err());
        }
        assert!(
            parse(
                b"GET /soundbank/patch/0 HTTP/1.1\r\nHost: other\r\n\r\n",
                host
            )
            .is_err()
        );
        assert!(parse(b"GET /soundbank/waveform/0 HTTP/1.1\r\nHost: 192.168.1.5\r\nContent-Length: 1\r\n\r\n", host).is_err());
    }

    #[test]
    fn patch_upload_requires_bounded_json_and_a_valid_slot() {
        let host = "192.168.1.5:80";
        assert_eq!(
            parse(b"POST /soundbank/patch/145 HTTP/1.1\r\nHost: 192.168.1.5\r\nContent-Length: 42\r\nContent-Type: application/json\r\n\r\n", host),
            Ok(Request::UploadPatch { slot: 145, length: 42 })
        );
        for request in [
            "POST /soundbank/patch/200 HTTP/1.1\r\nHost: 192.168.1.5\r\nContent-Length: 42\r\nContent-Type: application/json\r\n\r\n",
            "POST /soundbank/patch/1 HTTP/1.1\r\nHost: 192.168.1.5\r\nContent-Length: 0\r\nContent-Type: application/json\r\n\r\n",
            "POST /soundbank/patch/1 HTTP/1.1\r\nHost: 192.168.1.5\r\nContent-Length: 16385\r\nContent-Type: application/json\r\n\r\n",
            "POST /soundbank/patch/1 HTTP/1.1\r\nHost: attacker\r\nContent-Length: 42\r\nContent-Type: application/json\r\n\r\n",
        ] {
            assert!(parse(request.as_bytes(), host).is_err());
        }
    }
}
