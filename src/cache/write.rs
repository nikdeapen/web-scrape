use crate::cache::WebCache;
use crate::Error;
use file_storage::{FilePath, FolderPath};
use web_url::WebUrl;

impl WebCache {
    //! Write

    /// Overwrites the cached `data` for the `url`.
    pub fn write(&self, url: &WebUrl, data: &[u8]) -> Result<(), Error> {
        self.write_cache(url, data, &self.local)?;
        self.write_cache(url, data, &self.remote)
    }

    /// Overwrites the cached `data` for the `url` for the specific `cache`.
    fn write_cache(
        &self,
        url: &WebUrl,
        data: &[u8],
        cache: &Option<FolderPath>,
    ) -> Result<(), Error> {
        match cache {
            Some(cache) => {
                let file: FilePath = self.file_path(url, cache)?;
                file.delete()?;
                Ok(file.write_data_if_not_exists(data).map(|_| ())?)
            }
            None => Ok(()),
        }
    }
}
