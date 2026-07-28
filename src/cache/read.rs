use crate::cache::WebCache;
use crate::Error;
use file_storage::{FilePath, FolderPath};
use web_url::WebUrl;

impl WebCache {
    //! Read

    /// Reads the optional cached data for the `url`.
    ///
    /// The roots are read in order and the first hit wins.
    pub fn read(&self, url: &WebUrl) -> Result<Option<Vec<u8>>, Error> {
        for root in self.roots() {
            if let Some(data) = self.read_root(url, root)? {
                return Ok(Some(data));
            }
        }
        Ok(None)
    }

    /// Reads the optional cached data for the `url` from the `root` folder.
    fn read_root(&self, url: &WebUrl, root: &FolderPath) -> Result<Option<Vec<u8>>, Error> {
        let file: FilePath = self.file_path(url, root)?;
        Ok(file.read_as_vec_if_exists()?)
    }
}
