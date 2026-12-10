use crate::Error;
use crate::cache::WebCache;
use address::{HostRef, IPAddress};
use enc::hex::HexEncoder;
use file_storage::{FilePath, FolderPath};
use sha2::{Digest, Sha256};
use web_url::WebUrl;

impl WebCache {
    //! File Path
    //!
    //! The cache file of a URL is at `{host}/{shard}/{hash}.{extension}` in a root folder.

    /// Gets the [FilePath] for the `url` in the `root` folder.
    pub(super) fn file_path(&self, url: &WebUrl, root: &FolderPath) -> Result<FilePath, Error> {
        let path: String = self.relative_path(url);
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
        let path: String = format!("{}/", self.host_folder_name(host));
        root.clone_with_extra_capacity(path.len())
            .to_path()
            .with_appended(&path)
            .make_folder()
    }

    /// Gets the cache file path for the `url` relative to the cache root.
    ///
    /// # Note
    /// - The shard folder is the first two hex chars of the hash.
    /// - The folder sharding prevents performance issues with large caches.
    fn relative_path(&self, url: &WebUrl) -> String {
        let hash: String = self.hash(self.key(url));
        format!(
            "{}/{}/{}.{}",
            self.host_folder_name(url.host()),
            &hash[..2],
            hash,
            self.extension
        )
    }

    /// Gets the folder name of the `host`.
    ///
    /// # Note
    /// - A domain has its labels reversed, so `www.example.com` is `com.example.www`.
    /// - An IPv6 address is in brackets with its ':' chars as '_' chars, so `::1` is `[__1]`.
    /// - The ':' char is not valid in a Windows file name.
    /// - The brackets keep it apart from a domain, which can have a '_' char but not a '[' char.
    fn host_folder_name(&self, host: HostRef) -> String {
        match host {
            HostRef::Domain(domain) => domain
                .name()
                .split('.')
                .rev()
                .collect::<Vec<&str>>()
                .join("."),
            HostRef::IPAddress(IPAddress::V4(address)) => address.to_string(),
            HostRef::IPAddress(IPAddress::V6(address)) => {
                format!("[{}]", address.to_string().replace(':', "_"))
            }
        }
    }

    /// Gets the cache key of the `url`, which is the URL without its fragment.
    ///
    /// # Note
    /// - The download drops the fragment, so the URLs that differ by it share the cache entry.
    fn key<'a>(&self, url: &'a WebUrl) -> &'a str {
        let fragment_len: usize = url.fragment().map_or(0, |fragment| fragment.as_str().len());
        &url.as_str()[..url.len() - fragment_len]
    }

    /// Hashes the `key` into the lowercase hex of its SHA-256.
    ///
    /// # Note
    /// - The hash has a fixed length, so a URL of any length can be cached.
    /// - The hex is lowercase, so the file names are safe on case-insensitive file systems.
    fn hash(&self, key: &str) -> String {
        let digest: [u8; 32] = Sha256::digest(key.as_bytes()).into();
        let mut hash: String = String::with_capacity(digest.len() * 2);
        for byte in digest {
            let (high, low): (char, char) = HexEncoder::LOWER.encode_chars(byte);
            hash.push(high);
            hash.push(low);
        }
        hash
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
                "/cache/com.example/7d/7d4dfd6dd0f343c0903b433dabeb63f098aa66ea411bed0cd9813cc486c439d4.web-cache",
            ),
            (
                "https://example.com/one#section",
                "/cache/com.example/7d/7d4dfd6dd0f343c0903b433dabeb63f098aa66ea411bed0cd9813cc486c439d4.web-cache",
            ),
            (
                "https://127.0.0.1/two",
                "/cache/127.0.0.1/a3/a38ccd5511b1210951bf8cafa26bb96c10207b845fce5e525f5e3c082387b2c8.web-cache",
            ),
            (
                "https://[::1]/three",
                "/cache/[__1]/d3/d3ee3695b1d19e6d4f6dac8f442c1e309f704127c14a0cdbc43185b816ad444d.web-cache",
            ),
            (
                "http://__1/four",
                "/cache/__1/3d/3d095d8e17629987beb6e25976e0b80f387a527c34bedba6bfc0d0e94fdc9ba4.web-cache",
            ),
        ];

        let cache: WebCache = WebCache::default();
        let root: FolderPath = StoragePath::parse("/cache/").unwrap().make_folder();
        for (url, expected) in test_cases {
            let web_url: WebUrl = url.parse().unwrap();
            let result: String = cache.file_path(&web_url, &root).unwrap().to_string();
            assert_eq!(result, *expected, "url={url}");
        }
    }
}
