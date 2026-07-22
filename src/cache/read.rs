use crate::cache::WebCache;
use crate::Error;
use file_storage::{FilePath, FolderPath};
use web_url::WebUrl;

impl WebCache {
    //! Read

    /// Reads the optional cached data for the `url`.
    pub fn read(&self, url: &WebUrl) -> Result<Option<Vec<u8>>, Error> {
        if let Some(data) = self.read_cache(url, &self.local)? {
            return Ok(Some(data));
        }
        self.read_cache(url, &self.remote)
    }

    /// Reads the optional cached data for the `url` for the specific `cache`.
    fn read_cache(
        &self,
        url: &WebUrl,
        cache: &Option<FolderPath>,
    ) -> Result<Option<Vec<u8>>, Error> {
        match cache {
            Some(cache) => {
                let file: FilePath = self.file_path(url, cache)?;
                Ok(file.read_as_vec_if_exists()?)
            }
            None => Ok(None),
        }
    }
}
