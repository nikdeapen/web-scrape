use crate::Error;
use crate::cache::WebCache;
use address::HostRef;
use enc::StringEncoder;
use enc::hex::HexEncoder;
use file_storage::{FilePath, FolderPath};
use web_url::WebUrl;

impl WebCache {
    //! File Path

    /// Gets the [FilePath] for the `url` in the `root` folder.
    pub(super) fn file_path(&self, url: &WebUrl, root: &FolderPath) -> Result<FilePath, Error> {
        let path: String = self.relative_path(url)?;
        let file: FilePath = root
            .clone_with_extra_capacity(path.len())
            .to_path()
            .with_appended(&path)
            .to_file()
            .map_err(Error::Storage)?;
        Ok(file)
    }

    /// Gets the [FolderPath] for the `host` in the `root` folder.
    pub(super) fn host_path(&self, host: HostRef, root: &FolderPath) -> FolderPath {
        let path: String = format!("{}/", self.reverse_host(host));
        root.clone_with_extra_capacity(path.len())
            .to_path()
            .with_appended(&path)
            .make_folder()
    }

    /// Gets the cache file path for the `url` relative to the cache root.
    fn relative_path(&self, url: &WebUrl) -> Result<String, Error> {
        Ok(format!(
            "{}/{}/{}.{}",
            self.reverse_host(url.host()),
            self.shard_folder_name(url),
            self.file_name(url)?,
            self.extension
        ))
    }

    /// Reverses the `host` parts if it is a domain, otherwise returns the ip address.
    /// (`:` -> `_` so ipv6 addresses make valid folder names on all platforms)
    fn reverse_host(&self, host: HostRef) -> String {
        match host {
            HostRef::IPAddress(address) => address.to_string().replace(':', "_"),
            HostRef::Domain(domain) => domain
                .name()
                .split('.')
                .rev()
                .collect::<Vec<&str>>()
                .join("."),
        }
    }

    /// Gets the file name for the `url` without the extension.
    ///
    /// Note: The name is the base-64 of the entire url, so it grows at 4/3 the length of the url.
    /// Against the 255 byte `NAME_MAX` on most filesystems this caps usable urls at ~183 chars;
    /// longer ones fail the cache write with `ENAMETOOLONG`. Truncating with a hash suffix would
    /// lift the cap. ¯\_(ツ)_/¯
    fn file_name(&self, url: &WebUrl) -> Result<String, Error> {
        Ok(self.encoder.encode_as_string(url.as_str().as_bytes())?)
    }

    /// Gets the shard folder name for the `url`.
    ///
    /// The shard folder is computed by hashing the `url` into two hex chars.
    /// The folder sharding prevents performance issues with large caches.
    fn shard_folder_name(&self, url: &WebUrl) -> String {
        let (a, b) = self.hash(url.as_str());
        let mut name: String = String::with_capacity(2);
        name.push(a);
        name.push(b);
        name
    }

    /// The FNV-1a 64-bit offset basis.
    const FNV_OFFSET_BASIS: u64 = 0xCBF2_9CE4_8422_2325;

    /// The FNV-1a 64-bit prime.
    const FNV_PRIME: u64 = 0x0000_0100_0000_01B3;

    /// Hashes the `key` into two hex chars.
    ///
    /// The hash is FNV-1a, so the shard folder names are stable across platforms & Rust versions.
    fn hash(&self, key: &str) -> (char, char) {
        let mut hash: u64 = Self::FNV_OFFSET_BASIS;
        for byte in key.bytes() {
            hash ^= byte as u64;
            hash = hash.wrapping_mul(Self::FNV_PRIME);
        }
        HexEncoder::LOWER.encode_chars(hash as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use file_storage::StoragePath;

    #[test]
    fn file_path() {
        let test_cases: &[(&str, &str)] = &[
            (
                "https://example.com/one",
                "/cache/com.example/68/aHR0cHM6Ly9leGFtcGxlLmNvbS9vbmU.web-cache",
            ),
            (
                "https://example.com/two",
                "/cache/com.example/0e/aHR0cHM6Ly9leGFtcGxlLmNvbS90d28.web-cache",
            ),
            (
                "https://127.0.0.1/three",
                "/cache/127.0.0.1/7c/aHR0cHM6Ly8xMjcuMC4wLjEvdGhyZWU.web-cache",
            ),
            (
                "https://[::1]/four",
                "/cache/__1/36/aHR0cHM6Ly9bOjoxXS9mb3Vy.web-cache",
            ),
        ];

        let cache: WebCache = WebCache::default();
        let root: FolderPath = StoragePath::parse("/cache/").unwrap().make_folder();
        for (url, expected) in test_cases {
            let url: WebUrl = url.parse().unwrap();
            let result: String = cache.file_path(&url, &root).unwrap().to_string();
            assert_eq!(result, *expected);
        }
    }
}
