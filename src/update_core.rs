//! The parts of the updater that are plain logic, so they can be tested
//! anywhere: the repository address, version order, GitHub's release answer and
//! the SHA-256 of the download.

#[derive(Debug, Clone, PartialEq)]
pub struct Release {
    pub version: String,
    pub notes: String,
    pub url: String,
    pub size: u64,
    /// Lower-case hex, as GitHub reports it.
    pub sha256: String,
}

/// "owner/name" from a repository address. None if it isn't a GitHub one.
pub fn repository(address: &str) -> Option<String> {
    let path = address.trim().strip_prefix("https://github.com/")?.trim_end_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    let (owner, name) = path.split_once('/')?;
    (!owner.is_empty() && !name.is_empty() && !name.contains('/')).then(|| format!("{owner}/{name}"))
}

/// "v1.7.10" -> [1, 7, 10]
fn numbers(version: &str) -> Option<Vec<u64>> {
    let v = version.trim().trim_start_matches(['v', 'V']);
    v.split('.').map(|n| n.parse().ok()).collect()
}

/// Whether `latest` is a later version than `current`. Anything unreadable isn't.
pub fn newer(latest: &str, current: &str) -> bool {
    let (Some(mut a), Some(mut b)) = (numbers(latest), numbers(current)) else { return false };
    let n = a.len().max(b.len());
    a.resize(n, 0);
    b.resize(n, 0);
    a > b
}

/// Read GitHub's "latest release" answer. Ok(None) means up to date.
pub fn release(json: &str, repo: &str, current: &str) -> Result<Option<Release>, String> {
    let v: serde_json::Value = serde_json::from_str(json).map_err(|_| "GitHub sent an unreadable answer".to_string())?;
    let tag = v["tag_name"].as_str().ok_or("GitHub sent an unreadable answer")?;
    if v["draft"] == true || v["prerelease"] == true || !newer(tag, current) {
        return Ok(None);
    }
    let asset = v["assets"].as_array().into_iter().flatten()
        .find(|a| a["name"].as_str().is_some_and(|n| n.to_ascii_lowercase().ends_with("setup.exe")))
        .ok_or("The new release has no Setup.exe yet")?;
    let url = asset["browser_download_url"].as_str().unwrap_or_default();
    // Only ever download from this project's own releases.
    if !url.starts_with(&format!("https://github.com/{repo}/releases/download/")) {
        return Err("The download address isn't from this project".into());
    }
    let sha256 = asset["digest"].as_str().and_then(|d| d.strip_prefix("sha256:"))
        .filter(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or("The download can't be verified (no checksum)")?;
    Ok(Some(Release {
        version: tag.trim_start_matches(['v', 'V']).into(),
        notes: v["body"].as_str().unwrap_or_default().chars().take(4000).collect(),
        url: url.into(),
        size: asset["size"].as_u64().unwrap_or(0),
        sha256: sha256.to_ascii_lowercase(),
    }))
}

pub struct Sha256 {
    state: [u32; 8],
    block: [u8; 64],
    filled: usize,
    length: u64,
}

impl Sha256 {
    pub fn new() -> Self {
        Self {
            state: [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19],
            block: [0; 64],
            filled: 0,
            length: 0,
        }
    }

    pub fn add(&mut self, data: &[u8]) {
        self.length += data.len() as u64;
        for &byte in data {
            self.block[self.filled] = byte;
            self.filled += 1;
            if self.filled == 64 {
                self.compress();
                self.filled = 0;
            }
        }
    }

    pub fn hex(mut self) -> String {
        let bits = self.length * 8;
        self.add(&[0x80]);
        while self.filled != 56 {
            self.add(&[0]);
        }
        self.add(&bits.to_be_bytes());
        self.state.iter().map(|w| format!("{w:08x}")).collect()
    }

    fn compress(&mut self) {
        const K: [u32; 64] = [
            0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
            0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
            0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
            0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
            0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
            0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
            0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
            0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
        ];
        let mut w = [0u32; 64];
        for (i, chunk) in self.block.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.state;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let t1 = h.wrapping_add(s1).wrapping_add((e & f) ^ (!e & g)).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let t2 = s0.wrapping_add((a & b) ^ (a & c) ^ (b & c));
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (s, v) in self.state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *s = s.wrapping_add(v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(tag: &str, asset: &str, url: &str, digest: &str) -> String {
        format!(r#"{{"tag_name":"{tag}","draft":false,"prerelease":false,"body":"- fix","assets":[{{"name":"{asset}","size":5,"browser_download_url":"{url}","digest":"{digest}"}}]}}"#)
    }

    #[test]
    fn repository_addresses() {
        assert_eq!(repository("https://github.com/deltta/delta-clip").as_deref(), Some("deltta/delta-clip"));
        assert_eq!(repository("https://github.com/a/b.git/").as_deref(), Some("a/b"));
        for bad in ["", "https://example.com/a/b", "https://github.com/a", "https://github.com/a/b/c"] {
            assert_eq!(repository(bad), None, "{bad}");
        }
    }

    #[test]
    fn version_order() {
        assert!(newer("v1.7.11", "1.7.10"));
        assert!(newer("1.7.10", "1.7.9"));
        assert!(newer("1.8", "1.7.99"));
        assert!(!newer("v1.7.10", "1.7.10"));
        assert!(!newer("1.7", "1.7.0"));
        assert!(!newer("1.7.9", "1.7.10"));
        assert!(!newer("nightly", "1.7.10"));
    }

    #[test]
    fn releases() {
        let url = "https://github.com/o/r/releases/download/v2.0.0/DELTA-CLIP-Setup.exe";
        let digest = format!("sha256:{}", "AB".repeat(32));
        let r = release(&answer("v2.0.0", "DELTA-CLIP-Setup.exe", url, &digest), "o/r", "1.7.11").unwrap().unwrap();
        assert_eq!((r.version.as_str(), r.size, r.sha256.as_str()), ("2.0.0", 5, "ab".repeat(32).as_str()));
        assert_eq!(release(&answer("v1.0.0", "x-Setup.exe", url, &digest), "o/r", "1.7.11"), Ok(None));
        assert!(release(&answer("v2.0.0", "source.zip", url, &digest), "o/r", "1.0.0").is_err());
        assert!(release(&answer("v2.0.0", "Setup.exe", "https://evil.example/Setup.exe", &digest), "o/r", "1.0.0").is_err());
        assert!(release(&answer("v2.0.0", "Setup.exe", url, ""), "o/r", "1.0.0").is_err());
        assert!(release("<html>", "o/r", "1.0.0").is_err());
    }

    #[test]
    fn sha256_vectors() {
        let hash = |d: &[u8]| {
            let mut h = Sha256::new();
            h.add(d);
            h.hex()
        };
        assert_eq!(hash(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(hash(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(hash(&vec![b'a'; 1_000_000]), "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
    }
}
