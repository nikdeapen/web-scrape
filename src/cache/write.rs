use crate::Error;
use crate::cache::WebCache;
use file_storage::{FilePath, FolderPath, Headers};
use web_url::WebUrl;

impl WebCache {
    //! Write

    /// Overwrites the cached `data` for the `url` in every configured root folder.
    ///
    /// # Errors
    /// - [Error::Storage] if the `data` cannot be written to a root folder.
    pub fn write(&self, url: &WebUrl, data: &[u8]) -> Result<(), Error> {
        for root in self.roots() {
            self.write_root(url, data, root)?;
        }
        Ok(())
    }

    /// Overwrites the cached `data` for the `url` in the `root` folder.
    ///
    /// # Note
    /// - The overwrite is atomic, so a reader sees the old data or the new data, never part of one.
    pub(super) fn write_root(
        &self,
        url: &WebUrl,
        data: &[u8],
        root: &FolderPath,
    ) -> Result<(), Error> {
        let file: FilePath = self.file_path(url, root)?;
        file.overwrite_with_headers(data, &Headers::default())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use file_storage::StoragePath;

    #[test]
    fn write() {
        let temp: String = std::env::temp_dir().display().to_string();
        let folder: String = format!(
            "{}/web-scrape-write-{}/",
            temp.trim_end_matches('/'),
            std::process::id()
        );
        let root: FolderPath = StoragePath::parse(&folder).unwrap().make_folder();
        let cache: WebCache = WebCache::default().with_local(root.clone());

        let long_url: String = format!("https://example.com/{}", "a".repeat(300));
        let test_cases: &[(&str, &[u8])] = &[
            ("https://example.com/paaaadl", b"one"),
            ("https://example.com/paaGadR", b"two"),
            (long_url.as_str(), b"three"),
        ];
        for (url, data) in test_cases {
            let web_url: WebUrl = url.parse().unwrap();
            cache.write(&web_url, data).unwrap();
        }
        for (url, data) in test_cases {
            let web_url: WebUrl = url.parse().unwrap();
            let result: Option<Vec<u8>> = cache.read(&web_url).unwrap();
            assert_eq!(result.as_deref(), Some(*data), "url={url}");
        }

        let web_url: WebUrl = test_cases[0].0.parse().unwrap();
        cache.write(&web_url, b"four").unwrap();
        let result: Option<Vec<u8>> = cache.read(&web_url).unwrap();
        assert_eq!(result.as_deref(), Some(b"four".as_slice()));

        root.delete_files().unwrap();
    }
}
