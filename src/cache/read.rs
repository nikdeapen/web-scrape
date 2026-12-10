use crate::Error;
use crate::cache::WebCache;
use file_storage::{FilePath, FolderPath};
use web_url::WebUrl;

impl WebCache {
    //! Read

    /// Reads the optional cached data for the `url`.
    ///
    /// # Note
    /// - The `local` cache is read first, then the `remote` cache.
    /// - A `remote` hit is written back to the `local` cache.
    /// - A failed write-back is ignored, since the data was read.
    ///
    /// # Errors
    /// - [Error::Storage] if a root folder cannot be read.
    pub fn read(&self, url: &WebUrl) -> Result<Option<Vec<u8>>, Error> {
        if let Some(local) = &self.local
            && let Some(data) = self.read_root(url, local)?
        {
            return Ok(Some(data));
        }
        if let Some(remote) = &self.remote
            && let Some(data) = self.read_root(url, remote)?
        {
            if let Some(local) = &self.local {
                let _ = self.write_root(url, data.as_slice(), local);
            }
            return Ok(Some(data));
        }
        Ok(None)
    }

    /// Reads the optional cached data for the `url` from the `root` folder.
    fn read_root(&self, url: &WebUrl, root: &FolderPath) -> Result<Option<Vec<u8>>, Error> {
        let file: FilePath = self.file_path(url, root)?;
        Ok(file.read_as_vec_if_exists()?)
    }
}
